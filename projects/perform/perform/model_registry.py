"""Hash-bound local model bundle inventory for replaceable singer engines."""

from __future__ import annotations

import hashlib
import json
import shutil
from pathlib import Path
from typing import Any

from .session import ID, SHA, SessionError, verify_asset

SCHEMA = "perform.model-bundle.v1"


def _digest(path: Path) -> str:
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def _store(cache_root: Path, path: Path, logical_id: str) -> dict[str, Any]:
    digest = _digest(path)
    target = cache_root / "objects" / "sha256" / digest[:2] / digest
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists():
        temporary = target.with_name(target.name + ".ingesting")
        shutil.copyfile(path, temporary)
        if temporary.stat().st_size != path.stat().st_size or _digest(temporary) != digest:
            temporary.unlink(missing_ok=True)
            raise SessionError(f"failed to ingest model file: {logical_id}")
        temporary.replace(target)
    if target.stat().st_size != path.stat().st_size or _digest(target) != digest:
        raise SessionError(f"cache mismatch for model file: {logical_id}")
    return {"logical_id": logical_id, "cache_uri": f"cache://sha256/{digest}",
            "sha256": digest, "bytes": path.stat().st_size}


def register_model(model_root: Path, cache_root: Path, *, model_id: str,
                   voice_kind: str, source_archive: dict[str, Any], component_kind: str = "singer",
                   license_ref: str, output: Path) -> dict[str, Any]:
    if (not ID.fullmatch(model_id) or component_kind not in ("singer", "vocoder")
            or (component_kind == "singer" and voice_kind not in ("synthetic", "human"))
            or (component_kind == "vocoder" and voice_kind != "none")):
        raise SessionError("invalid model ID, component kind, or voice kind")
    if not license_ref.strip():
        raise SessionError("model license/terms reference required")
    verify_asset(cache_root, source_archive)
    root = model_root.resolve(strict=True)
    if not root.is_dir() or output.exists():
        raise SessionError("model directory missing or output already exists")
    files = []
    for path in sorted(root.rglob("*"), key=lambda item: item.as_posix().lower()):
        if not path.is_file():
            continue
        resolved = path.resolve(strict=True)
        if path.is_symlink() or not resolved.is_relative_to(root):
            raise SessionError("model bundle contains a link outside its root")
        relative = path.relative_to(root).as_posix()
        if relative.startswith(".") or ".." in Path(relative).parts:
            raise SessionError("invalid model relative path")
        files.append({"path": relative, **_store(cache_root, path, f"{model_id}/{relative}")})
    if not files:
        raise SessionError("model directory has no files")
    bundle = {"schema": SCHEMA, "model_id": model_id, "component_kind": component_kind,
              "voice_kind": voice_kind,
              "selection_state": "technical-audition-only", "source_archive": source_archive,
              "license_ref": license_ref, "files": files,
              "total_bytes": sum(item["bytes"] for item in files)}
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(bundle, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    _store(cache_root, output, f"{model_id}/bundle-manifest")
    return bundle


def verify_model(bundle: dict[str, Any], model_root: Path, cache_root: Path) -> None:
    if (bundle.get("schema") != SCHEMA or bundle.get("selection_state") != "technical-audition-only"
            or bundle.get("component_kind", "singer") not in ("singer", "vocoder")
            or (bundle.get("component_kind", "singer") == "singer" and bundle.get("voice_kind") not in ("synthetic", "human"))
            or (bundle.get("component_kind", "singer") == "vocoder" and bundle.get("voice_kind") != "none")
            or not isinstance(bundle.get("model_id"), str) or not ID.fullmatch(bundle["model_id"])):
        raise SessionError("invalid model bundle identity")
    verify_asset(cache_root, bundle["source_archive"])
    root = model_root.resolve(strict=True)
    files = bundle.get("files")
    if not isinstance(files, list) or not files:
        raise SessionError("model bundle has no files")
    seen = set()
    total = 0
    for asset in files:
        relative = asset.get("path")
        if (not isinstance(relative, str) or not relative or relative in seen
                or Path(relative).is_absolute() or ".." in Path(relative).parts):
            raise SessionError("invalid or duplicate model path")
        seen.add(relative)
        path = root / relative
        if path.is_symlink() or not path.resolve(strict=True).is_relative_to(root):
            raise SessionError("model file escapes its registered root")
        if not path.is_file() or path.stat().st_size != asset["bytes"] or _digest(path) != asset["sha256"]:
            raise SessionError(f"installed model differs from bundle: {relative}")
        verify_asset(cache_root, asset)
        total += asset["bytes"]
    actual_files = {path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file()}
    if actual_files != seen or bundle.get("total_bytes") != total:
        raise SessionError("installed model file set differs from bundle")
