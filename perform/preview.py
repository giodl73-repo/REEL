"""Versioned private OpenUtau preview from a saved performance-score candidate."""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess
from typing import Any

from .mix import _cache_output, sha256, validate_mix_job
from .openutau_engine import validate_job
from .performance_score import validate_performance_score
from .session import ID, SessionError, read_json, validate_candidate, validate_session, verify_asset

PROFILE_SCHEMA = "perform.openutau-preview-profile.v1"
PLAN_SCHEMA = "perform.openutau-preview-plan.v1"
RECEIPT_SCHEMA = "perform.openutau-preview-receipt.v1"


def _rust_binary() -> Path:
    root = Path(__file__).resolve().parent.parent
    binary = Path(os.environ["PERFORM_RUST_BIN"]) if "PERFORM_RUST_BIN" in os.environ else root / "target" / "debug" / ("perform.exe" if os.name == "nt" else "perform")
    if "PERFORM_RUST_BIN" not in os.environ:
        try:
            subprocess.run(["cargo", "build", "--locked", "--bin", "perform"], cwd=root,
                           check=True, capture_output=True, text=True)
        except (OSError, subprocess.CalledProcessError) as exc:
            raise SessionError(f"cannot build PERFORM Rust score preparer: {exc}") from exc
    if not binary.is_file():
        raise SessionError(f"PERFORM Rust executable missing: {binary}")
    return binary


def _asset(cache_root: Path, path: Path, logical_id: str) -> dict[str, Any]:
    return {"logical_id": logical_id, **_cache_output(cache_root, path)}


def _write_new(path: Path, value: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        raise SessionError(f"refusing to overwrite preview artifact: {path.name}")
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def _profile(path: Path, cache_root: Path) -> dict[str, Any]:
    profile = read_json(path)
    if (profile.get("schema") != PROFILE_SCHEMA
            or profile.get("selection_state") != "technical-audition-only"
            or profile.get("voice_kind") != "synthetic"
            or profile.get("engine_id") != "openutau-diffsinger"
            or profile.get("processing_mode") != "local"
            or profile.get("license_scope") != "private-technical-audition-only"
            or profile.get("language") not in ("es", "en")
            or not isinstance(profile.get("profile_id"), str)
            or not ID.fullmatch(profile["profile_id"])
            or not isinstance(profile.get("singer_id"), str)
            or not ID.fullmatch(profile["singer_id"])
            or not isinstance(profile.get("phonemizer"), str)
            or not profile["phonemizer"].startswith("OpenUtau.Core.")
            or not isinstance(profile.get("voice_color"), str)
            or not profile["voice_color"].strip()
            or not isinstance(profile.get("vocal_gain"), (int, float))
            or isinstance(profile["vocal_gain"], bool)
            or not 0 <= profile["vocal_gain"] <= 4):
        raise SessionError("invalid synthetic OpenUtau preview profile")
    for field in ("singer_bundle", "vocoder_bundle", "runtime_core", "terms"):
        if not isinstance(profile.get(field), dict):
            raise SessionError(f"missing preview {field} asset")
        verify_asset(cache_root, profile[field])
    singer = read_json(verify_asset(cache_root, profile["singer_bundle"]))
    vocoder = read_json(verify_asset(cache_root, profile["vocoder_bundle"]))
    if (singer.get("component_kind") != "singer" or singer.get("voice_kind") != "synthetic"
            or vocoder.get("component_kind") != "vocoder"):
        raise SessionError("preview requires a synthetic singer and vocoder")
    return profile


def prepare_openutau_preview(session_path: Path, candidate_path: Path, score_path: Path,
                              score_candidate_path: Path, profile_path: Path,
                              cache_root: Path, output_root: Path) -> tuple[dict, Path]:
    session, score = map(read_json, (session_path, score_path))
    validate_session(session)
    for source in session["sources"].values():
        verify_asset(cache_root, source)
    candidate = read_json(candidate_path)
    validate_candidate(session, candidate)
    validate_performance_score(session, score)
    profile = _profile(profile_path, cache_root)
    if score["language"] != profile["language"]:
        raise SessionError("preview singer language differs from score")
    rust_binary = _rust_binary()
    inputs = {name: sha256(path) for name, path in (
        ("session", session_path), ("candidate", candidate_path),
        ("score", score_path), ("score_candidate", score_candidate_path),
        ("profile", profile_path))}
    package = Path(__file__).resolve().parent
    inputs["implementation"] = sha256(Path(__file__))
    inputs["score_preparer"] = sha256(rust_binary)
    inputs["singer_binder"] = inputs["score_preparer"]
    inputs["engine_adapter"] = sha256(package / "openutau_engine.py")
    inputs["mixer"] = sha256(package / "mix.py")
    inputs["engine_host"] = sha256(package.parent / "engines" / "openutau-host.ps1")
    identity = hashlib.sha256(json.dumps(inputs, sort_keys=True).encode("utf-8")).hexdigest()[:20]
    output_dir = output_root / f"preview-{identity}"
    plan_path = output_dir / "plan.json"
    if plan_path.exists():
        plan = read_json(plan_path)
        if plan.get("schema") != PLAN_SCHEMA or plan.get("input_hashes") != inputs:
            raise SessionError("preview plan differs from current inputs")
        for name in ("effective_score", "singer_free_ustx", "score_preparation_receipt", "singer_binding_receipt", "singer_ustx", "engine_job"):
            verify_asset(cache_root, plan[name])
        return plan, output_dir
    if output_dir.exists() and any(output_dir.iterdir()):
        raise SessionError("preview directory contains unregistered files")
    for name, path in (("session", session_path), ("source-score", score_path),
                       ("score-candidate", score_candidate_path)):
        _asset(cache_root, path, f"preview-{identity}-{name}")
    output_dir.mkdir(parents=True, exist_ok=True)
    preparation_dir = output_dir / "score-preparation"
    try:
        subprocess.run([str(rust_binary), "prepare-score", str(session_path), str(score_path),
                        str(score_candidate_path), str(cache_root), str(preparation_dir)],
                       check=True, capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as exc:
        detail = exc.stderr.strip() if isinstance(exc, subprocess.CalledProcessError) else str(exc)
        raise SessionError(f"Rust score preparation failed: {detail}") from exc
    preparation_path = preparation_dir / "receipt.json"
    preparation = read_json(preparation_path)
    if (preparation.get("schema") != "perform.score-preparation-receipt.v1"
            or preparation.get("session", {}).get("sha256") != inputs["session"]
            or preparation.get("imported_score", {}).get("sha256") != inputs["score"]
            or preparation.get("score_candidate", {}).get("sha256") != inputs["score_candidate"]):
        raise SessionError("Rust score preparation receipt differs from preview inputs")
    effective_asset = _asset(cache_root, preparation_dir / "effective-score.json", f"preview-{identity}-score")
    free_asset = _asset(cache_root, preparation_dir / "singer-free.ustx", f"preview-{identity}-singer-free-ustx")
    if (preparation["effective_score"]["sha256"] != effective_asset["sha256"]
            or preparation["singer_free_ustx"]["sha256"] != free_asset["sha256"]):
        raise SessionError("Rust score preparation output differs from receipt")
    preparation_asset = _asset(cache_root, preparation_path, f"preview-{identity}-score-preparation-receipt")
    _asset(cache_root, profile_path, f"preview-{identity}-profile")
    binding_dir = output_dir / "singer-binding"
    try:
        subprocess.run([str(rust_binary), "bind-singer", str(preparation_path), str(profile_path),
                        str(cache_root), str(binding_dir)], check=True, capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as exc:
        detail = exc.stderr.strip() if isinstance(exc, subprocess.CalledProcessError) else str(exc)
        raise SessionError(f"Rust singer binding failed: {detail}") from exc
    binding_path = binding_dir / "receipt.json"
    binding = read_json(binding_path)
    if binding.get("schema") != "perform.singer-binding-receipt.v1":
        raise SessionError("invalid Rust singer binding receipt")
    if (binding["score_preparation"]["sha256"] != sha256(preparation_path)
            or binding["profile"]["sha256"] != inputs["profile"]):
        raise SessionError("Rust singer binding differs from preview inputs")
    singer_asset = _asset(cache_root, binding_dir / "singer.ustx", f"preview-{identity}-singer-ustx")
    engine_job = read_json(binding_dir / "engine-job.json")
    validate_job(engine_job)
    engine_asset = _asset(cache_root, binding_dir / "engine-job.json", f"preview-{identity}-engine-job")
    if singer_asset["sha256"] != binding["singer_ustx"]["sha256"] or engine_asset["sha256"] != binding["engine_job"]["sha256"]:
        raise SessionError("Rust singer binding outputs differ from receipt")
    binding_asset = _asset(cache_root, binding_path, f"preview-{identity}-singer-binding-receipt")
    plan = {"schema": PLAN_SCHEMA, "preview_id": identity,
            "selection_state": "unselected-audition", "input_hashes": inputs,
            "session": _asset(cache_root, session_path, f"preview-{identity}-session"),
            "candidate": _asset(cache_root, candidate_path, f"preview-{identity}-candidate"),
            "source_score": _asset(cache_root, score_path, f"preview-{identity}-source-score"),
            "score_candidate": _asset(cache_root, score_candidate_path, f"preview-{identity}-score-candidate"),
            "profile": _asset(cache_root, profile_path, f"preview-{identity}-profile"),
            "effective_score": effective_asset, "singer_free_ustx": free_asset,
            "score_preparation_receipt": preparation_asset, "singer_binding_receipt": binding_asset,
            "singer_ustx": singer_asset, "engine_job": engine_asset,
            "claim_boundary": "Private synthetic singer audition plan; no score, lyric, singer or release approval."}
    _write_new(plan_path, plan)
    _asset(cache_root, plan_path, f"preview-{identity}-plan")
    return plan, output_dir


def render_openutau_preview(session_path: Path, candidate_path: Path, score_path: Path,
                             score_candidate_path: Path, profile_path: Path, cache_root: Path,
                             output_root: Path, runtime_root: Path, singer_root: Path,
                             vocoder_root: Path) -> dict[str, Any]:
    plan, output_dir = prepare_openutau_preview(
        session_path, candidate_path, score_path, score_candidate_path,
        profile_path, cache_root, output_root)
    receipt_path = output_dir / "receipt.json"
    if receipt_path.exists():
        raise SessionError("preview already rendered; use its retained receipt or change the candidate")
    profile = read_json(profile_path)
    installed_singer = runtime_root.resolve(strict=True) / "Singers" / profile["singer_id"]
    if singer_root.resolve(strict=True) != installed_singer.resolve(strict=True):
        raise SessionError("verified singer root differs from OpenUtau singer ID")
    if vocoder_root.resolve(strict=True) != (installed_singer / "dsvocoder").resolve(strict=True):
        raise SessionError("verified vocoder root differs from OpenUtau singer")
    rust_binary = _rust_binary()
    engine_job = read_json(output_dir / "singer-binding" / "engine-job.json")
    host = Path(__file__).resolve().parent.parent / "engines" / "openutau-host.ps1"
    try:
        subprocess.run([str(rust_binary), "render-openutau", str(output_dir / "singer-binding" / "engine-job.json"),
                        str(profile_path), str(cache_root), str(runtime_root), str(host), str(output_dir / "render")],
                       check=True, capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as exc:
        detail = exc.stderr.strip() if isinstance(exc, subprocess.CalledProcessError) else str(exc)
        raise SessionError(f"Rust OpenUtau render failed: {detail}") from exc
    render_receipt_path = output_dir / "render" / f"{engine_job['job_id']}-receipt.json"
    engine_receipt = read_json(render_receipt_path)
    if (engine_receipt.get("schema") != "perform.openutau-receipt.v1"
            or engine_receipt.get("job_sha256") != plan["engine_job"]["sha256"]):
        raise SessionError("Rust render differs from preview plan")
    verify_asset(cache_root, engine_receipt["dry_vocal"])
    session = read_json(session_path)
    mix_job = {"schema": "perform.mix-job.v1", "job_id": f"preview-{plan['preview_id']}-mix",
               "session_id": session["session_id"], "candidate_sha256": plan["candidate"]["sha256"],
               "backing_sha256": session["sources"]["backing"]["sha256"],
               "language": profile["language"], "selection_state": "unselected-audition",
               "vocal_gain": profile["vocal_gain"],
               "dry_vocal": {"logical_id": f"preview-{plan['preview_id']}-dry", **engine_receipt["dry_vocal"]},
               "performance_score": plan["effective_score"],
               "engine": {"engine_id": "openutau-diffsinger", "voice_kind": "synthetic",
                          "model": profile["singer_bundle"], "singer_id": profile["singer_id"],
                          "voice_color": profile["voice_color"], "render_job": plan["engine_job"],
                          "render_receipt": _asset(cache_root, render_receipt_path,
                                                   f"preview-{plan['preview_id']}-engine-receipt")}}
    validate_mix_job(session, candidate_path.read_bytes(), mix_job)
    mix_job_path = output_dir / "mix-job.json"
    _write_new(mix_job_path, mix_job)
    mix_job_asset = _asset(cache_root, mix_job_path, f"preview-{plan['preview_id']}-mix-job")
    try:
        subprocess.run([str(rust_binary), "mix-passage", str(session_path), str(candidate_path),
                        str(mix_job_path), str(cache_root), str(output_dir / "mix")],
                       check=True, capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as exc:
        detail = exc.stderr.strip() if isinstance(exc, subprocess.CalledProcessError) else str(exc)
        raise SessionError(f"Rust passage mix failed: {detail}") from exc
    mix_receipt_path = output_dir / "mix" / f"{mix_job['job_id']}-receipt.json"
    mix_receipt = read_json(mix_receipt_path)
    if (mix_receipt.get("schema") != "perform.mix-receipt.v1"
            or mix_receipt.get("candidate_sha256") != plan["candidate"]["sha256"]):
        raise SessionError("Rust mix differs from preview candidate")
    verify_asset(cache_root, mix_receipt["output"])
    result = {"schema": RECEIPT_SCHEMA, "preview_id": plan["preview_id"],
              "selection_state": "unselected-audition", "plan_sha256": sha256(output_dir / "plan.json"),
              "score_candidate": plan["score_candidate"], "effective_score": plan["effective_score"],
              "profile": plan["profile"], "engine_job": plan["engine_job"],
              "engine_receipt": _asset(cache_root, render_receipt_path,
                                       f"preview-{plan['preview_id']}-engine-receipt"),
              "mix_job": mix_job_asset,
              "mix_receipt": _asset(cache_root, mix_receipt_path,
                                    f"preview-{plan['preview_id']}-mix-receipt"),
              "dry_vocal": mix_job["dry_vocal"],
              "mix_output": {"logical_id": f"preview-{plan['preview_id']}-mix", **mix_receipt["output"]},
              "claim_boundary": "Private audition from candidate score; no creative selection or release."}
    _write_new(receipt_path, result)
    _asset(cache_root, receipt_path, f"preview-{plan['preview_id']}-receipt")
    return result
