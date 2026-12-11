"""The published synthetic fixture really contains all four seeded defects."""

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
import soundfile as sf

from perform.server import Workbench
from perform.session import verify_asset


class SyntheticFixtureTest(unittest.TestCase):
    def test_build_contains_audible_wrong_note_short_slot_repeat_and_handoff(self):
        source = Path(__file__).resolve().parents[1] / "fixtures/synthetic-two-lane-v1/build.py"
        spec = importlib.util.spec_from_file_location("synthetic_fixture_builder", source)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            built = module.build(out)
            session, review, truth = built["session"], built["review"], built["truth"]
            self.assertEqual(len(session["events"]), 5)
            self.assertEqual((session["events"][2]["lane"], session["events"][3]["lane"]),
                             ("male", "female"))
            self.assertEqual((session["events"][0]["phrase_id"], session["events"][3]["phrase_id"]),
                             ("phrase-a", "phrase-a"))
            self.assertEqual((session["events"][0]["occurrence"], session["events"][3]["occurrence"]),
                             (1, 2))
            self.assertEqual(truth["short_slot"]["event_id"], "n2")
            self.assertTrue(any(item["event_id"] == "n2" and item["code"] == "short_source_slot"
                                for item in review["findings"]))
            self.assertTrue(any(item["event_id"] == "n5" and item["code"] == "pitch_class_disagreement"
                                for item in review["findings"]))
            self.assertTrue(any(item["event_id"] == "n4" and item["code"] == "repeat_occurrence_review"
                                for item in review["findings"]))
            self.assertTrue(any(item["event_id"] == "n3" and item["code"] == "lane_change_review"
                                for item in review["findings"]))
            vocal_path = verify_asset(out / "cache", session["sources"]["vocal"])
            vocal, rate = sf.read(vocal_path)
            sampled = vocal[round(2.56 * rate):round(2.84 * rate)]
            spectrum = np.abs(np.fft.rfft(sampled * np.hanning(len(sampled))))
            frequency = np.fft.rfftfreq(len(sampled), 1 / rate)[int(np.argmax(spectrum))]
            self.assertAlmostEqual(frequency, 440, delta=3)
            workbench = Workbench(out / "session.json", out / "candidate.json", out / "cache")
            self.assertEqual(workbench.score_model["mapped_session_events"], 5)
            before = (out / "score.musicxml").read_bytes()
            workbench.edit({"event_id": "n5", "field": "pitch", "value": 69})
            self.assertEqual((out / "score.musicxml").read_bytes(), before)
            self.assertEqual(json.loads((out / "candidate.json").read_text())["edits"]["n5"]["pitch"], 69)


if __name__ == "__main__":
    unittest.main()
