"""Cache-verified passage mix and receipt for an imported dry vocal audition.

This accepts a render from any local singing engine. It never synthesizes a
voice, promotes a score, or changes the imported backing or candidate.
"""

from __future__ import annotations

import hashlib
import json
import shutil
from pathlib import Path
from typing import Any

from .session import ID, SHA, SessionError, read_json, validate_candidate, validate_session, verify_asset
from .performance_score import validate_performance_score

MIX_JOB_SCHEMA = "perform.mix-job.v1"
MIX_RECEIPT_SCHEMA = "perform.mix-receipt.v1"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _asset(asset: Any, label: str) -> None:
    if not isinstance(asset, dict) or not isinstance(asset.get("logical_id"), str) or not asset["logical_id"]:
        raise SessionError(f"invalid {label} asset identity")
    digest = asset.get("sha256")
    if not isinstance(digest, str) or not SHA.fullmatch(digest):
        raise SessionError(f"invalid {label} hash")
    if asset.get("cache_uri") != f"cache://sha256/{digest}":
        raise SessionError(f"invalid {label} cache URI")
    if not isinstance(asset.get("bytes"), int) or asset["bytes"] < 1:
        raise SessionError(f"invalid {label} byte count")


def validate_mix_job(session: dict[str, Any], candidate_bytes: bytes, job: dict[str, Any]) -> None:
    if job.get("schema") != MIX_JOB_SCHEMA or job.get("session_id") != session["session_id"]:
        raise SessionError("mix job/session mismatch")
    if not isinstance(job.get("job_id"), str) or not ID.fullmatch(job["job_id"]):
        raise SessionError("invalid mix job ID")
    if job.get("candidate_sha256") != hashlib.sha256(candidate_bytes).hexdigest():
        raise SessionError("mix job/candidate hash mismatch")
    if job.get("backing_sha256") != session["sources"]["backing"]["sha256"]:
        raise SessionError("mix job/backing hash mismatch")
    if job.get("language") not in ("es", "en"):
        raise SessionError("mix language must be es or en")
    if job.get("selection_state") != "unselected-audition":
        raise SessionError("mix jobs cannot promote a take")
    gain = job.get("vocal_gain")
    if not isinstance(gain, (int, float)) or isinstance(gain, bool) or not 0 <= gain <= 4:
        raise SessionError("vocal gain must be between 0 and 4")
    _asset(job.get("dry_vocal"), "dry vocal")
    engine = job.get("engine")
    if not isinstance(engine, dict) or not isinstance(engine.get("engine_id"), str) or not engine["engine_id"]:
        raise SessionError("engine identity required")
    if engine.get("voice_kind") not in ("synthetic", "human"):
        raise SessionError("voice kind required")
    _asset(engine.get("model"), "engine model")
    if engine["engine_id"] == "openutau-diffsinger":
        _asset(job.get("performance_score"), "performance score")
        for key in ("render_job", "render_receipt"):
            _asset(engine.get(key), f"engine {key}")
        if not isinstance(engine.get("singer_id"), str) or not ID.fullmatch(engine["singer_id"]):
            raise SessionError("OpenUtau mix singer ID required")
        if "voice_color" in engine and (not isinstance(engine["voice_color"], str)
                                        or not engine["voice_color"].strip()):
            raise SessionError("invalid OpenUtau mix voice color")
    if engine["voice_kind"] == "human":
        permission = engine.get("permission")
        if not isinstance(permission, dict) or permission.get("speaker_id") != engine.get("speaker_id"):
            raise SessionError("human voice speaker/permission mismatch")
        if (permission.get("mode") != "synthesized-singing"
                or permission.get("use") != "private-audition"
                or permission.get("model_sha256") != engine["model"]["sha256"]
                or job["language"] not in permission.get("languages", [])):
            raise SessionError("human voice permission does not cover this use")
        _asset(permission.get("receipt"), "voice permission receipt")


def _verify_permission_record(path: Path, job: dict[str, Any]) -> None:
    """Check the project-owned record's declared scope; humans verify its authority."""
    record = read_json(path)
    engine = job["engine"]
    if (record.get("schema") != "perform.voice-permission.v1"
            or record.get("decision") != "approved"
            or record.get("speaker_id") != engine["speaker_id"]
            or record.get("model_sha256") != engine["model"]["sha256"]
            or record.get("mode") != "synthesized-singing"
            or record.get("use") != "private-audition"
            or job["language"] not in record.get("languages", [])
            or not isinstance(record.get("recorded_by"), str)
            or not record["recorded_by"].strip()):
        raise SessionError("voice permission record does not authorize this job scope")


def _verify_openutau_chain(cache_root: Path, session: dict[str, Any], job: dict[str, Any]) -> None:
    """Bind a scored audition to the exact engine job, receipt, and vocal bytes."""
    engine = job["engine"]
    score = read_json(verify_asset(cache_root, job["performance_score"]))
    validate_performance_score(session, score)
    if score["language"] != job["language"]:
        raise SessionError("mix/performance-score language mismatch")
    render_job = read_json(verify_asset(cache_root, engine["render_job"]))
    render_receipt = read_json(verify_asset(cache_root, engine["render_receipt"]))
    model = read_json(verify_asset(cache_root, engine["model"]))
    from .openutau_engine import validate_job
    from .performance_score import _seconds, _tempo_map
    validate_job(render_job)
    try:
        import yaml
    except ImportError as exc:
        raise SessionError("OpenUtau score verification requires PyYAML") from exc
    project = yaml.safe_load(verify_asset(cache_root, render_job["ustx"]).read_text(encoding="utf-8"))
    tempos = _tempo_map(project)
    notes = []
    for part in project["voice_parts"]:
        for note in part["notes"]:
            tick = int(part.get("position", 0)) + int(note["position"])
            notes.append((session["passage"]["start"] + _seconds(tick, tempos),
                          session["passage"]["start"] + _seconds(tick + int(note["duration"]), tempos),
                          int(note["tone"]), note["lyric"]))
    notes.sort(key=lambda item: item[0])
    if len(notes) != len(score["notes"]) or any(
        abs(start - source["start"]) > .002 or abs(end - source["end"]) > .002
        or pitch != source["pitch"] or lyric != source["lyric"]
        for (start, end, pitch, lyric), source in zip(notes, score["notes"])
    ):
        raise SessionError("OpenUtau USTX notes differ from the pinned performance score")
    if (render_receipt.get("schema") != "perform.openutau-receipt.v1"
            or render_receipt.get("job_sha256") != engine["render_job"]["sha256"]
            or render_receipt.get("job_id") != render_job["job_id"]
            or render_receipt.get("selection_state") != "technical-audition-only"
            or render_receipt.get("language") != job["language"]
            or render_job["language"] != job["language"]):
        raise SessionError("OpenUtau render receipt/job mismatch")
    if (render_receipt.get("dry_vocal", {}).get("sha256") != job["dry_vocal"]["sha256"]
            or render_receipt["dry_vocal"].get("bytes") != job["dry_vocal"]["bytes"]
            or render_receipt["dry_vocal"].get("cache_uri") != job["dry_vocal"]["cache_uri"]):
        raise SessionError("mix dry vocal differs from OpenUtau render")
    if (render_receipt.get("singer_id") != engine["singer_id"]
            or render_job["singer_id"] != engine["singer_id"]
            or render_receipt.get("voice_color") != engine.get("voice_color")
            or render_job.get("voice_color") != engine.get("voice_color")
            or render_receipt.get("singer_model_id") != model.get("model_id")
            or render_job["singer_model_id"] != model.get("model_id")
            or render_receipt.get("singer_bundle_sha256") != engine["model"]["sha256"]
            or render_job["singer_bundle_sha256"] != engine["model"]["sha256"]
            or render_receipt.get("vocoder_model_id") != render_job["vocoder_model_id"]
            or render_receipt.get("vocoder_bundle_sha256") != render_job["vocoder_bundle_sha256"]
            or render_receipt.get("runtime_core") != render_job["runtime_core"]
            or render_receipt.get("ustx") != render_job["ustx"]):
        raise SessionError("OpenUtau singer/model/source mismatch")


def _cache_output(cache_root: Path, output: Path) -> dict[str, Any]:
    digest = sha256(output)
    target = cache_root / "objects" / "sha256" / digest[:2] / digest
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        if target.stat().st_size != output.stat().st_size or sha256(target) != digest:
            raise SessionError("cache collision or damaged existing output")
    else:
        temporary = target.with_name(target.name + ".ingesting")
        shutil.copyfile(output, temporary)
        if temporary.stat().st_size != output.stat().st_size or sha256(temporary) != digest:
            temporary.unlink(missing_ok=True)
            raise SessionError("output cache ingestion failed")
        temporary.replace(target)
    return {"sha256": digest, "bytes": output.stat().st_size, "cache_uri": f"cache://sha256/{digest}"}


def mix_passage(session_path: Path, candidate_path: Path, job_path: Path,
                cache_root: Path, output_dir: Path) -> dict[str, Any]:
    try:
        import numpy as np
        import soundfile as sf
    except ImportError as exc:
        raise SessionError("mixing requires numpy and soundfile; install requirements-audio.txt") from exc

    session = read_json(session_path)
    validate_session(session)
    candidate_bytes = candidate_path.read_bytes()
    validate_candidate(session, json.loads(candidate_bytes))
    job = read_json(job_path)
    validate_mix_job(session, candidate_bytes, job)
    backing_path = verify_asset(cache_root, session["sources"]["backing"])
    dry_path = verify_asset(cache_root, job["dry_vocal"])
    verify_asset(cache_root, job["engine"]["model"])
    if job["engine"]["engine_id"] == "openutau-diffsinger":
        _verify_openutau_chain(cache_root, session, job)
    if job["engine"]["voice_kind"] == "human":
        permission_path = verify_asset(cache_root, job["engine"]["permission"]["receipt"])
        _verify_permission_record(permission_path, job)

    start, end = session["passage"]["start"], session["passage"]["end"]
    with sf.SoundFile(backing_path) as backing_file, sf.SoundFile(dry_path) as vocal_file:
        if backing_file.samplerate != vocal_file.samplerate:
            raise SessionError("backing and dry vocal sample rates differ")
        if vocal_file.channels not in (1, backing_file.channels):
            raise SessionError("dry vocal channel layout differs from backing")
        first = round(start * backing_file.samplerate)
        frames = round(end * backing_file.samplerate) - first
        if backing_file.frames < first + frames or vocal_file.frames > frames:
            raise SessionError("backing too short or dry vocal exceeds passage")
        backing_file.seek(first)
        backing = backing_file.read(frames, dtype="float32", always_2d=True)
        vocal = vocal_file.read(dtype="float32", always_2d=True)
        sample_rate = backing_file.samplerate
    if vocal.shape[1] == 1 and backing.shape[1] > 1:
        vocal = np.repeat(vocal, backing.shape[1], axis=1)
    if not np.isfinite(backing).all() or not np.isfinite(vocal).all():
        raise SessionError("non-finite audio samples")
    padded = np.zeros_like(backing)
    padded[:len(vocal)] = vocal
    mixed = backing + float(job["vocal_gain"]) * padded
    prelimit_peak = float(np.max(np.abs(mixed)))
    scale = min(1.0, 0.98 / prelimit_peak) if prelimit_peak else 1.0
    output_dir.mkdir(parents=True, exist_ok=True)
    output = output_dir / f"{job['job_id']}-mix.wav"
    receipt_path = output_dir / f"{job['job_id']}-receipt.json"
    if output.exists() or receipt_path.exists():
        raise SessionError("refusing to overwrite an existing mix or receipt")
    sf.write(output, mixed * scale, sample_rate, subtype="PCM_24")
    output_asset = _cache_output(cache_root, output)
    receipt = {
        "schema": MIX_RECEIPT_SCHEMA, "job_id": job["job_id"], "session_id": session["session_id"],
        "selection_state": "unselected-audition", "language": job["language"],
        "session_sha256": sha256(session_path), "score_source": session["sources"]["score"],
        "candidate_sha256": job["candidate_sha256"], "backing": session["sources"]["backing"],
        "dry_vocal": job["dry_vocal"], "engine": job["engine"],
        "performance_score": job.get("performance_score"),
        "vocal_gain": job["vocal_gain"], "passage": session["passage"],
        "sample_rate": sample_rate, "channels": int(backing.shape[1]), "frames": frames,
        "prelimit_peak": prelimit_peak, "scale": scale, "output": output_asset,
        "processing": "float32 sum then common peak scale to at most 0.98; PCM24 output",
    }
    receipt_path.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    receipt["receipt_asset"] = _cache_output(cache_root, receipt_path)
    return receipt
