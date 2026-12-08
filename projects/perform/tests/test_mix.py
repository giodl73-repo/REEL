"""Synthetic passage mix and voice-permission contract checks."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
import soundfile as sf
import yaml

from perform.mix import mix_passage, validate_mix_job
from perform.session import SessionError, new_candidate


class MixTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.cache = self.root / "cache"

        def store(name, data):
            digest = hashlib.sha256(data).hexdigest()
            path = self.cache / "objects" / "sha256" / digest[:2] / digest
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            return {"logical_id": name, "cache_uri": f"cache://sha256/{digest}",
                    "sha256": digest, "bytes": len(data)}

        def audio(name, samples):
            path = self.root / f"{name}.wav"
            sf.write(path, samples, 1000, subtype="PCM_24")
            return store(name, path.read_bytes())

        self.backing = audio("backing", np.full((4000, 2), 0.1, dtype=np.float32))
        self.dry = audio("dry", np.full((1800, 1), 0.2, dtype=np.float32))
        self.model = store("test-model", b"synthetic model identity")
        self.session = {
            "schema": "perform.song-session.v1", "session_id": "test-mix", "title": "Synthetic",
            "source_status": "synthetic", "passage": {"start": 1.0, "end": 3.0},
            "sources": {"score": store("score", b"score"), "original": store("original", b"mix"),
                        "vocal": self.dry, "backing": self.backing},
            "events": [{"id": "n1", "start": 1.0, "end": 1.5, "spanish": "sol", "english": "sun",
                        "pitch_candidate": 60, "pitch_status": "unapproved", "lane": "male"}],
        }
        self.session_path = self.root / "session.json"
        self.session_path.write_text(json.dumps(self.session), encoding="utf-8")
        self.candidate_path = self.root / "candidate.json"
        self.candidate_path.write_text(json.dumps(new_candidate(self.session)), encoding="utf-8")
        self.job = {
            "schema": "perform.mix-job.v1", "job_id": "synthetic-en-01", "session_id": "test-mix",
            "candidate_sha256": hashlib.sha256(self.candidate_path.read_bytes()).hexdigest(),
            "backing_sha256": self.backing["sha256"], "language": "en",
            "selection_state": "unselected-audition", "vocal_gain": 1.0,
            "dry_vocal": self.dry,
            "engine": {"engine_id": "fixture-engine", "voice_kind": "synthetic", "model": self.model},
        }
        self.job_path = self.root / "job.json"
        self.job_path.write_text(json.dumps(self.job), encoding="utf-8")

    def tearDown(self):
        self.temp.cleanup()

    def test_exact_cached_inputs_produce_reopenable_audition(self):
        output_dir = self.root / "out"
        receipt = mix_passage(self.session_path, self.candidate_path, self.job_path, self.cache, output_dir)
        mixed, rate = sf.read(output_dir / "synthetic-en-01-mix.wav", dtype="float32")
        self.assertEqual((rate, mixed.shape), (1000, (2000, 2)))
        self.assertAlmostEqual(float(mixed[0, 0]), 0.3, places=4)
        self.assertAlmostEqual(float(mixed[-1, 0]), 0.1, places=4)
        self.assertEqual(receipt["output"]["sha256"],
                         hashlib.sha256((output_dir / "synthetic-en-01-mix.wav").read_bytes()).hexdigest())
        self.assertTrue((self.cache / "objects" / "sha256" / receipt["output"]["sha256"][:2] /
                         receipt["output"]["sha256"]).is_file())
        self.assertTrue((self.cache / "objects" / "sha256" / receipt["receipt_asset"]["sha256"][:2] /
                         receipt["receipt_asset"]["sha256"]).is_file())
        self.assertEqual(receipt["selection_state"], "unselected-audition")
        with self.assertRaises(SessionError):
            mix_passage(self.session_path, self.candidate_path, self.job_path, self.cache, output_dir)

    def test_rejects_stale_candidate_and_unscoped_human_voice(self):
        stale = json.loads(json.dumps(self.job))
        stale["candidate_sha256"] = "0" * 64
        with self.assertRaises(SessionError):
            validate_mix_job(self.session, self.candidate_path.read_bytes(), stale)
        human = json.loads(json.dumps(self.job))
        human["engine"].update({"voice_kind": "human", "speaker_id": "person-01"})
        with self.assertRaises(SessionError):
            validate_mix_job(self.session, self.candidate_path.read_bytes(), human)
        human["engine"]["permission"] = {
            "speaker_id": "person-01", "model_sha256": self.model["sha256"],
            "mode": "synthesized-singing", "use": "private-audition", "languages": ["es"],
            "receipt": self.model,
        }
        with self.assertRaises(SessionError):
            validate_mix_job(self.session, self.candidate_path.read_bytes(), human)

    def test_human_voice_record_is_bound_to_model_language_and_use(self):
        record = {"schema": "perform.voice-permission.v1", "decision": "approved",
                  "speaker_id": "person-01", "model_sha256": self.model["sha256"],
                  "mode": "synthesized-singing", "use": "private-audition",
                  "languages": ["en"], "recorded_by": "fixture-reviewer"}
        data = json.dumps(record).encode()
        digest = hashlib.sha256(data).hexdigest()
        path = self.cache / "objects" / "sha256" / digest[:2] / digest
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        human = json.loads(json.dumps(self.job))
        human["engine"].update({"voice_kind": "human", "speaker_id": "person-01",
                                "permission": {"speaker_id": "person-01", "model_sha256": self.model["sha256"],
                                               "mode": "synthesized-singing", "use": "private-audition",
                                               "languages": ["en"],
                                               "receipt": {"logical_id": "permission", "sha256": digest,
                                                           "cache_uri": f"cache://sha256/{digest}", "bytes": len(data)}}})
        self.job_path.write_text(json.dumps(human), encoding="utf-8")
        receipt = mix_passage(self.session_path, self.candidate_path, self.job_path,
                              self.cache, self.root / "human-out")
        self.assertEqual(receipt["engine"]["permission"]["model_sha256"], self.model["sha256"])
        record["decision"] = "pending"
        changed = json.dumps(record).encode()
        changed_digest = hashlib.sha256(changed).hexdigest()
        changed_path = self.cache / "objects" / "sha256" / changed_digest[:2] / changed_digest
        changed_path.parent.mkdir(parents=True, exist_ok=True)
        changed_path.write_bytes(changed)
        human["engine"]["permission"]["receipt"].update(
            {"sha256": changed_digest, "cache_uri": f"cache://sha256/{changed_digest}", "bytes": len(changed)})
        self.job_path.write_text(json.dumps(human), encoding="utf-8")
        with self.assertRaises(SessionError):
            mix_passage(self.session_path, self.candidate_path, self.job_path,
                        self.cache, self.root / "denied-out")

    def test_openutau_mix_requires_matching_score_render_and_dry_vocal(self):
        def store(name, data):
            digest = hashlib.sha256(data).hexdigest()
            path = self.cache / "objects" / "sha256" / digest[:2] / digest
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            return {"logical_id": name, "cache_uri": f"cache://sha256/{digest}",
                    "sha256": digest, "bytes": len(data)}

        score = {"schema": "perform.performance-score.v1", "score_id": "fixture-en",
                 "session_id": self.session["session_id"],
                 "source_score_sha256": self.session["sources"]["score"]["sha256"],
                 "import_source": self.session["sources"]["score"], "language": "en",
                 "selection_state": "unselected-draft", "passage": self.session["passage"],
                 "notes": [{"id": "fixture-n1", "start": 1.0, "end": 1.5,
                            "pitch": 60, "lyric": "sun", "lane": "male",
                            "review_state": "unreviewed", "source_event_ids": ["n1"]}],
                 "unmapped_source_event_ids": []}
        score_asset = store("performance-score", json.dumps(score).encode())
        ustx = {"tempos": [{"position": 0, "bpm": 120}], "tracks": [{"singer": "fixture"}],
                "voice_parts": [{"track_no": 0, "position": 0,
                                 "notes": [{"position": 0, "duration": 480, "tone": 60, "lyric": "sun"}]}]}
        ustx_asset = store("render-ustx", yaml.safe_dump(ustx).encode())
        model = store("singer-model", json.dumps({"model_id": "fixture-model"}).encode())
        render = {"schema": "perform.openutau-job.v1", "job_id": "fixture-render",
                  "selection_state": "technical-audition-only", "language": "en",
                  "singer_id": "fixture", "singer_model_id": "fixture-model",
                  "vocoder_model_id": "fixture-vocoder",
                  "singer_bundle_sha256": model["sha256"],
                  "vocoder_bundle_sha256": "a" * 64,
                  "ustx": ustx_asset, "runtime_core": self.model}
        render_asset = store("render-job", json.dumps(render).encode())
        receipt = {"schema": "perform.openutau-receipt.v1", "job_id": "fixture-render",
                   "job_sha256": render_asset["sha256"],
                   "selection_state": "technical-audition-only", "language": "en",
                   "dry_vocal": {key: self.dry[key] for key in ("sha256", "bytes", "cache_uri")},
                   "singer_id": "fixture", "voice_color": None,
                   "singer_model_id": "fixture-model",
                   "singer_bundle_sha256": model["sha256"],
                   "vocoder_model_id": "fixture-vocoder",
                   "vocoder_bundle_sha256": "a" * 64,
                   "runtime_core": self.model, "ustx": ustx_asset}
        receipt_asset = store("render-receipt", json.dumps(receipt).encode())
        job = json.loads(json.dumps(self.job))
        job["performance_score"] = score_asset
        job["engine"] = {"engine_id": "openutau-diffsinger", "voice_kind": "synthetic",
                         "model": model, "singer_id": "fixture",
                         "render_job": render_asset, "render_receipt": receipt_asset}
        self.job_path.write_text(json.dumps(job), encoding="utf-8")
        mix_passage(self.session_path, self.candidate_path, self.job_path,
                    self.cache, self.root / "openutau-out")
        wrong = json.loads(json.dumps(job))
        wrong["dry_vocal"] = self.backing
        self.job_path.write_text(json.dumps(wrong), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "mix dry vocal differs"):
            mix_passage(self.session_path, self.candidate_path, self.job_path,
                        self.cache, self.root / "wrong-dry-out")
        wrong = json.loads(json.dumps(job))
        changed = yaml.safe_load(yaml.safe_dump(ustx))
        changed["voice_parts"][0]["notes"][0]["tone"] = 61
        wrong_ustx = store("wrong-ustx", yaml.safe_dump(changed).encode())
        wrong_render = dict(render, ustx=wrong_ustx)
        wrong_render_asset = store("wrong-render-job", json.dumps(wrong_render).encode())
        wrong_receipt = dict(receipt, job_sha256=wrong_render_asset["sha256"], ustx=wrong_ustx)
        wrong["engine"]["render_job"] = wrong_render_asset
        wrong["engine"]["render_receipt"] = store("wrong-render-receipt", json.dumps(wrong_receipt).encode())
        self.job_path.write_text(json.dumps(wrong), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "USTX notes differ"):
            mix_passage(self.session_path, self.candidate_path, self.job_path,
                        self.cache, self.root / "wrong-score-out")


if __name__ == "__main__":
    unittest.main()
