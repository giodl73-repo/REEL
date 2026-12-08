"""Synthetic model bundle registration and drift checks."""

import hashlib
import tempfile
import unittest
from pathlib import Path

from perform.model_registry import register_model, verify_model
from perform.session import SessionError


class ModelRegistryTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.cache = self.root / "cache"
        self.model = self.root / "model"
        (self.model / "onnx").mkdir(parents=True)
        (self.model / "onnx" / "voice.onnx").write_bytes(b"synthetic weights")
        (self.model / "dictionary.yaml").write_text("phonemes: [a, b]\n", encoding="utf-8")
        archive = b"synthetic archive"
        digest = hashlib.sha256(archive).hexdigest()
        target = self.cache / "objects" / "sha256" / digest[:2] / digest
        target.parent.mkdir(parents=True)
        target.write_bytes(archive)
        self.archive = {"logical_id": "fixture-archive", "sha256": digest,
                        "cache_uri": f"cache://sha256/{digest}", "bytes": len(archive)}

    def tearDown(self):
        self.temp.cleanup()

    def test_bundle_caches_every_file_and_detects_model_drift(self):
        bundle = register_model(self.model, self.cache, model_id="fixture-singer",
                                voice_kind="synthetic", source_archive=self.archive,
                                license_ref="fixture/private-audition", output=self.root / "bundle.json")
        self.assertEqual(len(bundle["files"]), 2)
        verify_model(bundle, self.model, self.cache)
        for item in bundle["files"]:
            self.assertTrue((self.cache / "objects" / "sha256" / item["sha256"][:2] / item["sha256"]).exists())
        (self.model / "dictionary.yaml").write_text("phonemes: [a, c]\n", encoding="utf-8")
        with self.assertRaises(SessionError):
            verify_model(bundle, self.model, self.cache)

    def test_missing_archive_and_extra_installed_file_are_rejected(self):
        bad = dict(self.archive, sha256="0" * 64, cache_uri="cache://sha256/" + "0" * 64)
        with self.assertRaises(SessionError):
            register_model(self.model, self.cache, model_id="fixture-singer",
                           voice_kind="synthetic", source_archive=bad,
                           license_ref="fixture/private-audition", output=self.root / "bad.json")
        bundle = register_model(self.model, self.cache, model_id="fixture-singer",
                                voice_kind="synthetic", source_archive=self.archive,
                                license_ref="fixture/private-audition", output=self.root / "bundle.json")
        (self.model / "new-file").write_bytes(b"unexpected")
        with self.assertRaises(SessionError):
            verify_model(bundle, self.model, self.cache)

    def test_vocoder_bundle_has_no_singer_identity(self):
        bundle = register_model(self.model, self.cache, model_id="fixture-vocoder",
                                component_kind="vocoder", voice_kind="none",
                                source_archive=self.archive, license_ref="fixture/private-audition",
                                output=self.root / "vocoder.json")
        self.assertEqual(bundle["voice_kind"], "none")
        verify_model(bundle, self.model, self.cache)
        with self.assertRaises(SessionError):
            register_model(self.model, self.cache, model_id="bad-vocoder",
                           component_kind="vocoder", voice_kind="human",
                           source_archive=self.archive, license_ref="fixture/private-audition",
                           output=self.root / "bad-vocoder.json")


if __name__ == "__main__":
    unittest.main()
