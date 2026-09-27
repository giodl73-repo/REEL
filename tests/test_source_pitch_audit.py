"""Known-tone fixture for cache-verified source-versus-score pitch prompts."""

import hashlib
import json
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen

import numpy as np
import soundfile as sf

from perform.session import SessionError
from perform.review_prompts import load_source_pitch_prompts
from perform.server import Workbench, make_handler
from perform.source_pitch_audit import audit_source_pitch


class SourcePitchAuditTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.cache = self.root / "cache"
        def store(name, content):
            digest = hashlib.sha256(content).hexdigest()
            target = self.cache / "objects/sha256" / digest[:2] / digest
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content)
            return {"logical_id": name, "cache_uri": f"cache://sha256/{digest}",
                    "sha256": digest, "bytes": len(content)}
        self.store = store
        rate = 22050
        signal = np.zeros(rate * 2, dtype=np.float32)
        for start in (1.0, 1.25):
            first, last = round(start * rate), round((start + .25) * rate)
            signal[first:last] = .2 * np.sin(2 * np.pi * 220 * np.arange(last - first) / rate)
        source_path = self.root / "vocal.wav"
        sf.write(source_path, signal, rate, subtype="PCM_24")
        vocal = store("fixture-isolated-vocal", source_path.read_bytes())
        score_source = store("fixture-source-score", b"written fixture")
        session = {"schema": "perform.song-session.v1", "session_id": "pitch-fixture",
                   "title": "Pitch fixture", "source_status": "synthetic",
                   "passage": {"start": 1.0, "end": 1.75},
                   "sources": {"score": score_source, "original": vocal, "vocal": vocal,
                               "backing": vocal},
                   "events": [{"id": f"e{i}", "start": 1 + (i - 1) * .25,
                               "end": 1 + i * .25, "spanish": f"syllable{i}",
                               "pitch_candidate": 57, "pitch_status": "draft", "lane": "unknown",
                               "phrase_id": "line-1" if i < 3 else "line-2", "occurrence": 1}
                              for i in range(1, 4)]}
        self.session_path = self.root / "session.json"
        session["events"][0]["vocal_pitch_candidate"] = 57
        self.session_path.write_text(json.dumps(session), encoding="utf-8")
        score = {"schema": "perform.performance-score.v1", "score_id": "pitch-fixture-es",
                 "session_id": session["session_id"], "source_score_sha256": score_source["sha256"],
                 "import_source": score_source, "language": "es", "selection_state": "unselected-draft",
                 "pitch_claim": "synthetic test pitches", "passage": session["passage"],
                 "notes": [{"id": f"n{i}", "start": event["start"], "end": event["end"],
                            "pitch": 69 if i == 1 else 57, "lyric": event["spanish"],
                            "lane": "unknown", "review_state": "unreviewed",
                            "source_event_ids": [event["id"]]}
                           for i, event in enumerate(session["events"], 1)],
                 "unmapped_source_event_ids": []}
        self.score_path = self.root / "score.json"
        self.score_path.write_text(json.dumps(score), encoding="utf-8")
        store("fixture-performance-score", self.score_path.read_bytes())

    def tearDown(self):
        self.temp.cleanup()

    def test_known_tone_disagreement_match_and_silence(self):
        score_bytes = self.score_path.read_bytes()
        result = audit_source_pitch(self.session_path, self.score_path, self.cache,
                                    self.root / "audit.json")
        self.assertEqual(result["summary"]["register-disagreement-review"], 1)
        self.assertEqual([row["status"] for row in result["notes"]],
                         ["register-disagreement-review", "screened", "low-energy"])
        self.assertAlmostEqual(result["notes"][0]["source_pitch_midi_yin"], 57, delta=.3)
        self.assertEqual(result["notes"][0]["source_event_ids"], ["e1"])
        self.assertEqual(result["summary"]["flagged_within_two_semitones_of_prior"], 1)
        self.assertEqual(self.score_path.read_bytes(), score_bytes)

    def test_changed_cached_vocal_fails_before_output(self):
        session = json.loads(self.session_path.read_text())
        session["sources"]["vocal"]["sha256"] = "0" * 64
        self.session_path.write_text(json.dumps(session), encoding="utf-8")
        with self.assertRaises(SessionError):
            audit_source_pitch(self.session_path, self.score_path, self.cache,
                               self.root / "bad-audit.json")
        self.assertFalse((self.root / "bad-audit.json").exists())

    def test_cached_audit_opens_in_workbench_and_rejects_changed_note(self):
        report_path = self.root / "audit.json"
        audit_source_pitch(self.session_path, self.score_path, self.cache, report_path)
        self.store("fixture-source-pitch-audit", report_path.read_bytes())
        workbench = Workbench(self.session_path, self.root / "candidate.json", self.cache,
                              performance_score_path=self.score_path,
                              score_candidate_path=self.root / "score-candidate.json",
                              source_pitch_audit_path=report_path)
        self.assertEqual([item["note_id"] for item in workbench.source_pitch_prompts], ["n1"])
        self.assertEqual(workbench.source_pitch_summary["notes"], 3)
        changed = json.loads(report_path.read_text())
        changed["notes"][0]["source_event_ids"] = ["e2"]
        report_path.write_text(json.dumps(changed), encoding="utf-8")
        self.store("changed-source-pitch-audit", report_path.read_bytes())
        with self.assertRaises(SessionError):
            load_source_pitch_prompts(report_path, self.cache, json.loads(self.session_path.read_text()),
                                      self.session_path, json.loads(self.score_path.read_text()),
                                      hashlib.sha256(self.score_path.read_bytes()).hexdigest())

    def test_phrase_lane_candidate_updates_linked_notes_only(self):
        score_before = self.score_path.read_bytes()
        workbench = Workbench(self.session_path, self.root / "candidate.json", self.cache,
                              performance_score_path=self.score_path,
                              score_candidate_path=self.root / "score-candidate.json")
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        body = json.dumps({"phrase_id": "line-1", "occurrence": 1, "lane": "male"}).encode()
        try:
            with urlopen(Request(base + "/api/score-phrase-lane", data=body,
                                 headers={"Content-Type": "application/json", "Origin": base})) as response:
                edits = json.load(response)["edits"]
            self.assertEqual({key: value["lane"] for key, value in edits.items()},
                             {"n1": "male", "n2": "male"})
            self.assertEqual(self.score_path.read_bytes(), score_before)
            with self.assertRaises(HTTPError) as rejected:
                urlopen(Request(base + "/api/score-phrase-lane", data=body,
                                headers={"Content-Type": "application/json",
                                         "Origin": "https://invalid.example"}))
            self.assertEqual(rejected.exception.code, 400)
            with self.assertRaises(SessionError):
                workbench.edit_score_phrase_lane({"phrase_id": "line-1", "occurrence": 1,
                                                  "lane": "unsupported"})
            workbench.performance_score["notes"][0]["source_event_ids"].append("e3")
            with self.assertRaisesRegex(SessionError, "crosses or omits"):
                workbench.edit_score_phrase_lane({"phrase_id": "line-1", "occurrence": 1,
                                                  "lane": "female"})
            self.assertEqual(json.loads((self.root / "score-candidate.json").read_text())["edits"], edits)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=2)


if __name__ == "__main__":
    unittest.main()
