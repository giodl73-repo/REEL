"""Loopback-only, cache-verified private score review server."""

from __future__ import annotations

import copy
import hashlib
import json
import mimetypes
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

from .analysis import analyze
from .assembly import open_audition_receipt
from .musicxml import read_score
from .performance_score import apply_score_candidate, new_score_candidate, validate_performance_score
from .review_prompts import load_dry_audit_prompts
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
                 dry_audit_paths: list[Path] | None = None):
        self.session = read_json(session_path)
        validate_session(self.session)
        self.cache_root = cache_root
        self.media = {key: verify_asset(cache_root, self.session["sources"][key]) for key in MEDIA}
        self.media_assets = {key: self.session["sources"][key] for key in MEDIA}
        verify_asset(cache_root, self.session["sources"]["score"])
        self.score_model = read_score(verify_asset(cache_root, self.session["sources"]["written_musicxml"]), self.session) if "written_musicxml" in self.session["sources"] else None
        self.candidate_path = candidate_path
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


def make_handler(workbench: Workbench):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            path = urlsplit(self.path).path
            if path == "/api/state":
                self._json({"session": workbench.session, "candidate": workbench.candidate,
                            "analysis": analyze(workbench.session), "written_score": workbench.score_model,
                            "performance_score": workbench.performance_score,
                            "review_prompts": workbench.review_prompts,
                            "score_candidate": workbench.score_candidate,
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
            if endpoint not in ("/api/edit", "/api/score-edit"):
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
                self._json(workbench.edit_score(change) if endpoint == "/api/score-edit" else workbench.edit(change))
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
