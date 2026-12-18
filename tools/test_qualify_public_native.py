import io
import os
import tempfile
from pathlib import Path
import unittest
from unittest.mock import MagicMock, patch
import zipfile

import qualify_public_native as native


NAMES = [
    "ordinary_native_input_guards_become_original_durable_claims",
    "bare_native_input_guards_become_original_durable_claims",
    "lifecycle::ordinary_handoff_retained_completion_survives_input_settlement",
    "lifecycle::bare_handoff_retained_completion_survives_input_settlement",
    "lifecycle::uncertain_native_effect_never_completes_workflow_or_replays_publication",
    "streamed_native_input_exceeds_small_vector_read_limit",
]


class QualificationTests(unittest.TestCase):
    def nsis_listing(self, entries):
        return "Type = Nsis\n\n----------\n" + "\n\n".join(
            f"Path = {entry}\nSize = \nPacked Size = 20\nMethod = Deflate"
            for entry in entries
        ) + "\n"

    def archive(self, entries):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        archive = root / "runtime.zip"
        with zipfile.ZipFile(archive, "w") as output:
            for name, content in entries:
                output.writestr(name, content)
        return archive, root / "runtime"

    def test_extracts_exact_admitted_runtime_bytes(self):
        archive, root = self.archive([("bin/git-annex.exe", b"owned synthetic runtime")])
        native.extract(archive, root)
        self.assertEqual((root / "bin/git-annex.exe").read_bytes(), b"owned synthetic runtime")

    def test_preflights_traversal_before_any_writes(self):
        for name in ["../escape.exe", "bin/../../escape.exe", r"..\escape.exe", r"C:\escape.exe", "/escape.exe", "file:stream", "NUL.exe", "bin./tool.exe", "tool?.exe", "tool .exe "]:
            with self.subTest(name=name):
                archive, root = self.archive([("valid.exe", b"valid"), (name, b"bad")])
                with self.assertRaises(ValueError):
                    native.extract(archive, root)
                self.assertFalse(root.exists())

    def test_rejects_case_collisions(self):
        archive, root = self.archive([("bin/Tool.exe", b"a"), ("BIN/tool.exe", b"b")])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            native.extract(archive, root)
        self.assertFalse(root.exists())

    def test_rejects_symlinks(self):
        link = zipfile.ZipInfo("link")
        link.create_system = 3
        link.external_attr = 0o120777 << 16
        archive, root = self.archive([(link, b"../escape")])
        with self.assertRaisesRegex(ValueError, "symbolic link"):
            native.extract(archive, root)
        self.assertFalse(root.exists())

    def test_rejects_expanded_archive_budget(self):
        archive, root = self.archive([("tool.exe", b"12345")])
        with patch.object(native, "LIMIT", 4), self.assertRaisesRegex(ValueError, "bounds"):
            native.extract(archive, root)
        self.assertFalse(root.exists())

    def test_discovers_parents_excludes_noop_worker(self):
        listing = "\n".join(f"{name}: test" for name in NAMES + [native.WORKER])
        self.assertEqual(native.test_names(listing), NAMES)

    def test_empty_or_incomplete_discovery_cannot_qualify(self):
        for listing in ["0 tests, 0 benchmarks", f"{native.WORKER}: test", f"{NAMES[0]}: test"]:
            with self.assertRaises(ValueError):
                native.test_names(listing)

    def test_media_qualification_requires_both_retained_media_cases(self):
        listing = "\n".join(f"{name}: test" for name in NAMES + [native.WORKER])
        with self.assertRaises(ValueError):
            native.test_names(listing, media=True)
        cases = ["lifecycle::ordinary_rendered_media_replays_from_original_retained_result_offline",
                 "lifecycle::bare_rendered_media_replays_from_original_retained_result_offline"]
        self.assertEqual(native.test_names(listing + "\n" + "\n".join(f"{name}: test" for name in cases), media=True), NAMES + cases)

    def test_revision_qualification_requires_media_and_both_recovery_cases(self):
        with self.assertRaises(ValueError):
            native.test_names("", media=False, revision=True)
        cases = ["lifecycle::ordinary_rendered_media_replays_from_original_retained_result_offline",
                 "lifecycle::bare_rendered_media_replays_from_original_retained_result_offline"]
        listing = "\n".join(f"{name}: test" for name in NAMES + cases + [native.WORKER])
        with self.assertRaises(ValueError):
            native.test_names(listing, media=True, revision=True)
        revision_cases = ["lifecycle::ordinary_selective_revision_recovers_running_renderer_without_replacing_operations",
                          "lifecycle::bare_selective_revision_recovers_running_renderer_without_replacing_operations"]
        self.assertEqual(native.test_names(listing + "\n" + "\n".join(f"{name}: test" for name in revision_cases), media=True, revision=True),
                         NAMES + cases + revision_cases)

    def test_revision_summary_requires_real_progress_reuse_and_original_action(self):
        valid = {"changed_inputs": ["shared:red"], "original_action_key": "original",
                 "recovered_action_key": "original", "decoded_frames": 144,
                 "renderer_frame": 1, "control_render_count": 1,
                 "completed_receipts_preserved": True, "exact_pcm": True,
                 "native_input_fence_busy_during_render": True, "namespace_capacity_unchanged": True}
        native.validate_revision_summary(valid)
        for key, value in [("renderer_frame", 0), ("control_render_count", 2),
                           ("recovered_action_key", "replacement"), ("decoded_frames", 84),
                           ("completed_receipts_preserved", False), ("exact_pcm", False),
                           ("native_input_fence_busy_during_render", False),
                           ("namespace_capacity_unchanged", False)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                native.validate_revision_summary({**valid, key: value})

    def test_complete_execution_qualifies(self):
        native.verify_results(self.output(NAMES), NAMES)

    def output(self, names):
        return "\n".join(f"test {name} ... ok" for name in names) + f"\ntest result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 1s\n"

    def test_missing_duplicate_or_noop_execution_cannot_qualify(self):
        for names in [[], NAMES[:-1], NAMES + [NAMES[0]], NAMES + [native.WORKER]]:
            with self.assertRaises(ValueError):
                native.verify_results(self.output(names), NAMES)

    def test_skipped_summary_cannot_qualify(self):
        with self.assertRaises(ValueError):
            native.verify_results(self.output(NAMES).replace("0 ignored", "1 ignored"), NAMES)

    def test_non_windows_cannot_claim_native_qualification(self):
        with patch.object(native.sys, "platform", "darwin"), self.assertRaisesRegex(ValueError, "Windows"):
            native.main()

    def test_transient_download_reset_restarts_with_clean_archive(self):
        with tempfile.TemporaryDirectory() as temp:
            archive = Path(temp) / "runtime.archive"
            interrupted = MagicMock()
            interrupted.__enter__.return_value = interrupted
            interrupted.geturl.return_value = "https://example.invalid/runtime.zip"
            interrupted.read.side_effect = [b"partial", ConnectionResetError()]
            complete = MagicMock()
            complete.__enter__.return_value = complete
            complete.geturl.return_value = interrupted.geturl.return_value
            complete.read.side_effect = [b"admitted bytes", b""]
            with patch.object(native.urllib.request, "urlopen", side_effect=[
                native.urllib.error.URLError(ConnectionResetError()), interrupted, complete
            ]) as request, patch.object(native.time, "sleep") as delay:
                native.download_runtime("https://example.invalid/runtime.zip", archive)
            self.assertEqual(request.call_count, 3)
            self.assertEqual(delay.call_count, 2)
            self.assertEqual(archive.read_bytes(), b"admitted bytes")

    def test_wrong_archive_hash_never_extracts_or_executes_tools(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        git = root / "git.exe"
        git.write_bytes(b"synthetic executable must not run")
        response = MagicMock()
        response.__enter__.return_value = response
        response.geturl.return_value = "https://example.invalid/runtime.zip"
        response.read.side_effect = io.BytesIO(b"unadmitted bytes").read
        env = {
            "REEL_NATIVE_RUNTIME_URL": "https://example.invalid/runtime.zip",
            "REEL_NATIVE_RUNTIME_SHA256": "0" * 64,
            "REEL_NATIVE_EVIDENCE": str(root / "evidence"),
            "GIT_ASSET_TEST_GIT_EXE": str(git),
            "CARGO_TARGET_DIR": str(root / "build"),
        }
        with patch.object(native.sys, "platform", "win32"), patch.dict(os.environ, env), \
                patch.object(native.urllib.request, "urlopen", return_value=response), \
                patch.object(native, "extract") as extract, \
                patch.object(native, "checked_run") as execute:
            with self.assertRaisesRegex(ValueError, "SHA-256 differs"):
                native.main()
            extract.assert_not_called()
            execute.assert_not_called()
        self.assertFalse((root / "evidence/qualification.json").exists())

    def test_nsis_unknown_sizes_are_admitted_for_streaming(self):
        entries = ["usr/bin/git-annex.exe", "usr/bin/libbotan-3.dll"]
        self.assertEqual(native.nsis_entries(self.nsis_listing(entries)), entries)

    def test_nsis_listing_rejects_traversal_links_and_collisions(self):
        for listing in [self.nsis_listing(["../escape"]),
                        self.nsis_listing(["Tool.exe", "tool.exe"]),
                        self.nsis_listing(["file"]) + "Symbolic Link = outside\n",
                        self.nsis_listing(["file"]).replace("Type = Nsis", "Type = 7z"),
                        self.nsis_listing(["file"]) + "Path = another\n"]:
            with self.subTest(listing=listing), self.assertRaises(ValueError):
                native.nsis_entries(listing)

    def test_nsis_extraction_streams_members_without_executing_installer(self):
        self.nsis_extract(b"synthetic member", budget=1024)

    def test_nsis_expansion_budget_kills_extractor(self):
        self.nsis_extract(b"too large", budget=4, exceeds=True)

    def nsis_extract(self, content, budget, exceeds=False):
        archive, root = self.archive([("unused", b"unused")])
        seven_zip = archive.parent / "7z.exe"
        seven_zip.write_bytes(b"synthetic extractor")
        evidence = archive.parent / "evidence"
        evidence.mkdir()
        child = MagicMock()
        child.stdout = io.BytesIO(content)
        child.wait.return_value = 0
        child.poll.return_value = None if exceeds else 0
        with patch.object(native, "checked_run", return_value=self.nsis_listing(["usr/bin/git-annex.exe"])), \
                patch.object(native.subprocess, "Popen", return_value=child) as spawn, \
                patch.object(native, "LIMIT", budget):
            if exceeds:
                with self.assertRaisesRegex(ValueError, "expanded NSIS"):
                    native.extract_nsis(archive, root, seven_zip, evidence, os.environ.copy())
                child.kill.assert_called_once()
                self.assertEqual((root / "usr/bin/git-annex.exe").stat().st_size, 0)
            else:
                result = native.extract_nsis(archive, root, seven_zip, evidence, os.environ.copy())
                self.assertEqual(result["expanded_bytes"], len(content))
                self.assertEqual((root / "usr/bin/git-annex.exe").read_bytes(), content)
            self.assertEqual(spawn.call_args.args[0][0], str(seven_zip))
            self.assertIn("-so", spawn.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
