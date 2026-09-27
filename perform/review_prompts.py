"""Open immutable dry-render audits as note-linked listening prompts."""

from __future__ import annotations

import hashlib
from pathlib import Path

from .session import SessionError, read_json, verify_asset

PROMPTS = {"short-word-onset-review", "isolated-low-energy-slot-review"}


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
        if report.get("schema") != "perform.dry-render-audit.v1" or report.get("selection_state") != "unselected-audition":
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
                if code not in PROMPTS:
                    raise SessionError(f"unknown dry audit prompt: {code}")
                result.append({"note_id": note_id, "source_event_ids": row["source_event_ids"],
                               "lyric": row["lyric"], "start": row["start"], "end": row["end"],
                               "rms": row["rms"], "code": code, "audit_sha256": digest})
        if set(source_notes) != covered.intersection(source_notes):
            raise SessionError("dry audit omitted a score note")
    return sorted(result, key=lambda item: (item["start"], item["code"]))
