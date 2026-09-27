"""Assemble source-linked, separately verified vocal passages on one song clock."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import Any

from .mix import _cache_output, _verify_openutau_chain, sha256, validate_mix_job
from .session import ID, SessionError, read_json, validate_candidate, validate_session, verify_asset

ASSEMBLY_JOB_SCHEMA = "perform.song-assembly-job.v1"
ASSEMBLY_RECEIPT_SCHEMA = "perform.song-assembly-receipt.v1"


def _exact_asset(cache_root: Path, item: Any, label: str) -> Path:
    if not isinstance(item, dict) or not item.get("logical_id"):
        raise SessionError(f"{label} lacks a logical ID")
    return verify_asset(cache_root, item)


def _source_event_matches(source: dict[str, Any], passage: dict[str, Any]) -> bool:
    # The passage may propose English and append evidence. A historical passage
    # may predate a later alignment's phrase label; preserve that discrepancy
    # in the assembly receipt while requiring its event/clock/score identity.
    for key, value in source.items():
        if key in ("english", "phrase_id"):
            continue
        if key == "evidence":
            if not passage.get("evidence", "").startswith(value):
                return False
        elif key in passage and passage[key] != value:
            return False
        elif key not in passage and key in ("id", "start", "end", "spanish", "pitch_candidate"):
            return False
    return True


def assemble_song(job_path: Path, cache_root: Path, output_dir: Path) -> dict[str, Any]:
    """Reject altered sources or incomplete event coverage before writing audio."""
    try:
        import numpy as np
        import soundfile as sf
    except ImportError as exc:
        raise SessionError("assembly requires numpy and soundfile; install requirements-audio.txt") from exc

    job = read_json(job_path)
    if job.get("schema") != ASSEMBLY_JOB_SCHEMA or not isinstance(job.get("job_id"), str) or not ID.fullmatch(job["job_id"]):
        raise SessionError("invalid song assembly job")
    if job.get("selection_state") != "unselected-audition" or job.get("language") not in ("es", "en"):
        raise SessionError("song assembly must remain an unselected language audition")
    full_path = _exact_asset(cache_root, job.get("song_session"), "song session")
    full = read_json(full_path)
    validate_session(full)
    backing_asset = full["sources"].get("backing")
    if not isinstance(backing_asset, dict) or job.get("backing_sha256") != backing_asset.get("sha256"):
        raise SessionError("assembly backing differs from song session")
    backing_path = verify_asset(cache_root, backing_asset)
    if job.get("song_session", {}).get("sha256") != sha256(full_path):
        raise SessionError("assembly song-session hash differs")
    source_events = {event["id"]: event for event in full["events"]}
    if len(source_events) != len(full["events"]):
        raise SessionError("duplicate full-song source event ID")
    passages = job.get("passages")
    if not isinstance(passages, list) or not passages:
        raise SessionError("song assembly requires at least one passage")
    used: set[str] = set()
    phrase_id_differences = []
    previous_end = -1.0
    verified = []
    for index, item in enumerate(passages):
        if not isinstance(item, dict):
            raise SessionError("invalid assembly passage")
        session_path = _exact_asset(cache_root, item.get("session"), f"passage {index} session")
        candidate_path = _exact_asset(cache_root, item.get("candidate"), f"passage {index} candidate")
        mix_job_path = _exact_asset(cache_root, item.get("mix_job"), f"passage {index} mix job")
        receipt_path = _exact_asset(cache_root, item.get("mix_receipt"), f"passage {index} mix receipt")
        session = read_json(session_path)
        validate_session(session)
        candidate_bytes = candidate_path.read_bytes()
        validate_candidate(session, json.loads(candidate_bytes))
        mix_job = read_json(mix_job_path)
        validate_mix_job(session, candidate_bytes, mix_job)
        receipt = read_json(receipt_path)
        start, end = session["passage"]["start"], session["passage"]["end"]
        if start < previous_end or start < full["passage"]["start"] or end > full["passage"]["end"]:
            raise SessionError("assembly passages overlap or leave the song clock")
        previous_end = end
        for key in ("original", "score", "backing"):
            if session["sources"][key]["sha256"] != full["sources"][key]["sha256"]:
                raise SessionError(f"passage {index} {key} differs from full song")
        for event in session["events"]:
            event_id = event["id"]
            if event_id in used or event_id not in source_events or not _source_event_matches(source_events[event_id], event):
                raise SessionError("assembly event duplicated, missing, or differs from full song")
            used.add(event_id)
            if event.get("phrase_id") != source_events[event_id].get("phrase_id"):
                phrase_id_differences.append({"event_id": event_id,
                                              "song_phrase_id": source_events[event_id].get("phrase_id"),
                                              "passage_phrase_id": event.get("phrase_id")})
        if (mix_job["backing_sha256"] != backing_asset["sha256"]
                or mix_job["language"] != job["language"]
                or receipt.get("schema") != "perform.mix-receipt.v1"
                or receipt.get("job_id") != mix_job["job_id"]
                or receipt.get("session_id") != session["session_id"]
                or receipt.get("session_sha256") != sha256(session_path)
                or receipt.get("candidate_sha256") != hashlib.sha256(candidate_bytes).hexdigest()
                or receipt.get("backing") != backing_asset
                or receipt.get("dry_vocal") != mix_job["dry_vocal"]
                or receipt.get("performance_score") != mix_job.get("performance_score")
                or receipt.get("engine") != mix_job["engine"]
                or receipt.get("vocal_gain") != mix_job["vocal_gain"]
                or receipt.get("passage") != session["passage"]
                or receipt.get("language") != job["language"]
                or receipt.get("selection_state") != "unselected-audition"):
            raise SessionError("assembly mix receipt does not match pinned passage job")
        dry_path = verify_asset(cache_root, mix_job["dry_vocal"])
        verify_asset(cache_root, mix_job["engine"]["model"])
        if mix_job["engine"]["engine_id"] == "openutau-diffsinger":
            _verify_openutau_chain(cache_root, session, mix_job)
        elif mix_job["engine"]["voice_kind"] == "human":
            from .mix import _verify_permission_record
            permission_path = verify_asset(cache_root, mix_job["engine"]["permission"]["receipt"])
            _verify_permission_record(permission_path, mix_job)
        output_asset = receipt.get("output")
        if not isinstance(output_asset, dict):
            raise SessionError("passage receipt lacks its mixed output")
        verify_asset(cache_root, output_asset)
        verified.append((item, session, mix_job, receipt, dry_path))
    if used != set(source_events):
        raise SessionError(f"assembly leaves {len(set(source_events) - used)} source events uncovered")

    with sf.SoundFile(backing_path) as backing_file:
        if backing_file.frames < round(full["passage"]["end"] * backing_file.samplerate):
            raise SessionError("backing shorter than full song clock")
        rate = backing_file.samplerate
        channels = backing_file.channels
        backing = backing_file.read(dtype="float32", always_2d=True)
    mixed = backing.copy()
    passage_receipts = []
    for item, session, mix_job, receipt, dry_path in verified:
        with sf.SoundFile(dry_path) as vocal_file:
            if vocal_file.samplerate != rate or vocal_file.channels not in (1, channels):
                raise SessionError("assembly dry vocal format differs from backing")
            vocal = vocal_file.read(dtype="float32", always_2d=True)
        first = round(session["passage"]["start"] * rate)
        maximum = round(session["passage"]["end"] * rate) - first
        if len(vocal) > maximum:
            raise SessionError("assembly dry vocal exceeds its pinned passage")
        if vocal.shape[1] == 1 and channels > 1:
            vocal = np.repeat(vocal, channels, axis=1)
        if not np.isfinite(vocal).all():
            raise SessionError("non-finite vocal samples")
        mixed[first:first + len(vocal)] += float(mix_job["vocal_gain"]) * vocal
        passage_receipts.append({"session": item["session"], "mix_job": item["mix_job"],
                                 "mix_receipt": item["mix_receipt"], "source_event_ids": [e["id"] for e in session["events"]],
                                 "start": session["passage"]["start"], "end": session["passage"]["end"],
                                 "dry_vocal": mix_job["dry_vocal"], "gain": mix_job["vocal_gain"]})
    if not np.isfinite(mixed).all():
        raise SessionError("non-finite assembled audio")
    peak = float(np.max(np.abs(mixed)))
    scale = min(1.0, 0.98 / peak) if peak else 1.0
    output_dir.mkdir(parents=True, exist_ok=True)
    output = output_dir / f"{job['job_id']}-mix.wav"
    receipt_path = output_dir / f"{job['job_id']}-receipt.json"
    if output.exists() or receipt_path.exists():
        raise SessionError("refusing to overwrite existing assembly output")
    sf.write(output, mixed * scale, rate, subtype="PCM_24")
    output_asset = _cache_output(cache_root, output)
    result = {"schema": ASSEMBLY_RECEIPT_SCHEMA, "job_id": job["job_id"],
              "job_sha256": sha256(job_path), "selection_state": "unselected-audition",
              "language": job["language"], "song_session": job["song_session"], "backing": backing_asset,
              "source_event_count": len(source_events), "passages": passage_receipts,
              "source_phrase_id_differences": phrase_id_differences,
              "sample_rate": rate, "channels": channels, "frames": len(mixed),
              "prelimit_peak": peak, "scale": scale, "output": output_asset,
              "processing": "float32 sum of exact backing and pinned dry vocals; one global peak scale to at most 0.98; PCM24 output"}
    receipt_path.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    result["receipt_asset"] = _cache_output(cache_root, receipt_path)
    return result
