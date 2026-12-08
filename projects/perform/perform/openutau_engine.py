"""Private local OpenUtau render adapter with hash-bound inputs and receipt."""

from __future__ import annotations

import array
import json
import subprocess
import wave
from pathlib import Path
from typing import Any

from .mix import _cache_output, sha256
from .model_registry import verify_model
from .session import ID, SHA, SessionError, read_json, verify_asset

SCHEMA = "perform.openutau-job.v1"


def validate_job(job: dict[str, Any]) -> None:
    if (job.get("schema") != SCHEMA or not isinstance(job.get("job_id"), str)
            or not ID.fullmatch(job["job_id"])
            or job.get("selection_state") != "technical-audition-only"
            or job.get("language") not in ("es", "en")
            or not isinstance(job.get("singer_id"), str) or not ID.fullmatch(job["singer_id"])):
        raise SessionError("invalid OpenUtau engine job")
    if "voice_color" in job and (not isinstance(job["voice_color"], str) or not job["voice_color"].strip()):
        raise SessionError("voice color must name an installed singer mode")
    for key in ("singer_model_id", "vocoder_model_id"):
        if not isinstance(job.get(key), str) or not ID.fullmatch(job[key]):
            raise SessionError(f"invalid {key}")
    for key in ("singer_bundle_sha256", "vocoder_bundle_sha256"):
        if not isinstance(job.get(key), str) or not SHA.fullmatch(job[key]):
            raise SessionError(f"invalid {key}")
    for key in ("ustx", "runtime_core"):
        asset = job.get(key)
        if (not isinstance(asset, dict) or not isinstance(asset.get("sha256"), str)
                or not SHA.fullmatch(asset["sha256"])
                or asset.get("cache_uri") != f"cache://sha256/{asset['sha256']}"
                or not isinstance(asset.get("logical_id"), str) or not asset["logical_id"]
                or not isinstance(asset.get("bytes"), int) or asset["bytes"] < 1):
            raise SessionError(f"invalid {key} asset")


def render_openutau(job_path: Path, singer_bundle_path: Path, vocoder_bundle_path: Path,
                    runtime_root: Path, singer_root: Path, vocoder_root: Path,
                    cache_root: Path, output_dir: Path) -> dict[str, Any]:
    job = read_json(job_path)
    validate_job(job)
    singer_bundle, vocoder_bundle = read_json(singer_bundle_path), read_json(vocoder_bundle_path)
    if singer_bundle.get("component_kind", "singer") != "singer" or singer_bundle.get("voice_kind") != "synthetic":
        raise SessionError("this adapter accepts only a registered synthetic singer")
    if vocoder_bundle.get("component_kind") != "vocoder":
        raise SessionError("vocoder bundle required")
    if (job.get("singer_model_id") != singer_bundle["model_id"]
            or job.get("vocoder_model_id") != vocoder_bundle["model_id"]
            or job.get("singer_bundle_sha256") != sha256(singer_bundle_path)
            or job.get("vocoder_bundle_sha256") != sha256(vocoder_bundle_path)):
        raise SessionError("job/model bundle identity mismatch")
    verify_model(singer_bundle, singer_root, cache_root)
    verify_model(vocoder_bundle, vocoder_root, cache_root)
    installed_singer = (runtime_root.resolve(strict=True) / "Singers" / job["singer_id"]).resolve(strict=True)
    if singer_root.resolve(strict=True) != installed_singer:
        raise SessionError("verified singer root differs from the OpenUtau singer ID")
    ustx = verify_asset(cache_root, job["ustx"])
    core = verify_asset(cache_root, job["runtime_core"])
    installed_core = runtime_root / "OpenUtau.Core.dll"
    if not installed_core.is_file() or sha256(installed_core) != sha256(core):
        raise SessionError("installed OpenUtau core differs from pinned runtime")
    if output_dir.exists() and any(output_dir.iterdir()):
        raise SessionError("refusing to overwrite an existing engine output")
    output_dir.mkdir(parents=True, exist_ok=True)
    host = Path(__file__).resolve().parent.parent / "engines" / "openutau-host.ps1"
    command = ["pwsh", "-NoProfile", "-File", str(host), "-Ustx", str(ustx),
               "-OutputBase", str(output_dir / f"{job['job_id']}.wav"),
               "-OpenUtauRoot", str(runtime_root), "-SingerId", job["singer_id"]]
    if job.get("voice_color"):
        command.extend(["-VoiceColor", job["voice_color"]])
    result = subprocess.run(command, capture_output=True, text=True, timeout=180, check=False)
    if result.returncode:
        raise SessionError(f"OpenUtau host failed: {result.stderr.strip() or result.stdout.strip()}")
    outputs = list(output_dir.glob(f"{job['job_id']}_*.wav"))
    if len(outputs) != 1:
        raise SessionError("OpenUtau host did not return one track WAV")
    output = output_dir / f"{job['job_id']}-dry.wav"
    outputs[0].rename(output)
    with wave.open(str(output), "rb") as audio:
        if audio.getnframes() <= 0 or audio.getframerate() <= 0 or audio.getsampwidth() != 2:
            raise SessionError("OpenUtau rendered empty audio")
        frames, sample_rate, channels = audio.getnframes(), audio.getframerate(), audio.getnchannels()
        samples = array.array("h", audio.readframes(frames))
    peak = max((abs(value) for value in samples), default=0) / 32768
    if peak < 0.001:
        raise SessionError("OpenUtau rendered silence")
    receipt = {"schema": "perform.openutau-receipt.v1", "job_id": job["job_id"],
               "selection_state": "technical-audition-only", "language": job["language"],
               "job_sha256": sha256(job_path), "ustx": job["ustx"],
               "singer_id": job["singer_id"], "singer_model_id": singer_bundle["model_id"],
               "voice_color": job.get("voice_color"),
               "singer_bundle_sha256": sha256(singer_bundle_path),
               "vocoder_model_id": vocoder_bundle["model_id"],
               "vocoder_bundle_sha256": sha256(vocoder_bundle_path),
               "runtime_core": job["runtime_core"], "host_sha256": sha256(host),
               "frames": frames, "sample_rate": sample_rate, "channels": channels,
               "peak": peak,
               "dry_vocal": _cache_output(cache_root, output)}
    receipt_path = output_dir / f"{job['job_id']}-receipt.json"
    receipt_path.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    receipt["receipt_asset"] = _cache_output(cache_root, receipt_path)
    return receipt
