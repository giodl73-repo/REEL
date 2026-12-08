"""End-to-end local contract checks with synthetic bytes only."""

import hashlib
import json
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from perform.analysis import analyze
from perform.musicxml import read_score
from perform.server import Workbench, make_handler
from perform.session import SessionError, validate_candidate, validate_session


class WorkbenchTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        cache = self.root / "cache"
        sources = {}
        for name in ("score", "original", "vocal", "backing"):
            data = (b"ID3" if name != "score" else b"{\"test\":true}") + name.encode() * 100
            digest = hashlib.sha256(data).hexdigest()
            path = cache / "objects" / "sha256" / digest[:2] / digest
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            sources[name] = {"logical_id": f"synthetic-{name}", "cache_uri": f"cache://sha256/{digest}",
                             "sha256": digest, "bytes": len(data)}
        self.session = {"schema": "perform.song-session.v1", "session_id": "synthetic-01", "title": "Fixture",
                        "source_status": "synthetic", "passage": {"start": 1.0, "end": 4.0},
                        "sources": sources,
                        "events": [{"id": "note-1", "start": 1.1, "end": 1.6, "spanish": "sol", "english": "sun",
                                    "pitch_candidate": 60, "vocal_pitch_candidate": 48, "pitch_status": "unapproved", "lane": "unknown"},
                                   {"id": "note-2", "start": 2.0, "end": 2.7, "spanish": "mar", "english": "sea",
                                    "pitch_candidate": None, "pitch_status": "withheld", "lane": "female"}]}
        self.session_path = self.root / "session.json"
        self.session_path.write_text(json.dumps(self.session), encoding="utf-8")
        self.candidate_path = self.root / "candidate.json"
        self.workbench = Workbench(self.session_path, self.candidate_path, cache)

    def tearDown(self):
        self.temp.cleanup()

    def test_candidate_never_changes_import_and_rejects_immutable_edit(self):
        before = self.session_path.read_bytes()
        result = self.workbench.edit({"event_id": "note-1", "field": "pitch", "value": 58})
        self.assertEqual(result["edits"]["note-1"]["pitch"], 58)
        self.assertEqual(self.session_path.read_bytes(), before)
        reopened = Workbench(self.session_path, self.candidate_path, self.root / "cache")
        self.assertEqual(reopened.candidate["edits"]["note-1"]["pitch"], 58)
        with self.assertRaises(SessionError):
            self.workbench.edit({"event_id": "note-1", "field": "id", "value": "renamed"})
        with self.assertRaises(SessionError):
            self.workbench.edit({"event_id": "note-2", "field": "end", "value": 4.5})
        self.assertEqual(self.session_path.read_bytes(), before)
        self.assertEqual(json.loads(self.candidate_path.read_text())["edits"], result["edits"])

    def test_rejects_source_hash_and_duplicate_identity(self):
        broken = json.loads(json.dumps(self.session))
        broken["events"][1]["id"] = "note-1"
        with self.assertRaises(SessionError):
            validate_session(broken)
        candidate = self.workbench.candidate.copy()
        candidate["source_sha256"] = "0" * 64
        with self.assertRaises(SessionError):
            validate_candidate(self.session, candidate)

    def test_analysis_keeps_unknowns_and_names_short_slots(self):
        report = analyze(self.session)
        self.assertEqual(report["summary"]["pitch_unapproved"], 2)
        self.assertEqual(report["summary"]["lane_unresolved"], 1)
        self.assertEqual(report["summary"]["gap_review"], 1)
        self.assertEqual(report["summary"]["register_disagreement"], 1)
        self.assertNotIn("wrong_note", report["summary"])

    def test_musicxml_maps_rest_and_lyric_identity(self):
        xml = self.root / "score.musicxml"
        xml.write_text('<score-partwise><part id="P1"><measure number="1"><attributes><divisions>8</divisions><time><beats>3</beats><beat-type>4</beat-type></time></attributes><note><rest/><duration>8</duration></note><note><unpitched/><duration>8</duration><lyric><text>sol</text></lyric></note><note><unpitched/><duration>8</duration><lyric><text>mar</text></lyric></note></measure></part></score-partwise>', encoding="utf-8")
        score = read_score(xml, self.session)
        self.assertEqual(score["mapped_session_events"], 2)
        self.assertTrue(score["measures"][0]["notes"][0]["rest"])
        self.assertEqual(score["measures"][0]["notes"][1]["event_id"], "note-1")
        xml.write_text(xml.read_text().replace("<text>mar</text>", "<text>wrong</text>"), encoding="utf-8")
        with self.assertRaises(SessionError):
            read_score(xml, self.session)

    def test_http_read_range_edit_and_cross_origin_rejection(self):
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(self.workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            with urlopen(base + "/api/state") as response:
                self.assertEqual(json.load(response)["session"]["events"][0]["id"], "note-1")
            with urlopen(Request(base + "/media/original", headers={"Range": "bytes=0-2"})) as response:
                self.assertEqual(response.status, 206)
                self.assertEqual(response.read(), b"ID3")
            body = json.dumps({"event_id": "note-1", "field": "english", "value": "sunlight"}).encode()
            with urlopen(Request(base + "/api/edit", data=body, headers={"Content-Type": "application/json", "Origin": base})) as response:
                self.assertEqual(json.load(response)["edits"]["note-1"]["english"], "sunlight")
            with self.assertRaises(HTTPError) as denied:
                urlopen(Request(base + "/api/edit", data=body, headers={"Content-Type": "application/json", "Origin": "https://example.invalid"}))
            self.assertEqual(denied.exception.code, 400)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)


if __name__ == "__main__":
    unittest.main()
