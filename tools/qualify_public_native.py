"""Explicit Windows SDK fixture qualification; no production assets or enrollment."""

import hashlib
import http.client
import json
import os
from pathlib import Path, PureWindowsPath
import re
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
import zipfile


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = "crates/reel-workflow-git-asset/Cargo.toml"
SDK = "0ccb137cf5a78416e780f8a3372017f642a5cb71"
WORKER = "lifecycle::crash::retained_exit_worker"
LIMIT = 512 * 1024 * 1024


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        while chunk := source.read(65536):
            digest.update(chunk)
    return digest.hexdigest()


def relative_path(value):
    path = PureWindowsPath(value)
    if not value or path.drive or path.root or ".." in path.parts:
        raise ValueError("runtime paths must remain relative to the admitted archive")
    if any(re.search(r'[<>:"|?*\x00-\x1f]', part) for part in path.parts):
        raise ValueError("invalid Windows paths and alternate data streams are forbidden")
    for part in path.parts:
        if part.endswith((".", " ")) or re.fullmatch(
            r"(?i)(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?", part
        ):
            raise ValueError("ambiguous or reserved Windows runtime path")
    return Path(*path.parts)


def extract(archive, destination):
    # Preflight every entry before writing; reject links, traversal and ZIP bombs.
    with zipfile.ZipFile(archive) as source:
        entries = source.infolist()
        if len(entries) > 20000 or sum(item.file_size for item in entries) > LIMIT:
            raise ValueError("runtime archive exceeds qualification bounds")
        paths = [relative_path(item.filename) for item in entries]
        if len({str(path).casefold() for path in paths}) != len(paths):
            raise ValueError("duplicate Windows archive paths")
        for item in entries:
            if (item.external_attr >> 16) & 0o170000 == 0o120000:
                raise ValueError("runtime archive contains a symbolic link")
        for item, path in zip(entries, paths):
            target = destination / path
            if item.is_dir():
                target.mkdir(parents=True, exist_ok=True)
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                with source.open(item) as incoming, target.open("xb") as outgoing:
                    while chunk := incoming.read(65536):
                        outgoing.write(chunk)


def nsis_entries(listing):
    header, separator, body = listing.partition("\n----------\n")
    if not separator or not re.search(r"^Type = Nsis$", header, re.MULTILINE):
        raise ValueError("runtime must be a ZIP or NSIS archive")
    entries = []
    for block in body.strip().split("\n\n"):
        fields = {}
        for line in block.splitlines():
            key, separator, value = line.partition(" = ")
            if not separator or key in fields:
                raise ValueError("ambiguous NSIS archive listing")
            fields[key] = value
        if "Path" not in fields or fields.get("Folder", "-") != "-":
            raise ValueError("NSIS archive must contain ordinary files")
        if "Symbolic Link" in fields or "Hard Link" in fields:
            raise ValueError("NSIS archive contains a link")
        relative_path(fields["Path"])
        entries.append(fields["Path"])
    if not entries or len(entries) > 20000:
        raise ValueError("NSIS archive file count exceeds qualification bounds")
    if len({str(relative_path(path)).casefold() for path in entries}) != len(entries):
        raise ValueError("duplicate Windows archive paths")
    return entries


def extract_nsis(archive, destination, seven_zip, evidence, env):
    # NSIS does not report expanded sizes. Extract each validated member to stdout,
    # enforcing the aggregate byte limit before writing. Never run the installer.
    if not seven_zip.is_absolute() or not seven_zip.is_file():
        raise ValueError("explicit absolute 7-Zip executable required for NSIS")
    listing = checked_run(
        [str(seven_zip), "l", "-slt", "-sccUTF-8", "--", str(archive)],
        evidence / "runtime-list.log", env, 60,
    )
    entries = nsis_entries(listing)
    total = 0
    deadline = time.monotonic() + 300
    for index, entry in enumerate(entries):
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise ValueError("NSIS extraction exceeds qualification time budget")
        target = destination / relative_path(entry)
        target.parent.mkdir(parents=True, exist_ok=True)
        with (evidence / "runtime-extract.log").open("ab") as errors:
            child = subprocess.Popen(
                [str(seven_zip), "x", "-so", "-y", "-spd", "--", str(archive), entry],
                env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=errors,
            )
            timer = threading.Timer(min(60, remaining), child.kill)
            timer.start()
            try:
                with target.open("xb") as output:
                    while chunk := child.stdout.read(65536):
                        total += len(chunk)
                        if total > LIMIT:
                            raise ValueError("expanded NSIS runtime exceeds qualification bounds")
                        output.write(chunk)
                if child.wait() != 0:
                    raise RuntimeError(f"NSIS member {index} extraction failed or timed out")
            finally:
                timer.cancel()
                if child.poll() is None:
                    child.kill()
                child.wait()
                child.stdout.close()
    return {"format": "nsis", "files": len(entries), "expanded_bytes": total,
            "seven_zip_sha256": sha256(seven_zip)}


def checked_run(args, log, env, timeout=1800):
    with log.open("w", encoding="utf-8") as output:
        result = subprocess.run(
            args, cwd=ROOT, env=env, stdin=subprocess.DEVNULL,
            stdout=output, stderr=subprocess.STDOUT, timeout=timeout, check=False,
        )
    if result.returncode:
        raise RuntimeError(f"command failed ({result.returncode}); see {log.name}")
    return log.read_text(encoding="utf-8")


def test_names(listing, media=False, revision=False):
    names = re.findall(r"^(.+): test$", listing, re.MULTILINE)
    names = [name for name in names if name != WORKER]
    # The worker returns success without a recipe. It is exercised by the parents.
    required = {
        "ordinary_native_input_guards_become_original_durable_claims",
        "bare_native_input_guards_become_original_durable_claims",
        "lifecycle::ordinary_handoff_retained_completion_survives_input_settlement",
        "lifecycle::bare_handoff_retained_completion_survives_input_settlement",
        "lifecycle::uncertain_native_effect_never_completes_workflow_or_replays_publication",
        "streamed_native_input_exceeds_small_vector_read_limit",
    }
    if media:
        required.update({
            "lifecycle::ordinary_rendered_media_replays_from_original_retained_result_offline",
            "lifecycle::bare_rendered_media_replays_from_original_retained_result_offline",
        })
    if revision:
        if not media:
            raise ValueError("revision qualification requires native media fixtures")
        required.update({
            "lifecycle::ordinary_selective_revision_recovers_running_renderer_without_replacing_operations",
            "lifecycle::bare_selective_revision_recovers_running_renderer_without_replacing_operations",
        })
    if len(names) != len(set(names)) or not required.issubset(names):
        raise ValueError("native test discovery is empty or missing required coverage")
    return names


def verify_results(output, names):
    completed = re.findall(r"^test (.+) \.\.\. ok$", output, re.MULTILINE)
    if sorted(completed) != sorted(names):
        raise ValueError("native tests did not execute the complete discovered roster")
    summary = re.findall(
        r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; (\d+) filtered out;",
        output,
    )
    if summary != [(str(len(names)), "1")]:
        raise ValueError("native test summary has skipped, failed or unexpected cases")


def validate_revision_summary(summary):
    required = ["completed_receipts_preserved", "exact_pcm",
                "native_input_fence_busy_during_render", "namespace_capacity_unchanged"]
    if (summary["changed_inputs"] != ["shared:red"] or
        summary["recovered_action_key"] != summary["original_action_key"] or
        any(summary[key] is not True for key in required) or
        summary["decoded_frames"] != 144 or summary["renderer_frame"] < 1 or
        summary["control_render_count"] != 1):
        raise ValueError("native revision evidence is incomplete")


def download_runtime(url, archive):
    for attempt in range(3):
        created = False
        try:
            with urllib.request.urlopen(url, timeout=60) as incoming:
                if not incoming.geturl().startswith("https://"):
                    raise ValueError("runtime download redirected away from HTTPS")
                with archive.open("xb") as target:
                    created = True
                    size = 0
                    while chunk := incoming.read(65536):
                        size += len(chunk)
                        if size > LIMIT:
                            raise ValueError("runtime download exceeds qualification bounds")
                        target.write(chunk)
            return
        except (urllib.error.URLError, ConnectionError, TimeoutError, http.client.IncompleteRead) as error:
            reason = error.reason if isinstance(error, urllib.error.URLError) else error
            if not isinstance(reason, (ConnectionError, TimeoutError, http.client.IncompleteRead)):
                raise
            if created:
                archive.unlink()
            if attempt == 2:
                raise
            time.sleep(attempt + 1)


def main():
    if sys.platform != "win32":
        raise ValueError("native custody qualification requires Windows")
    url = os.environ["REEL_NATIVE_RUNTIME_URL"]
    expected = os.environ["REEL_NATIVE_RUNTIME_SHA256"].lower()
    if not url.startswith("https://") or not re.fullmatch(r"[0-9a-f]{64}", expected):
        raise ValueError("provide an HTTPS runtime ZIP and independently admitted SHA-256")
    evidence = Path(os.environ["REEL_NATIVE_EVIDENCE"]).resolve()
    if evidence == ROOT or ROOT in evidence.parents:
        raise ValueError("qualification artifacts must remain outside the source worktree")
    target = Path(os.environ["CARGO_TARGET_DIR"])
    if not target.is_absolute() or target.resolve() == ROOT or ROOT in target.resolve().parents:
        raise ValueError("explicit build target must remain outside the source worktree")
    evidence.mkdir(parents=True, exist_ok=False)
    env = os.environ.copy()
    # Prevent inherited private child recipes from making the worker run standalone.
    env.pop("REEL_PUBLIC_RETAINED_EXIT", None)
    git = Path(env["GIT_ASSET_TEST_GIT_EXE"])
    if not git.is_absolute() or not git.is_file():
        raise ValueError("explicit absolute Git executable required")
    with tempfile.TemporaryDirectory(prefix="reel-public-native-runtime-") as scratch:
        scratch = Path(scratch)
        archive = scratch / "runtime.archive"
        download_runtime(url, archive)
        if sha256(archive) != expected:
            raise ValueError("runtime archive SHA-256 differs from explicit admission")
        if checked_run(
            [str(git), "status", "--porcelain", "--untracked-files=normal"],
            evidence / "source-status.log", env, 60,
        ).strip():
            raise ValueError("qualification requires a clean committed source worktree")
        runtime = scratch / "runtime"
        archive_info = {"format": "zip"}
        if zipfile.is_zipfile(archive):
            extract(archive, runtime)
        else:
            archive_info = extract_nsis(
                archive, runtime, Path(env["REEL_NATIVE_7Z_EXE"]), evidence, env,
            )
        annex = runtime / relative_path(env["REEL_NATIVE_ANNEX_RELATIVE_PATH"])
        tools = [git.parent] + [runtime / relative_path(part) for part in env["REEL_NATIVE_TOOL_DIRS"].split(";")]
        if not annex.is_file() or not all(path.is_dir() for path in tools):
            raise ValueError("admitted annex executable or runtime directories are missing")
        env["GIT_ASSET_TEST_ANNEX_EXE"] = str(annex)
        env["GIT_ASSET_TEST_ANNEX_PATH"] = os.pathsep.join(map(str, tools))
        runtime_env = env.copy()
        runtime_env["PATH"] = env["GIT_ASSET_TEST_ANNEX_PATH"]
        runtime_env["GIT_CONFIG_NOSYSTEM"] = "1"
        empty_config = scratch / "empty-config"
        empty_config.write_bytes(b"")
        runtime_env["GIT_CONFIG_GLOBAL"] = str(empty_config)
        versions = {}
        for name, executable, argument in [("git", git, "--version"), ("annex", annex, "version")]:
            versions[name] = checked_run(
                [str(executable), argument], evidence / f"{name}-version.log", runtime_env, 60
            ).strip()
        admission = {
            "schema": 1, "source_commit": checked_run(
                [str(git), "rev-parse", "HEAD"], evidence / "source.log", env, 60
            ).strip(), "public_sdk_pin": SDK, "platform": sys.platform,
            "manifest_sha256": sha256(ROOT / MANIFEST),
            "lock_sha256": sha256(ROOT / "crates/reel-workflow-git-asset/Cargo.lock"),
            "runtime_url": url, "runtime_archive_sha256": expected,
            "archive": archive_info,
            "git_sha256": sha256(git), "annex_sha256": sha256(annex),
            "annex_relative_path": env["REEL_NATIVE_ANNEX_RELATIVE_PATH"],
            "tool_directories": env["REEL_NATIVE_TOOL_DIRS"], "versions": versions,
            "joined_media_acceptance": False, "production_adoption": False,
        }
        (evidence / "admission.json").write_text(json.dumps(admission, indent=2), encoding="utf-8")
        media = env.get("REEL_NATIVE_MEDIA_FIXTURES") == "1"
        revision = env.get("REEL_NATIVE_REVISION_FIXTURES") == "1"
        command = ["cargo", "test", "--manifest-path", MANIFEST, "--test", "native", "--locked"]
        if media:
            command += ["--features", "media-fixtures"]
        command += ["--"]
        names = test_names(checked_run(command + ["--ignored", "--list"], evidence / "test-list.log", env), media, revision)
        output = checked_run(
            command + ["--ignored", "--test-threads=1", "--color=never", "--skip", WORKER],
            evidence / "native-tests.log", env,
        )
        verify_results(output, names)
        summaries = {}
        if revision:
            for kind in ["ordinary", "bare"]:
                summary = json.loads((evidence / f"revision-{kind}.json").read_text(encoding="utf-8"))
                validate_revision_summary(summary)
                summaries[kind] = summary
        admission.update(native_fixture_qualification=True, retained_media_fixture_qualification=media,
                         native_revision_recovery_fixture_qualification=revision,
                         revision_cases=summaries, executed_tests=names)
        (evidence / "qualification.json").write_text(json.dumps(admission, indent=2), encoding="utf-8")
        print(f"Qualified {len(names)} native parent fixtures; evidence: {evidence}")


if __name__ == "__main__":
    main()
