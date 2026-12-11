"""Signal-based dry-vocal prompts on a disclosed synthetic gap fixture."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
import soundfile as sf

from perform.render_audit import audit_dry_render
from perform.session import SessionError, new_candidate


class DryRenderAuditTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.cache = self.root / "cache"

        def store(name, data):
            digest = hashlib.sha256(data).hexdigest()
            target = self.cache / "objects/sha256" / digest[:2] / digest
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            return {"logical_id": name, "sha256": digest, "bytes": len(data),
                    "cache_uri": f"cache://sha256/{digest}"}

        def audio(name, signal):
            path = self.root / f"{name}.wav"
            sf.write(path, signal, 1000, subtype="PCM_24")
            return store(name, path.read_bytes())

        score_source = store("source-score", b"synthetic score")
        original = audio("original", np.full((2000, 2), .1, dtype=np.float32))
        backing = audio("backing", np.full((2000, 2), .08, dtype=np.float32))
        dry_signal = np.concatenate([np.full(200, .2), np.zeros(200), np.full(200, .25)])
        dry = audio("dry", dry_signal)
        model = store("synthetic-model", b"fixture singer")
        events = [{"id": f"event-{number}", "start": 1 + (number - 1) * .2,
                   "end": 1 + number * .2, "spanish": syllable, "english": word,
                   "pitch_candidate": pitch, "pitch_status": "unreviewed", "lane": "male"}
                  for number, (syllable, word, pitch) in enumerate(
                      [("uno", "one", 60), ("dos", "two", 62), ("tres", "three", 64)], 1)]
        session = {"schema": "perform.song-session.v1", "session_id": "gap-fixture", "title": "Gap fixture",
                   "source_status": "synthetic", "passage": {"start": 1., "end": 1.6},
                   "sources": {"score": score_source, "original": original, "vocal": dry, "backing": backing},
                   "events": events}
        self.session_path = self.root / "session.json"
        self.session_path.write_text(json.dumps(session), encoding="utf-8")
        self.candidate_path = self.root / "candidate.json"
        self.candidate_path.write_text(json.dumps(new_candidate(session)), encoding="utf-8")
        score = {"schema": "perform.performance-score.v1", "score_id": "gap-fixture-score",
                 "session_id": session["session_id"], "source_score_sha256": score_source["sha256"],
                 "import_source": score_source, "language": "en", "selection_state": "unselected-draft",
                 "passage": session["passage"],
                 "notes": [{"id": f"note-{i}", "start": event["start"], "end": event["end"],
                            "pitch": event["pitch_candidate"], "lyric": event["english"],
                            "lane": "male", "review_state": "unreviewed", "source_event_ids": [event["id"]]}
                           for i, event in enumerate(events, 1)], "unmapped_source_event_ids": []}
        score_asset = store("performance-score", json.dumps(score).encode())
        self.job = {"schema": "perform.mix-job.v1", "job_id": "gap-fixture-mix",
                    "session_id": session["session_id"],
                    "candidate_sha256": hashlib.sha256(self.candidate_path.read_bytes()).hexdigest(),
                    "backing_sha256": backing["sha256"], "language": "en",
                    "selection_state": "unselected-audition", "vocal_gain": .5,
                    "dry_vocal": dry, "performance_score": score_asset,
                    "engine": {"engine_id": "fixture-engine", "voice_kind": "synthetic", "model": model}}
        self.job_path = self.root / "mix-job.json"
        self.job_path.write_text(json.dumps(self.job), encoding="utf-8")

    def tearDown(self):
        self.temp.cleanup()

    def test_flags_exact_quiet_slot_without_rewriting_notes(self):
        result = audit_dry_render(self.session_path, self.candidate_path, self.job_path,
                                  self.cache, self.root / "audit.json")
        self.assertEqual(result["schema"], "perform.dry-render-audit.v2")
        self.assertEqual(result["summary"], {"notes": 3, "short_note_slots": 0,
                                             "isolated_low_energy_slots": 1})
        self.assertEqual(result["notes"][1]["source_event_ids"], ["event-2"])
        self.assertEqual(result["notes"][1]["prompts"], ["isolated-low-energy-slot-review"])
        self.assertEqual(result["notes"][0]["prompts"], [])
        self.assertEqual(result["notes"][2]["prompts"], [])
        self.assertEqual(json.loads((self.root / "audit.json").read_text())["dry_vocal"], self.job["dry_vocal"])

    def test_changed_dry_asset_fails_before_report(self):
        self.job["dry_vocal"]["sha256"] = "0" * 64
        self.job_path.write_text(json.dumps(self.job), encoding="utf-8")
        with self.assertRaises(SessionError):
            audit_dry_render(self.session_path, self.candidate_path, self.job_path,
                             self.cache, self.root / "bad-audit.json")
        self.assertFalse((self.root / "bad-audit.json").exists())
