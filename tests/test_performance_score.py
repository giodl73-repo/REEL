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
from perform.review_prompts import load_dry_audit_prompts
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

    def test_browser_boundary_edit_uses_rust_receipt_and_preserves_import(self):
        for event in self.session["events"]:
            event["phrase_id"] = "line-1"
            event["occurrence"] = 1
        score = import_ustx(self.session, "english_underlay", self.source, "en")
        score_path = self.root / "score.json"
        score_path.write_text(json.dumps(score), encoding="utf-8")
        session_path = self.root / "session.json"
        session_path.write_text(json.dumps(self.session), encoding="utf-8")
        cache = self.root / "cache"
        for path in (self.source, score_path):
            data = path.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            target = cache / "objects" / "sha256" / digest[:2] / digest
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        original_score = score_path.read_bytes()
        workbench = Workbench(session_path, self.root / "event-candidate.json", cache,
                              score_path, self.root / "score-candidate.json")
        server = ThreadingHTTPServer(("127.0.0.1", 0), make_handler(workbench))
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        base = f"http://127.0.0.1:{server.server_port}"
        try:
            body = json.dumps({"left_note_id": score["notes"][0]["id"], "delta_ms": 80}).encode()
            with urlopen(Request(base + "/api/score-boundary", data=body,
                                 headers={"Content-Type": "application/json", "Origin": base})) as response:
                result = json.load(response)
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        self.assertEqual(result["boundary"]["delta_ms"], 80)
        self.assertEqual(result["boundary"]["phrase_id"], "line-1")
        self.assertEqual(score_path.read_bytes(), original_score)
        saved = (self.root / "score-candidate.json").read_bytes()
        self.assertEqual(json.loads(saved), result["candidate"])
        self.assertEqual(result["receipt"]["sha256"], hashlib.sha256(
            (cache / "objects" / "sha256" / result["receipt"]["sha256"][:2] /
             result["receipt"]["sha256"]).read_bytes()).hexdigest())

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

    def test_cached_dry_audit_prompts_link_to_immutable_score(self):
        score = import_ustx(self.session, "english_underlay", self.source, "en")
        cache = self.root / "cache"
        def cached(path, logical_id):
            data = path.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            target = cache / "objects" / "sha256" / digest[:2] / digest
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            return {"logical_id": logical_id, "cache_uri": f"cache://sha256/{digest}",
                    "sha256": digest, "bytes": len(data)}
        score_path = self.root / "score.json"
        score_path.write_text(json.dumps(score), encoding="utf-8")
        score_asset = cached(score_path, "fixture-score")
        dummy = self.root / "dummy.bin"
        dummy.write_bytes(b"synthetic dry and model bytes")
        dummy_asset = cached(dummy, "fixture-dry")
        report = {"schema": "perform.dry-render-audit.v1", "selection_state": "unselected-audition",
                  "mix_job_sha256": "1" * 64, "session_sha256": "2" * 64,
                  "performance_score": score_asset, "dry_vocal": dummy_asset,
                  "engine": {"model": dummy_asset, "render_job": dummy_asset,
                             "render_receipt": dummy_asset},
                  "notes": [{"note_id": note["id"], "source_event_ids": note["source_event_ids"],
                             "lyric": note["lyric"], "start": note["start"], "end": note["end"],
                             "rms": .1, "prompts": ["short-word-onset-review"] if index == 1 else []}
                            for index, note in enumerate(score["notes"])]}
        report_path = self.root / "dry-audit.json"
        report_path.write_text(json.dumps(report), encoding="utf-8")
        cached(report_path, "fixture-audit")
        audition = {"passages": [{"mix_job": {"sha256": "1" * 64},
                                   "session": {"sha256": "2" * 64},
                                   "dry_vocal": dummy_asset}]}
        prompts = load_dry_audit_prompts([report_path], cache, score, audition)
        self.assertEqual([prompt["note_id"] for prompt in prompts], [score["notes"][1]["id"]])
        report_v2 = {**report, "schema": "perform.dry-render-audit.v2",
                     "notes": [{**row, "prompts": ["short-note-slot-review"] if index == 1 else []}
                               for index, row in enumerate(report["notes"])]}
        report_v2_path = self.root / "dry-audit-v2.json"
        report_v2_path.write_text(json.dumps(report_v2), encoding="utf-8")
        cached(report_v2_path, "fixture-audit-v2")
        prompts_v2 = load_dry_audit_prompts([report_v2_path], cache, score, audition)
        self.assertEqual([prompt["code"] for prompt in prompts_v2], ["short-note-slot-review"])
        report_v2["notes"][1]["prompts"] = ["short-word-onset-review"]
        report_v2_path.write_text(json.dumps(report_v2), encoding="utf-8")
        cached(report_v2_path, "fixture-audit-v2-invalid")
        with self.assertRaises(SessionError):
            load_dry_audit_prompts([report_v2_path], cache, score, audition)
        with self.assertRaises(SessionError):
            load_dry_audit_prompts([report_path, report_path], cache, score, audition)
        wrong_audition = {"passages": [{**audition["passages"][0], "dry_vocal": {"sha256": "3" * 64}}]}
        with self.assertRaises(SessionError):
            load_dry_audit_prompts([report_path], cache, score, wrong_audition)
        report["notes"][1]["source_event_ids"] = ["s1"]
        report_path.write_text(json.dumps(report), encoding="utf-8")
        cached(report_path, "changed-fixture-audit")
        with self.assertRaises(SessionError):
            load_dry_audit_prompts([report_path], cache, score, audition)


if __name__ == "__main__":
    unittest.main()
