"""Whole-song assembly checks with only synthetic sound and source events."""

import hashlib
import json
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path
from urllib.request import Request, urlopen

import numpy as np
import soundfile as sf

from perform.assembly import assemble_song
from perform.mix import mix_passage
from perform.server import Workbench, make_handler
from perform.session import SessionError, new_candidate, verify_asset


class AssemblyTest(unittest.TestCase):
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

        def json_asset(name, value):
            return store(name, (json.dumps(value) + "\n").encode())

        def audio_asset(name, signal):
            path = self.root / f"{name}.wav"
            sf.write(path, signal, 1000, subtype="PCM_24")
            return store(name, path.read_bytes())

        backing = audio_asset("backing", np.full((5000, 2), .1, dtype=np.float32))
        original = audio_asset("original", np.full((5000, 2), .15, dtype=np.float32))
        dry = audio_asset("dry", np.full((1000, 1), .2, dtype=np.float32))
        score = store("score", b"synthetic score")
        model = store("singer", b"synthetic fixture singer")
        sources = {"score": score, "original": original, "vocal": dry, "backing": backing}
        events = [{"id": "event-1", "start": 1.1, "end": 1.4, "spanish": "sol", "english": "sun",
                   "pitch_candidate": 60, "pitch_status": "unreviewed", "lane": "male", "phrase_id": "one"},
                  {"id": "event-2", "start": 3.1, "end": 3.4, "spanish": "mar", "english": "sea",
                   "pitch_candidate": 62, "pitch_status": "unreviewed", "lane": "male", "phrase_id": "two"}]
        full = {"schema": "perform.song-session.v1", "session_id": "whole-fixture", "title": "Fixture",
                "source_status": "synthetic", "passage": {"start": 0., "end": 5.},
                "sources": sources, "events": events}
        self.full = json_asset("whole-session", full)
        self.passages = []
        for number, event in enumerate(events, 1):
            session = {"schema": "perform.song-session.v1", "session_id": f"passage-{number}",
                       "title": f"Synthetic passage {number}", "source_status": "synthetic",
                       "passage": {"start": float(number * 2 - 1), "end": float(number * 2)},
                       "sources": sources, "events": [event]}
            session_path = self.root / f"session-{number}.json"
            session_path.write_text(json.dumps(session) + "\n", encoding="utf-8")
            candidate_path = self.root / f"candidate-{number}.json"
            candidate_path.write_text(json.dumps(new_candidate(session)) + "\n", encoding="utf-8")
            mix_job = {"schema": "perform.mix-job.v1", "job_id": f"mix-{number}",
                       "session_id": session["session_id"],
                       "candidate_sha256": hashlib.sha256(candidate_path.read_bytes()).hexdigest(),
                       "backing_sha256": backing["sha256"], "language": "en",
                       "selection_state": "unselected-audition", "vocal_gain": 1., "dry_vocal": dry,
                       "engine": {"engine_id": "fixture-engine", "voice_kind": "synthetic", "model": model}}
            mix_path = self.root / f"mix-job-{number}.json"
            mix_path.write_text(json.dumps(mix_job) + "\n", encoding="utf-8")
            mix_passage(session_path, candidate_path, mix_path, self.cache, self.root / f"mix-{number}")
            receipt_path = self.root / f"mix-{number}" / f"mix-{number}-receipt.json"
            self.passages.append({"session": store(f"session-{number}", session_path.read_bytes()),
                                  "candidate": store(f"candidate-{number}", candidate_path.read_bytes()),
                                  "mix_job": store(f"mix-job-{number}", mix_path.read_bytes()),
                                  "mix_receipt": store(f"mix-receipt-{number}", receipt_path.read_bytes())})
        self.job = {"schema": "perform.song-assembly-job.v1", "job_id": "whole-en",
                    "selection_state": "unselected-audition", "language": "en",
                    "song_session": self.full, "backing_sha256": backing["sha256"], "passages": self.passages}
        self.job_path = self.root / "assembly-job.json"
        self.job_path.write_text(json.dumps(self.job) + "\n", encoding="utf-8")
        store("assembly-job", self.job_path.read_bytes())

    def tearDown(self):
        self.temp.cleanup()

    def test_exact_source_coverage_and_full_clock_mix(self):
        receipt = assemble_song(self.job_path, self.cache, self.root / "assembled")
        audio, rate = sf.read(self.root / "assembled/whole-en-mix.wav", dtype="float32")
        self.assertEqual((rate, audio.shape), (1000, (5000, 2)))
        self.assertAlmostEqual(float(audio[100, 0]), .1, places=4)
        self.assertAlmostEqual(float(audio[1100, 0]), .3, places=4)
        self.assertAlmostEqual(float(audio[3100, 0]), .3, places=4)
        self.assertEqual(receipt["source_event_count"], 2)
        self.assertEqual(receipt["source_phrase_id_differences"], [])
        self.assertEqual(receipt["output"]["sha256"],
                         hashlib.sha256((self.root / "assembled/whole-en-mix.wav").read_bytes()).hexdigest())
        with self.assertRaises(SessionError):
            assemble_song(self.job_path, self.cache, self.root / "assembled")

    def test_missing_source_event_and_tampered_receipt_fail_before_output(self):
        partial = json.loads(json.dumps(self.job))
        partial["passages"] = partial["passages"][:1]
        self.job_path.write_text(json.dumps(partial), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "uncovered"):
            assemble_song(self.job_path, self.cache, self.root / "partial")
        self.assertFalse((self.root / "partial/whole-en-mix.wav").exists())
        damaged = json.loads(json.dumps(self.job))
        damaged["passages"][1]["mix_receipt"] = damaged["passages"][0]["mix_receipt"]
        self.job_path.write_text(json.dumps(damaged), encoding="utf-8")
        with self.assertRaisesRegex(SessionError, "receipt"):
            assemble_song(self.job_path, self.cache, self.root / "damaged")
        self.assertFalse((self.root / "damaged/whole-en-mix.wav").exists())

    def test_workbench_plays_only_cached_matching_audition(self):
        assemble_song(self.job_path, self.cache, self.root / "assembled")
        receipt_path = self.root / "assembled/whole-en-receipt.json"
        session_path = verify_asset(self.cache, self.full)
        workbench = Workbench(session_path, self.root / "review-candidate.json", self.cache,
                              audition_receipt_path=receipt_path)
        self.assertEqual(workbench.audition["source_event_count"], 2)
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            with urlopen(base + "/api/state") as response:
                self.assertEqual(json.load(response)["audition"]["job_id"], "whole-en")
            with urlopen(Request(base + "/media/audition", headers={"Range": "bytes=0-3"})) as response:
                self.assertEqual(response.status, 206)
                self.assertEqual(response.read(), b"RIFF")
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        changed = json.loads(receipt_path.read_text(encoding="utf-8"))
        changed["backing"]["sha256"] = "0" * 64
        bad_path = self.root / "wrong-backing-receipt.json"
        bad_path.write_text(json.dumps(changed), encoding="utf-8")
        data = bad_path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        target = self.cache / "objects" / "sha256" / digest[:2] / digest
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        with self.assertRaisesRegex(SessionError, "backing"):
            Workbench(session_path, self.root / "review-candidate.json", self.cache,
                      audition_receipt_path=bad_path)
