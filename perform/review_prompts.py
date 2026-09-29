"""Open immutable dry-render audits as note-linked listening prompts."""

from __future__ import annotations

import hashlib
import math
from pathlib import Path

from .session import SessionError, read_json, verify_asset

SCHEMA_PROMPTS = {
    "perform.dry-render-audit.v1": {"short-word-onset-review", "isolated-low-energy-slot-review"},
    "perform.dry-render-audit.v2": {"short-note-slot-review", "isolated-low-energy-slot-review"},
}


def load_dry_audit_prompts(paths: list[Path], cache_root: Path, full_score: dict,
                           audition: dict) -> list[dict]:
    """Return only prompts whose report, dry audio and note links still match."""
    full_notes = {note["id"]: note for note in full_score["notes"]}
    audition_passages = {item["mix_job"]["sha256"]: item for item in audition["passages"]}
    covered: set[str] = set()
    result: list[dict] = []
    for path in paths:
        raw = path.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        verify_asset(cache_root, {"logical_id": f"dry-audit-{digest[:12]}",
                                  "sha256": digest, "bytes": len(raw)})
        report = read_json(path)
        allowed_prompts = SCHEMA_PROMPTS.get(report.get("schema"))
        if allowed_prompts is None or report.get("selection_state") != "unselected-audition":
            raise SessionError("unsupported or selected dry-render audit")
        matching_passage = audition_passages.get(report.get("mix_job_sha256"))
        if (matching_passage is None
                or report.get("session_sha256") != matching_passage["session"]["sha256"]
                or report["dry_vocal"]["sha256"] != matching_passage["dry_vocal"]["sha256"]):
            raise SessionError("dry audit does not describe the pinned audition")
        score = read_json(verify_asset(cache_root, report["performance_score"]))
        verify_asset(cache_root, report["dry_vocal"])
        for item in (report["engine"]["model"], report["engine"]["render_job"],
                     report["engine"]["render_receipt"]):
            verify_asset(cache_root, item)
        source_notes = {note["id"]: note for note in score["notes"]}
        rows = report.get("notes")
        if not isinstance(rows, list) or len(rows) != len(source_notes):
            raise SessionError("dry audit note coverage differs from its score")
        for row in rows:
            note_id = row["note_id"]
            if note_id in covered or note_id not in source_notes or note_id not in full_notes:
                raise SessionError(f"duplicate or unlinked dry audit note: {note_id}")
            source, full = source_notes[note_id], full_notes[note_id]
            for key, report_key in (("source_event_ids", "source_event_ids"), ("lyric", "lyric"),
                                    ("start", "start"), ("end", "end")):
                if row[report_key] != source[key] or source[key] != full[key]:
                    raise SessionError(f"dry audit note differs from score: {note_id} {key}")
            covered.add(note_id)
            for code in row["prompts"]:
                if code not in allowed_prompts:
                    raise SessionError(f"unknown dry audit prompt: {code}")
                result.append({"note_id": note_id, "source_event_ids": row["source_event_ids"],
                               "lyric": row["lyric"], "start": row["start"], "end": row["end"],
                               "rms": row["rms"], "code": code, "audit_sha256": digest})
        if set(source_notes) != covered.intersection(source_notes):
            raise SessionError("dry audit omitted a score note")
    return sorted(result, key=lambda item: (item["start"], item["code"]))


def load_source_pitch_prompts(path: Path, cache_root: Path, session: dict,
                              session_path: Path, score: dict,
                              score_sha256: str) -> tuple[list[dict], dict]:
    """Open only a complete pitch screen bound to the current source and score."""
    raw = path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    verify_asset(cache_root, {"logical_id": f"source-pitch-audit-{digest[:12]}",
                              "sha256": digest, "bytes": len(raw)})
    report = read_json(path)
    if (report.get("schema") != "perform.source-pitch-audit.v1"
            or report.get("selection_state") != "machine-screen-only"
            or report.get("session_id") != session["session_id"]
            or report.get("session_sha256") != hashlib.sha256(session_path.read_bytes()).hexdigest()
            or report.get("language") != score["language"]
            or report.get("performance_score", {}).get("sha256") != score_sha256
            or report.get("source_vocal", {}).get("sha256") != session["sources"]["vocal"]["sha256"]):
        raise SessionError("source pitch audit does not match this session and score")
    verify_asset(cache_root, report["performance_score"])
    verify_asset(cache_root, report["source_vocal"])
    notes = {note["id"]: note for note in score["notes"]}
    events = {event["id"]: event for event in session["events"]}
    rows = report.get("notes")
    if not isinstance(rows, list) or len(rows) != len(notes):
        raise SessionError("source pitch audit note coverage differs from score")
    seen = set()
    prompts = []
    statuses = {key: 0 for key in ("register-disagreement-review", "screened",
                                   "unstable-f0", "low-energy", "short-window")}
    for row in rows:
        note_id = row.get("note_id")
        if note_id in seen or note_id not in notes:
            raise SessionError(f"duplicate or unlinked source pitch note: {note_id}")
        seen.add(note_id)
        note = notes[note_id]
        for key, report_key in (("source_event_ids", "source_event_ids"),
                                ("start", "start"), ("end", "end"),
                                ("pitch", "score_pitch_midi")):
            if note[key] != row.get(report_key):
                raise SessionError(f"source pitch audit note differs from score: {note_id} {key}")
        status = row.get("status")
        if status not in statuses:
            raise SessionError(f"unknown source pitch status: {status}")
        statuses[status] += 1
        if row.get("status") == "register-disagreement-review":
            if any(not isinstance(row.get(key), (int, float)) or not math.isfinite(row[key])
                   for key in ("source_pitch_midi_yin", "score_minus_source_semitones")):
                raise SessionError(f"invalid source pitch estimate: {note_id}")
            if abs((note["pitch"] - row["source_pitch_midi_yin"])
                   - row["score_minus_source_semitones"]) > .01:
                raise SessionError(f"source pitch difference differs from score: {note_id}")
            first = events[note["source_event_ids"][0]]
            prompts.append({"note_id": note_id, "source_event_ids": note["source_event_ids"],
                            "lyric": note["lyric"], "start": note["start"], "end": note["end"],
                            "phrase_id": first.get("phrase_id", "unmapped"),
                            "occurrence": first.get("occurrence", 1),
                            "score_pitch_midi": row["score_pitch_midi"],
                            "source_pitch_midi_yin": row["source_pitch_midi_yin"],
                            "score_minus_source_semitones": row["score_minus_source_semitones"],
                            "audit_sha256": digest})
    summary = report.get("summary", {})
    if (len(seen) != len(notes) or summary.get("notes") != len(notes)
            or any(summary.get(key) != value for key, value in statuses.items())):
        raise SessionError("source pitch audit coverage or prompt count differs")
    return sorted(prompts, key=lambda item: (item["start"], item["note_id"])), summary
