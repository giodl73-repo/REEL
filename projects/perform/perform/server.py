"""Loopback-only, cache-verified private score review server."""

from __future__ import annotations

import copy
import hashlib
import json
import mimetypes
import subprocess
import tempfile
import threading
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

from .analysis import analyze
from .assembly import open_audition_receipt
from .musicxml import read_score
from .mix import _cache_output
from .performance_score import LANES, apply_score_candidate, new_score_candidate, validate_performance_score
from .preview import _rust_binary, prepare_openutau_preview, render_openutau_preview, RECEIPT_SCHEMA
from .review_prompts import load_dry_audit_prompts, load_source_pitch_prompts
from .session import (
    SessionError, new_candidate, read_json, resolve_asset, validate_candidate,
    validate_session, verify_asset,
)

STATIC = Path(__file__).parent / "static"
MEDIA = {"original", "vocal", "backing"}


class Workbench:
    def __init__(self, session_path: Path, candidate_path: Path, cache_root: Path,
                 performance_score_path: Path | None = None, score_candidate_path: Path | None = None,
                 audition_receipt_path: Path | None = None,
                 dry_audit_paths: list[Path] | None = None,
                 preview_profile_path: Path | None = None, preview_output_root: Path | None = None,
                 preview_runtime_root: Path | None = None, preview_singer_root: Path | None = None,
                 preview_vocoder_root: Path | None = None,
                 source_pitch_audit_path: Path | None = None):
        self.lock = threading.RLock()
        self.session_path = session_path
        self.session = read_json(session_path)
        validate_session(self.session)
        self.cache_root = cache_root
        self.media = {key: verify_asset(cache_root, self.session["sources"][key]) for key in MEDIA}
        self.media_assets = {key: self.session["sources"][key] for key in MEDIA}
        verify_asset(cache_root, self.session["sources"]["score"])
        self.score_model = read_score(verify_asset(cache_root, self.session["sources"]["written_musicxml"]), self.session) if "written_musicxml" in self.session["sources"] else None
        self.candidate_path = candidate_path
        self.performance_score_path = performance_score_path
        self.preview_paths = (preview_profile_path, preview_output_root, preview_runtime_root,
                              preview_singer_root, preview_vocoder_root)
        if any(path is not None for path in self.preview_paths):
            if performance_score_path is None or score_candidate_path is None or any(path is None for path in self.preview_paths):
                raise SessionError("preview requires a performance score, candidate, profile, output and runtime roots")
        self.preview_receipt = None
        self.candidate = read_json(candidate_path) if candidate_path.exists() else new_candidate(self.session)
        validate_candidate(self.session, self.candidate)
        self.performance_score = None
        self.score_candidate = None
        if performance_score_path is not None:
            if score_candidate_path is None:
                raise SessionError("performance score candidate path required")
            score_bytes = performance_score_path.read_bytes()
            self.performance_score_sha256 = hashlib.sha256(score_bytes).hexdigest()
            verify_asset(cache_root, {"logical_id": "performance-score",
                                      "sha256": self.performance_score_sha256, "bytes": len(score_bytes)})
            self.performance_score = json.loads(score_bytes)
            validate_performance_score(self.session, self.performance_score)
            verify_asset(cache_root, self.performance_score["import_source"])
            self.score_candidate_path = score_candidate_path
            self.score_candidate = (read_json(score_candidate_path) if score_candidate_path.exists()
                                    else new_score_candidate(self.performance_score, self.performance_score_sha256))
            apply_score_candidate(self.session, self.performance_score,
                                  self.score_candidate, self.performance_score_sha256)
        self.audition = None
        self.audition_receipt = None
        if audition_receipt_path is not None:
            self.audition, audition_path = open_audition_receipt(
                self.session, audition_receipt_path, cache_root,
                self.performance_score["language"] if self.performance_score else None)
            self.media["audition"] = audition_path
            self.media_assets["audition"] = self.audition["output_asset"]
            self.audition_receipt = read_json(audition_receipt_path)
        if dry_audit_paths and (self.performance_score is None or self.audition is None):
            raise SessionError("dry audits require a performance score and pinned audition")
        self.review_prompts = load_dry_audit_prompts(
            dry_audit_paths or [], cache_root, self.performance_score, self.audition_receipt) if dry_audit_paths else []
        if source_pitch_audit_path is not None and self.performance_score is None:
            raise SessionError("source pitch audit requires a performance score")
        self.source_pitch_prompts, self.source_pitch_summary = load_source_pitch_prompts(
            source_pitch_audit_path, cache_root, self.session, session_path,
            self.performance_score, self.performance_score_sha256) if source_pitch_audit_path else ([], None)

    def render_preview(self) -> dict:
        if any(path is None for path in self.preview_paths):
            raise SessionError("preview is not configured for this workbench")
        profile, output_root, runtime, singer, vocoder = self.preview_paths
        if not self.candidate_path.exists():
            self.candidate_path.parent.mkdir(parents=True, exist_ok=True)
            self.candidate_path.write_text(json.dumps(self.candidate, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        if not self.score_candidate_path.exists():
            self.score_candidate_path.parent.mkdir(parents=True, exist_ok=True)
            self.score_candidate_path.write_text(json.dumps(self.score_candidate, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        if read_json(self.candidate_path) != self.candidate or read_json(self.score_candidate_path) != self.score_candidate:
            raise SessionError("candidate changed outside this workbench; reopen before preview")
        plan, output_dir = prepare_openutau_preview(
            self.session_path, self.candidate_path, self.performance_score_path,
            self.score_candidate_path, profile, self.cache_root, output_root)
        receipt_path = output_dir / "receipt.json"
        if receipt_path.exists():
            receipt = read_json(receipt_path)
            if (receipt.get("schema") != RECEIPT_SCHEMA
                    or receipt.get("preview_id") != plan["preview_id"]
                    or receipt.get("plan_sha256") != hashlib.sha256((output_dir / "plan.json").read_bytes()).hexdigest()
                    or receipt.get("score_candidate", {}).get("sha256") != plan["score_candidate"]["sha256"]
                    or receipt.get("profile", {}).get("sha256") != plan["profile"]["sha256"]):
                raise SessionError("preview receipt differs from current plan")
            engine_receipt = read_json(verify_asset(self.cache_root, receipt["engine_receipt"]))
            mix_job = read_json(verify_asset(self.cache_root, receipt["mix_job"]))
            mix_receipt = read_json(verify_asset(self.cache_root, receipt["mix_receipt"]))
            for key in ("dry_vocal", "mix_output"):
                verify_asset(self.cache_root, receipt[key])
            if (engine_receipt.get("schema") != "perform.openutau-receipt.v1"
                    or engine_receipt.get("job_sha256") != plan["engine_job"]["sha256"]
                    or engine_receipt.get("dry_vocal", {}).get("sha256") != receipt["dry_vocal"]["sha256"]
                    or mix_job.get("schema") != "perform.mix-job.v1"
                    or mix_job.get("performance_score", {}).get("sha256") != plan["effective_score"]["sha256"]
                    or mix_job.get("dry_vocal", {}).get("sha256") != receipt["dry_vocal"]["sha256"]
                    or mix_job.get("backing_sha256") != self.session["sources"]["backing"]["sha256"]
                    or mix_receipt.get("schema") != "perform.mix-receipt.v1"
                    or mix_receipt.get("output", {}).get("sha256") != receipt["mix_output"]["sha256"]
                    or mix_receipt.get("candidate_sha256") != plan["candidate"]["sha256"]
                    or mix_receipt.get("backing", {}).get("sha256") != self.session["sources"]["backing"]["sha256"]):
                raise SessionError("preview render or mix chain differs from current plan")
        else:
            receipt = render_openutau_preview(
                self.session_path, self.candidate_path, self.performance_score_path,
                self.score_candidate_path, profile, self.cache_root, output_root,
                runtime, singer, vocoder)
        self.preview_receipt = receipt
        self.media_assets["preview"] = receipt["mix_output"]
        return self.preview_state()

    def preview_state(self) -> dict | None:
        if self.preview_receipt is None:
            return None
        return {"preview_id": self.preview_receipt["preview_id"],
                "score_candidate_sha256": self.preview_receipt["score_candidate"]["sha256"],
                "mix_sha256": self.preview_receipt["mix_output"]["sha256"],
                "selection_state": self.preview_receipt["selection_state"]}

    def edit(self, change: dict) -> dict:
        event_id, field = change.get("event_id"), change.get("field")
        if not isinstance(event_id, str) or field not in {"pitch", "start", "end", "lane", "english", "spanish", "note"}:
            raise SessionError("unsupported edit")
        trial = copy.deepcopy(self.candidate)
        if change.get("value") is None:
            if event_id in trial["edits"]:
                trial["edits"][event_id].pop(field, None)
                if not trial["edits"][event_id]:
                    trial["edits"].pop(event_id)
        else:
            trial["edits"].setdefault(event_id, {})[field] = change["value"]
        validate_candidate(self.session, trial)
        self.candidate_path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.candidate_path.with_suffix(self.candidate_path.suffix + ".tmp")
        tmp.write_text(json.dumps(trial, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        tmp.replace(self.candidate_path)
        self.candidate = trial
        return trial

    def edit_score(self, change: dict) -> dict:
        if self.performance_score is None:
            raise SessionError("no performance score is open")
        note_id = change.get("note_id")
        changes = change.get("changes")
        if changes is None:
            changes = {change.get("field"): change.get("value")}
        if (not isinstance(note_id, str) or not isinstance(changes, dict) or not changes
                or set(changes) - {"pitch", "start", "end", "lyric", "lane", "review_note", "phonetic_hint"}):
            raise SessionError("unsupported performance score edit")
        if note_id not in {note["id"] for note in self.performance_score["notes"]}:
            raise SessionError("unknown performance note")
        trial = copy.deepcopy(self.score_candidate)
        for field, value in changes.items():
            if value is None:
                if note_id in trial["edits"]:
                    trial["edits"][note_id].pop(field, None)
                    if not trial["edits"][note_id]:
                        trial["edits"].pop(note_id)
            else:
                trial["edits"].setdefault(note_id, {})[field] = value
        apply_score_candidate(self.session, self.performance_score, trial, self.performance_score_sha256)
        self.score_candidate_path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.score_candidate_path.with_suffix(self.score_candidate_path.suffix + ".tmp")
        tmp.write_text(json.dumps(trial, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        tmp.replace(self.score_candidate_path)
        self.score_candidate = trial
        return trial

    def edit_score_phrase_lane(self, change: dict) -> dict:
        """Save one candidate singer lane across a complete performed phrase."""
        if self.performance_score is None:
            raise SessionError("no performance score is open")
        phrase_id, occurrence, lane = (change.get("phrase_id"), change.get("occurrence"),
                                       change.get("lane"))
        if (not isinstance(phrase_id, str) or not phrase_id
                or not isinstance(occurrence, int) or isinstance(occurrence, bool)
                or occurrence < 1 or lane not in LANES):
            raise SessionError("invalid phrase lane edit")
        event_ids = {event["id"] for event in self.session["events"]
                     if event.get("phrase_id") == phrase_id and event.get("occurrence", 1) == occurrence}
        if not event_ids:
            raise SessionError("unknown performed phrase")
        selected = [note for note in self.performance_score["notes"]
                    if event_ids.intersection(note["source_event_ids"])]
        if (not selected or any(set(note["source_event_ids"]) - event_ids for note in selected)
                or set().union(*(set(note["source_event_ids"]) for note in selected)) != event_ids):
            raise SessionError("phrase crosses or omits linked performance notes; edit notes individually")
        trial = copy.deepcopy(self.score_candidate)
        for note in selected:
            note_id = note["id"]
            if lane == note["lane"]:
                if note_id in trial["edits"]:
                    trial["edits"][note_id].pop("lane", None)
                    if not trial["edits"][note_id]:
                        trial["edits"].pop(note_id)
            else:
                trial["edits"].setdefault(note_id, {})["lane"] = lane
        apply_score_candidate(self.session, self.performance_score, trial,
                              self.performance_score_sha256)
        self.score_candidate_path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.score_candidate_path.with_suffix(self.score_candidate_path.suffix + ".tmp")
        tmp.write_text(json.dumps(trial, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        tmp.replace(self.score_candidate_path)
        self.score_candidate = trial
        return trial

    def shift_score_boundary(self, change: dict) -> dict:
        """Ask Rust to move one phrase-internal shared boundary atomically."""
        if self.performance_score is None:
            raise SessionError("no performance score is open")
        note_id, delta_ms = change.get("left_note_id"), change.get("delta_ms")
        if (not isinstance(note_id, str) or not note_id
                or not isinstance(delta_ms, int) or isinstance(delta_ms, bool)
                or delta_ms == 0 or not -500 <= delta_ms <= 500):
            raise SessionError("invalid adjacent boundary request")
        if self.score_candidate_path.exists() and read_json(self.score_candidate_path) != self.score_candidate:
            raise SessionError("candidate changed outside this workbench; reopen before boundary edit")
        _cache_output(self.cache_root, self.session_path)
        parent = self.score_candidate_path.parent
        parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="perform-boundary-", dir=parent) as temp_name:
            temp = Path(temp_name)
            current = temp / "current.json"
            current.write_text(json.dumps(self.score_candidate, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            _cache_output(self.cache_root, current)
            output = temp / "output"
            try:
                subprocess.run([str(_rust_binary()), "shift-boundary", str(self.session_path),
                                str(self.performance_score_path), str(current), note_id,
                                str(delta_ms), str(self.cache_root), str(output)],
                               check=True, capture_output=True, text=True)
            except (OSError, subprocess.CalledProcessError) as exc:
                detail = exc.stderr.strip() if isinstance(exc, subprocess.CalledProcessError) else str(exc)
                raise SessionError(f"Rust boundary candidate failed: {detail}") from exc
            trial = read_json(output / "candidate.json")
            apply_score_candidate(self.session, self.performance_score, trial,
                                  self.performance_score_sha256)
            receipt_path = output / "receipt.json"
            receipt = read_json(receipt_path)
            receipt_asset = _cache_output(self.cache_root, receipt_path)
            tmp = self.score_candidate_path.with_suffix(self.score_candidate_path.suffix + ".tmp")
            tmp.write_bytes((output / "candidate.json").read_bytes())
            tmp.replace(self.score_candidate_path)
            self.score_candidate = trial
            return {"candidate": trial, "boundary": receipt["boundary"],
                    "receipt": receipt_asset}


def make_handler(workbench: Workbench):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            path = urlsplit(self.path).path
            if path == "/api/state":
                self._json({"session": workbench.session, "candidate": workbench.candidate,
                            "analysis": analyze(workbench.session), "written_score": workbench.score_model,
                            "performance_score": workbench.performance_score,
                            "review_prompts": workbench.review_prompts,
                            "source_pitch_prompts": workbench.source_pitch_prompts,
                            "source_pitch_summary": workbench.source_pitch_summary,
                            "score_candidate": workbench.score_candidate,
                            "preview_configured": all(path is not None for path in workbench.preview_paths),
                            "preview": workbench.preview_state(),
                            "audition": {key: value for key, value in workbench.audition.items() if key != "output_asset"}
                            if workbench.audition else None})
            elif path == "/api/candidate":
                self._json(workbench.candidate, download="perform-candidate.json")
            elif path == "/api/score-candidate" and workbench.score_candidate is not None:
                self._json(workbench.score_candidate, download="perform-score-candidate.json")
            elif path.startswith("/media/") and path.removeprefix("/media/") in workbench.media_assets:
                self._media(path.removeprefix("/media/"))
            elif path in ("/", "/app.js", "/style.css"):
                filename = "index.html" if path == "/" else path[1:]
                data = (STATIC / filename).read_bytes()
                mime = mimetypes.guess_type(filename)[0] or "text/plain"
                self.send_response(HTTPStatus.OK)
                self.send_header("Content-Type", mime + "; charset=utf-8")
                self.send_header("Content-Length", str(len(data)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(data)
            else:
                self.send_error(HTTPStatus.NOT_FOUND)

        def do_POST(self):
            endpoint = urlsplit(self.path).path
            if endpoint not in ("/api/edit", "/api/score-edit", "/api/score-phrase-lane", "/api/score-boundary", "/api/preview"):
                self.send_error(HTTPStatus.NOT_FOUND)
                return
            try:
                origin = self.headers.get("Origin")
                if origin and origin != f"http://127.0.0.1:{self.server.server_port}":
                    raise SessionError("cross-origin edits are disabled")
                if self.headers.get("Content-Type", "").split(";", 1)[0] != "application/json":
                    raise SessionError("JSON edit required")
                length = int(self.headers.get("Content-Length", "0"))
                if not 0 < length <= 4096:
                    raise SessionError("invalid edit size")
                change = json.loads(self.rfile.read(length))
                if not isinstance(change, dict):
                    raise SessionError("edit must be an object")
                with workbench.lock:
                    if endpoint == "/api/preview":
                        if change:
                            raise SessionError("preview request must be empty")
                        result = workbench.render_preview()
                    elif endpoint == "/api/score-edit":
                        result = workbench.edit_score(change)
                    elif endpoint == "/api/score-phrase-lane":
                        result = workbench.edit_score_phrase_lane(change)
                    elif endpoint == "/api/score-boundary":
                        result = workbench.shift_score_boundary(change)
                    else:
                        result = workbench.edit(change)
                    self._json(result)
            except (ValueError, json.JSONDecodeError) as exc:
                self._json({"error": str(exc)}, HTTPStatus.BAD_REQUEST)

        def _json(self, value, status=HTTPStatus.OK, download=None):
            data = json.dumps(value, ensure_ascii=False).encode("utf-8")
            self.send_response(status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            if download:
                self.send_header("Content-Disposition", f'attachment; filename="{download}"')
            self.end_headers()
            self.wfile.write(data)

        def _media(self, name):
            source = workbench.media_assets[name]
            path = resolve_asset(workbench.cache_root, source)
            size = source["bytes"]
            start, end = 0, size - 1
            range_header = self.headers.get("Range")
            if range_header:
                try:
                    units, value = range_header.split("=", 1)
                    first, last = value.split("-", 1)
                    if units != "bytes" or not first:
                        raise ValueError
                    start = int(first)
                    end = min(int(last), size - 1) if last else size - 1
                    if not 0 <= start <= end < size:
                        raise ValueError
                except ValueError:
                    self.send_response(HTTPStatus.REQUESTED_RANGE_NOT_SATISFIABLE)
                    self.send_header("Content-Range", f"bytes */{size}")
                    self.end_headers()
                    return
            self.send_response(HTTPStatus.PARTIAL_CONTENT if range_header else HTTPStatus.OK)
            with path.open("rb") as probe:
                header = probe.read(12)
            media_type = "audio/mpeg" if header[:3] == b"ID3" or header[:2] == b"\xff\xfb" else "audio/wav"
            self.send_header("Content-Type", media_type)
            self.send_header("Content-Length", str(end - start + 1))
            self.send_header("Accept-Ranges", "bytes")
            self.send_header("Cache-Control", "no-store")
            if range_header:
                self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
            self.end_headers()
            with path.open("rb") as stream:
                stream.seek(start)
                remaining = end - start + 1
                while remaining:
                    block = stream.read(min(65536, remaining))
                    if not block:
                        break
                    self.wfile.write(block)
                    remaining -= len(block)

        def log_message(self, format, *args):
            pass

    return Handler


def serve(workbench: Workbench, port: int) -> None:
    server = ThreadingHTTPServer(("127.0.0.1", port), make_handler(workbench))
    print(f"PERFORM private workbench: http://127.0.0.1:{server.server_port}/", flush=True)
    try:
        server.serve_forever()
    finally:
        server.server_close()
