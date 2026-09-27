"""Candidate preview identity and refusal tests with synthetic song bytes."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import yaml

from perform.performance_score import import_ustx, new_score_candidate
from perform.preview import prepare_openutau_preview
from perform.session import SessionError, new_candidate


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
        singer = write("singer.json", json.dumps({"model_id": "synthetic-singer", "component_kind": "singer",
                                                  "voice_kind": "synthetic"}).encode())
        vocoder = write("vocoder.json", json.dumps({"model_id": "synthetic-vocoder",
                                                    "component_kind": "vocoder"}).encode())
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
        again, again_dir = self.prepare()
        self.assertEqual((first["preview_id"], first_dir), (again["preview_id"], again_dir))
        candidate = json.loads(self.score_candidate.read_text())
        candidate["edits"]["preview-fixture-en-n0001"] = {"pitch": 54}
        self.score_candidate.write_text(json.dumps(candidate), encoding="utf-8")
        second, second_dir = self.prepare()
        self.assertNotEqual(first["preview_id"], second["preview_id"])
        self.assertEqual(yaml.safe_load((second_dir / "singer.ustx").read_text())["voice_parts"][0]["notes"][0]["tone"], 54)
        self.assertEqual(self.source.read_bytes(), source_bytes)
        self.assertEqual(self.score.read_bytes(), score_bytes)
        self.assertEqual(first_dir.joinpath("effective-score.json").exists(), True)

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


if __name__ == "__main__":
    unittest.main()
