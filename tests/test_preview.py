"""Candidate preview identity and refusal tests with synthetic song bytes."""

import hashlib
import json
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.request import Request, urlopen

import yaml

from perform.performance_score import import_ustx, new_score_candidate
from perform.preview import prepare_openutau_preview
from perform.session import SessionError, new_candidate
from perform.server import Workbench, make_handler


class PreviewTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.cache = self.root / "cache"
        self.output = self.root / "previews"
        def write(name, content):
            path = self.root / name
            path.write_bytes(content)
            return path
        self.cached = lambda path, name: self._cached(path, name)
        ustx = {"ustx_version": "0.9", "tempos": [{"position": 0, "bpm": 120}],
                "tracks": [{"track_name": "synthetic"}],
                "voice_parts": [{"track_no": 0, "position": 0, "notes": [
                    {"position": 0, "duration": 480, "tone": 55, "lyric": "sun"},
                    {"position": 480, "duration": 480, "tone": 57, "lyric": "light"}]}]}
        self.source = write("source.ustx", yaml.safe_dump(ustx).encode())
        source_asset = self.cached(self.source, "synthetic-source")
        session = {"schema": "perform.song-session.v1", "session_id": "preview-fixture",
                   "title": "Preview fixture", "source_status": "synthetic",
                   "passage": {"start": 0.0, "end": 1.0},
                   "sources": {key: source_asset for key in ("score", "original", "vocal", "backing", "underlay")},
                   "events": [{"id": "e1", "start": 0.0, "end": .5, "spanish": "sol",
                               "pitch_candidate": 55, "pitch_status": "draft", "lane": "unknown"},
                              {"id": "e2", "start": .5, "end": 1.0, "spanish": "luz",
                               "pitch_candidate": 57, "pitch_status": "draft", "lane": "unknown"}]}
        self.session = write("session.json", json.dumps(session).encode())
        score = import_ustx(session, "underlay", self.source, "en")
        self.score = write("score.json", json.dumps(score).encode())
        self.candidate = write("candidate.json", json.dumps(new_candidate(session)).encode())
        score_candidate = new_score_candidate(score, hashlib.sha256(self.score.read_bytes()).hexdigest())
        self.score_candidate = write("score-candidate.json", json.dumps(score_candidate).encode())
        singer = write("singer.json", json.dumps({"schema": "perform.model-bundle.v1", "model_id": "synthetic-singer", "component_kind": "singer",
                                                  "voice_kind": "synthetic", "selection_state": "technical-audition-only"}).encode())
        vocoder = write("vocoder.json", json.dumps({"schema": "perform.model-bundle.v1", "model_id": "synthetic-vocoder",
                                                    "component_kind": "vocoder", "selection_state": "technical-audition-only"}).encode())
        core = write("core.dll", b"synthetic runtime core")
        terms = write("terms.txt", b"synthetic fixture only")
        for path, name in ((self.session, "session"), (self.score, "score"),
                           (self.candidate, "candidate"), (self.score_candidate, "score-candidate")):
            self.cached(path, name)
        profile = {"schema": "perform.openutau-preview-profile.v1",
                   "profile_id": "synthetic-voice", "selection_state": "technical-audition-only",
                   "voice_kind": "synthetic", "engine_id": "openutau-diffsinger",
                   "processing_mode": "local", "license_scope": "private-technical-audition-only",
                   "language": "en", "singer_id": "synthetic_singer", "voice_color": "neutral",
                   "phonemizer": "OpenUtau.Core.SyntheticPhonemizer", "vocal_gain": .3,
                   "singer_bundle": self.cached(singer, "singer"),
                   "vocoder_bundle": self.cached(vocoder, "vocoder"),
                   "runtime_core": self.cached(core, "core"), "terms": self.cached(terms, "terms")}
        self.profile = write("profile.json", json.dumps(profile).encode())

    def tearDown(self):
        self.temp.cleanup()

    def _cached(self, path, logical_id):
        content = path.read_bytes()
        digest = hashlib.sha256(content).hexdigest()
        target = self.cache / "objects" / "sha256" / digest[:2] / digest
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content)
        return {"logical_id": logical_id, "cache_uri": f"cache://sha256/{digest}",
                "sha256": digest, "bytes": len(content)}

    def prepare(self):
        return prepare_openutau_preview(self.session, self.candidate, self.score,
                                        self.score_candidate, self.profile, self.cache, self.output)

    def test_score_edit_creates_new_hash_bound_preview_without_changing_import(self):
        source_bytes, score_bytes = self.source.read_bytes(), self.score.read_bytes()
        first, first_dir = self.prepare()
        preparation = json.loads((first_dir / "score-preparation" / "receipt.json").read_text())
        self.assertEqual(preparation["schema"], "perform.score-preparation-receipt.v1")
        self.assertEqual(first["score_preparation_receipt"]["sha256"],
                         hashlib.sha256((first_dir / "score-preparation" / "receipt.json").read_bytes()).hexdigest())
        again, again_dir = self.prepare()
        self.assertEqual((first["preview_id"], first_dir), (again["preview_id"], again_dir))
        candidate = json.loads(self.score_candidate.read_text())
        candidate["edits"]["preview-fixture-en-n0001"] = {"pitch": 54}
        self.score_candidate.write_text(json.dumps(candidate), encoding="utf-8")
        second, second_dir = self.prepare()
        self.assertNotEqual(first["preview_id"], second["preview_id"])
        self.assertEqual(yaml.safe_load((second_dir / "singer-binding" / "singer.ustx").read_text())["voice_parts"][0]["notes"][0]["tone"], 54)
        self.assertEqual(self.source.read_bytes(), source_bytes)
        self.assertEqual(self.score.read_bytes(), score_bytes)
        self.assertTrue(first_dir.joinpath("score-preparation", "effective-score.json").exists())
        binding = json.loads((first_dir / "singer-binding" / "receipt.json").read_text())
        self.assertEqual(first["singer_binding_receipt"]["sha256"],
                         hashlib.sha256((first_dir / "singer-binding" / "receipt.json").read_bytes()).hexdigest())
        self.assertEqual(binding["score_preparation"]["sha256"], first["score_preparation_receipt"]["sha256"])

    def test_phonetic_hint_and_human_model_are_rejected_before_render(self):
        candidate = json.loads(self.score_candidate.read_text())
        candidate["edits"]["preview-fixture-en-n0001"] = {"phonetic_hint": "s ah n"}
        self.score_candidate.write_text(json.dumps(candidate), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "phonetic hints"):
            self.prepare()
        candidate["edits"] = {}
        self.score_candidate.write_text(json.dumps(candidate), encoding="utf-8")
        profile = json.loads(self.profile.read_text())
        profile["voice_kind"] = "human"
        self.profile.write_text(json.dumps(profile), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "synthetic"):
            self.prepare()

    def test_workbench_renders_saved_candidate_and_serves_versioned_take(self):
        workbench = Workbench(
            self.session, self.candidate, self.cache, self.score, self.score_candidate,
            preview_profile_path=self.profile, preview_output_root=self.output,
            preview_runtime_root=self.root, preview_singer_root=self.root,
            preview_vocoder_root=self.root)
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        audio = self.root / "preview.wav"
        audio.write_bytes(b"RIFF" + b"synthetic-audio" * 12)
        media = self._cached(audio, "fixture-preview-mix")
        def fake_render(*args):
            plan, folder = self.prepare()
            def cached_json(name, value):
                path = folder / name
                path.write_text(json.dumps(value), encoding="utf-8")
                return self._cached(path, name)
            engine_receipt = cached_json("engine-receipt.json", {
                "schema": "perform.openutau-receipt.v1", "job_sha256": plan["engine_job"]["sha256"],
                "dry_vocal": media})
            mix_job = cached_json("mix-job.json", {
                "schema": "perform.mix-job.v1", "performance_score": plan["effective_score"],
                "dry_vocal": media, "backing_sha256": json.loads(self.session.read_text())["sources"]["backing"]["sha256"]})
            mix_receipt = cached_json("mix-receipt.json", {
                "schema": "perform.mix-receipt.v1", "output": media,
                "candidate_sha256": plan["candidate"]["sha256"],
                "backing": json.loads(self.session.read_text())["sources"]["backing"]})
            receipt = {"schema": "perform.openutau-preview-receipt.v1",
                       "preview_id": plan["preview_id"], "selection_state": "unselected-audition",
                       "plan_sha256": hashlib.sha256((folder / "plan.json").read_bytes()).hexdigest(),
                       "score_candidate": plan["score_candidate"], "profile": plan["profile"],
                       "engine_receipt": engine_receipt, "mix_job": mix_job,
                       "mix_receipt": mix_receipt,
                       "dry_vocal": media, "mix_output": media}
            (folder / "receipt.json").write_text(json.dumps(receipt), encoding="utf-8")
            return receipt
        try:
            with urlopen(base + "/api/state") as response:
                self.assertTrue(json.load(response)["preview_configured"])
            with patch("perform.server.render_openutau_preview", side_effect=fake_render) as renderer:
                with urlopen(Request(base + "/api/preview", data=b"{}",
                                     headers={"Content-Type": "application/json", "Origin": base})) as response:
                    first = json.load(response)
                self.assertEqual(renderer.call_count, 1)
            with urlopen(Request(base + "/media/preview", headers={"Range": "bytes=0-3"})) as response:
                self.assertEqual(response.status, 206)
                self.assertEqual(response.read(), b"RIFF")
            with patch("perform.server.render_openutau_preview", side_effect=AssertionError("rerendered")):
                with urlopen(Request(base + "/api/preview", data=b"{}",
                                     headers={"Content-Type": "application/json", "Origin": base})) as response:
                    self.assertEqual(json.load(response)["preview_id"], first["preview_id"])
            with self.assertRaises(HTTPError) as rejected:
                urlopen(Request(base + "/api/preview", data=b"{}",
                                headers={"Content-Type": "application/json", "Origin": "https://invalid.example"}))
            self.assertEqual(rejected.exception.code, 400)
            receipt_path = self.output / f"preview-{first['preview_id']}" / "receipt.json"
            altered = json.loads(receipt_path.read_text())
            other_audio = self.root / "other.wav"
            other_audio.write_bytes(b"RIFFdifferent-valid-cached-take")
            altered["mix_output"] = self._cached(other_audio, "other-preview-mix")
            receipt_path.write_text(json.dumps(altered), encoding="utf-8")
            with self.assertRaises(HTTPError) as mismatched:
                urlopen(Request(base + "/api/preview", data=b"{}",
                                headers={"Content-Type": "application/json", "Origin": base}))
            self.assertEqual(mismatched.exception.code, 400)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=2)


if __name__ == "__main__":
    unittest.main()
