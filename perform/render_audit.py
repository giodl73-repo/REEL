"""Measure source-linked dry vocal note energy without deciding musical quality."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

from .mix import _verify_openutau_chain, sha256, validate_mix_job
from .performance_score import validate_performance_score
from .session import SessionError, read_json, validate_candidate, validate_session, verify_asset

SCHEMA = "perform.dry-render-audit.v1"


def audit_dry_render(session_path: Path, candidate_path: Path, mix_job_path: Path,
                     cache_root: Path, output_path: Path) -> dict:
    """Write review prompts tied to the exact score, dry vocal, model and job."""
    try:
        import numpy as np
        import soundfile as sf
    except ImportError as exc:
        raise SessionError("dry-render audit requires numpy and soundfile") from exc

    session = read_json(session_path)
    validate_session(session)
    candidate_bytes = candidate_path.read_bytes()
    validate_candidate(session, json.loads(candidate_bytes))
    job = read_json(mix_job_path)
    validate_mix_job(session, candidate_bytes, job)
    if "performance_score" not in job:
        raise SessionError("dry-render audit requires a source-linked performance score")
    score = read_json(verify_asset(cache_root, job["performance_score"]))
    validate_performance_score(session, score)
    if score["language"] != job["language"]:
        raise SessionError("dry-render audit language differs from score")
    verify_asset(cache_root, session["sources"]["backing"])
    verify_asset(cache_root, job["engine"]["model"])
    dry_path = verify_asset(cache_root, job["dry_vocal"])
    if job["engine"]["engine_id"] == "openutau-diffsinger":
        _verify_openutau_chain(cache_root, session, job)
    elif job["engine"]["voice_kind"] == "human":
        from .mix import _verify_permission_record
        permission = verify_asset(cache_root, job["engine"]["permission"]["receipt"])
        _verify_permission_record(permission, job)
    vocal, rate = sf.read(dry_path, dtype="float32", always_2d=True)
    if not np.isfinite(vocal).all():
        raise SessionError("non-finite dry vocal samples")
    origin = session["passage"]["start"]
    rows = []
    for note in score["notes"]:
        first = round((note["start"] - origin) * rate)
        last = round((note["end"] - origin) * rate)
        if first < 0 or last <= first or last > len(vocal):
            raise SessionError(f"note {note['id']} outside rendered dry vocal")
        signal = vocal[first:last]
        rows.append({"note_id": note["id"], "source_event_ids": note["source_event_ids"],
                     "lyric": note["lyric"], "start": note["start"], "end": note["end"],
                     "duration_seconds": round(note["end"] - note["start"], 6),
                     "rms": round(float(np.sqrt(np.mean(signal ** 2))), 9),
                     "peak": round(float(np.max(np.abs(signal))), 9), "prompts": []})
    reference = float(np.median([row["rms"] for row in rows if row["duration_seconds"] >= .12]))
    if reference <= 0:
        raise SessionError("dry vocal has no measurable reference note signal")
    for index, row in enumerate(rows):
        if row["lyric"] != "+" and row["duration_seconds"] < .12:
            row["prompts"].append("short-word-onset-review")
        if not 0 < index < len(rows) - 1 or row["duration_seconds"] < .06:
            continue
        before, after = rows[index - 1], rows[index + 1]
        touching = (row["start"] - before["end"] <= .02
                    and after["start"] - row["end"] <= .02)
        neighbor_floor = min(before["rms"], after["rms"])
        if touching and neighbor_floor >= reference / 4 and row["rms"] <= .15 * neighbor_floor:
            row["prompts"].append("isolated-low-energy-slot-review")
    summary = {"notes": len(rows),
               "short_word_onsets": sum("short-word-onset-review" in row["prompts"] for row in rows),
               "isolated_low_energy_slots": sum("isolated-low-energy-slot-review" in row["prompts"] for row in rows)}
    report = {"schema": SCHEMA, "session_id": session["session_id"], "mix_job_id": job["job_id"],
              "language": job["language"], "selection_state": "unselected-audition",
              "session_sha256": sha256(session_path),
              "candidate_sha256": hashlib.sha256(candidate_bytes).hexdigest(),
              "mix_job_sha256": sha256(mix_job_path), "performance_score": job["performance_score"],
              "dry_vocal": job["dry_vocal"], "engine": job["engine"],
              "sample_rate": rate, "frames": len(vocal), "channels": vocal.shape[1],
              "reference_note_rms": round(reference, 9),
              "thresholds": {"short_word_onset_seconds": .12,
                             "isolated_low_energy_ratio_to_quieter_neighbor": .15,
                             "maximum_neighbor_gap_seconds": .02,
                             "minimum_neighbor_rms_ratio_to_reference": .25},
              "summary": summary, "notes": rows,
              "claim_boundary": "Signal and slot-length prompts only. Quiet consonants, rests and phrasing may be intentional. No note, word, score or take is corrected or selected."}
    output_path.parent.mkdir(parents=True, exist_ok=True)
    if output_path.exists():
        raise SessionError("refusing to overwrite an existing dry-render audit")
    output_path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return report
