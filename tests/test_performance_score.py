"""Synthetic split/merge proof for the renderer score interchange."""

import hashlib
import json
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError
from urllib.request import Request, urlopen

import yaml

from perform.performance_score import apply_score_candidate, export_ustx, import_ustx, relationship_summary
from perform.server import Workbench, make_handler
from perform.session import SessionError


class PerformanceScoreTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        project = {
            "ustx_version": "0.9", "tempos": [{"position": 0, "bpm": 120}],
            "tracks": [{"track_name": "fixture"}],
            "voice_parts": [{"track_no": 0, "position": 0, "notes": [
                {"position": 0, "duration": 509, "tone": 55, "lyric": "sun"},
                {"position": 509, "duration": 163, "tone": 57, "lyric": "ray"},
                {"position": 672, "duration": 288, "tone": 57, "lyric": "+"},
            ]}],
        }
        self.source = self.root / "source.ustx"
        self.source.write_text(yaml.safe_dump(project), encoding="utf-8")
        digest = hashlib.sha256(self.source.read_bytes()).hexdigest()
        asset = {"logical_id": "fixture-ustx", "cache_uri": f"cache://sha256/{digest}",
                 "sha256": digest, "bytes": self.source.stat().st_size}
        self.session = {
            "schema": "perform.song-session.v1", "session_id": "fixture", "title": "Fixture",
            "source_status": "synthetic", "passage": {"start": 2.0, "end": 3.0},
            "sources": {"score": asset, "original": asset, "vocal": asset,
                        "backing": asset, "english_underlay": asset},
            "events": [
                {"id": "s1", "start": 2.0, "end": 2.5, "spanish": "sol", "pitch_candidate": 67,
                 "pitch_status": "draft", "lane": "male"},
                {"id": "s2", "start": 2.5, "end": 2.53, "spanish": "de", "pitch_candidate": 67,
                 "pitch_status": "draft", "lane": "male"},
                {"id": "s3", "start": 2.53, "end": 3.0, "spanish": "oro", "pitch_candidate": 69,
                 "pitch_status": "draft", "lane": "male"},
            ],
        }

    def tearDown(self):
        self.temp.cleanup()

    def test_import_links_merge_and_split_without_changing_source(self):
        source_bytes = self.source.read_bytes()
        score = import_ustx(self.session, "english_underlay", self.source, "en")
        summary = relationship_summary(self.session, score)
        self.assertEqual((summary["performance_notes"], summary["source_events"]), (3, 3))
        self.assertEqual(summary["merged_notes"], ["fixture-en-n0001"])
        self.assertEqual(summary["split_source_events"], ["s3"])
        self.assertEqual(summary["unmapped_source_events"], [])
        self.assertEqual(score["notes"][0]["source_event_ids"], ["s1", "s2"])
        self.assertEqual(self.source.read_bytes(), source_bytes)
        output = self.root / "export.ustx"
        export_ustx(self.session, score, output)
        transferred = yaml.safe_load(output.read_text(encoding="utf-8"))
        self.assertEqual(transferred["tracks"][0]["singer"], "")
        self.assertEqual([n["lyric"] for n in transferred["voice_parts"][0]["notes"]],
                         ["sun", "ray", "+"])
        self.assertEqual([n["tone"] for n in transferred["voice_parts"][0]["notes"]], [55, 57, 57])
        with self.assertRaises(SessionError):
            export_ustx(self.session, score, output)

    def test_rejects_changed_ustx_and_missing_source_mapping(self):
        changed = self.root / "changed.ustx"
        changed.write_bytes(self.source.read_bytes() + b"\n")
        with self.assertRaises(SessionError):
            import_ustx(self.session, "english_underlay", changed, "en")
        score = import_ustx(self.session, "english_underlay", self.source, "en")
        score["notes"][0]["source_event_ids"] = ["s1"]
        score["unmapped_source_event_ids"] = ["s2"]
        with self.assertRaises(SessionError):
            export_ustx(self.session, score, self.root / "incomplete.ustx")

    def test_browser_candidate_edits_performance_note_without_changing_import(self):
        score = import_ustx(self.session, "english_underlay", self.source, "en")
        score_path = self.root / "score.json"
        score_path.write_text(json.dumps(score), encoding="utf-8")
        session_path = self.root / "session.json"
        session_path.write_text(json.dumps(self.session), encoding="utf-8")
        cache = self.root / "cache"
        for path in (self.source, score_path):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            target = cache / "objects" / "sha256" / digest[:2] / digest
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(path.read_bytes())
        source_bytes, score_bytes = self.source.read_bytes(), score_path.read_bytes()
        workbench = Workbench(session_path, self.root / "event-candidate.json", cache,
                              score_path, self.root / "score-candidate.json")
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            with urlopen(base + "/api/state") as response:
                self.assertEqual(json.load(response)["performance_score"]["notes"][0]["id"], "fixture-en-n0001")
            body = json.dumps({"note_id": "fixture-en-n0001",
                               "changes": {"pitch": 54, "review_note": "check octave"}}).encode()
            with urlopen(Request(base + "/api/score-edit", data=body,
                                 headers={"Content-Type": "application/json", "Origin": base})) as response:
                updated = json.load(response)
            with self.assertRaises(HTTPError) as denied:
                urlopen(Request(base + "/api/score-edit", data=body,
                                headers={"Content-Type": "application/json", "Origin": "https://example.invalid"}))
            self.assertEqual(denied.exception.code, 400)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        effective = apply_score_candidate(self.session, score, updated,
                                          hashlib.sha256(score_bytes).hexdigest())
        self.assertEqual(effective["notes"][0]["pitch"], 54)
        self.assertEqual(effective["notes"][0]["source_event_ids"], ["s1", "s2"])
        self.assertEqual((self.source.read_bytes(), score_path.read_bytes()), (source_bytes, score_bytes))
        output = self.root / "candidate-transfer.ustx"
        export_ustx(self.session, effective, output)
        self.assertEqual(yaml.safe_load(output.read_text())['voice_parts'][0]['notes'][0]['tone'], 54)
        with self.assertRaises(SessionError):
            workbench.edit_score({"note_id": "fixture-en-n0001", "changes": {"source_event_ids": ["s3"]}})


if __name__ == "__main__":
    unittest.main()
