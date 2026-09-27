"""Import a sung underlay as an editable, source-linked performance score.

USTX is an interchange file. This ledger preserves exact source-event links,
including English note merges and splits that a one-to-one edit map loses.
Neither the imported notes nor an exported USTX implies score approval.
"""

from __future__ import annotations

import hashlib
import math
import copy
from collections import Counter
from pathlib import Path
from typing import Any

from .session import ID, SessionError, read_json, validate_session, verify_asset

SCHEMA = "perform.performance-score.v1"
SCORE_CANDIDATE_SCHEMA = "perform.performance-score-candidate.v1"
TICKS_PER_QUARTER = 480
LANES = {"unknown", "male", "female", "chorus", "duet"}


def _yaml():
    try:
        import yaml
    except ImportError as exc:
        raise SessionError("USTX import/export requires PyYAML; install requirements-score.txt") from exc
    return yaml


def _sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _tempo_map(project: dict[str, Any]) -> list[tuple[int, float]]:
    tempos = project.get("tempos") or [{"position": 0, "bpm": project.get("bpm", 120)}]
    try:
        points = sorted((int(item["position"]), float(item["bpm"])) for item in tempos)
    except (KeyError, TypeError, ValueError) as exc:
        raise SessionError("invalid USTX tempo map") from exc
    if not points or points[0][0] != 0 or any(t < 0 or bpm <= 0 for t, bpm in points):
        raise SessionError("USTX tempo map must start at tick zero with positive BPM")
    if len({position for position, _ in points}) != len(points):
        raise SessionError("duplicate USTX tempo position")
    return points


def _seconds(tick: int, tempos: list[tuple[int, float]]) -> float:
    if tick < 0:
        raise SessionError("negative USTX note tick")
    total = 0.0
    for index, (position, bpm) in enumerate(tempos):
        next_position = tempos[index + 1][0] if index + 1 < len(tempos) else tick
        stop = min(tick, next_position)
        if stop > position:
            total += (stop - position) * 60 / (TICKS_PER_QUARTER * bpm)
        if tick <= next_position:
            break
    return total


def import_ustx(session: dict[str, Any], source_key: str, source_path: Path,
                language: str) -> dict[str, Any]:
    validate_session(session)
    if language not in ("es", "en"):
        raise SessionError("language must be es or en")
    if source_key not in session["sources"] or _sha(source_path) != session["sources"][source_key]["sha256"]:
        raise SessionError("USTX source is not the pinned session asset")
    project = _yaml().safe_load(source_path.read_text(encoding="utf-8"))
    if not isinstance(project, dict):
        raise SessionError("invalid USTX project")
    tempos = _tempo_map(project)
    tracks, parts = project.get("tracks"), project.get("voice_parts")
    if not isinstance(tracks, list) or not isinstance(parts, list) or not tracks or not parts:
        raise SessionError("USTX requires tracks and voice parts")
    raw_notes = []
    for part_index, part in enumerate(parts):
        track_no = part.get("track_no")
        if not isinstance(track_no, int) or not 0 <= track_no < len(tracks):
            raise SessionError("invalid USTX track index")
        for note_index, note in enumerate(part.get("notes", [])):
            try:
                start_tick = int(part.get("position", 0)) + int(note["position"])
                end_tick = start_tick + int(note["duration"])
                pitch, lyric = int(note["tone"]), note["lyric"]
            except (KeyError, TypeError, ValueError) as exc:
                raise SessionError("invalid USTX note") from exc
            if not 0 <= pitch <= 127 or end_tick <= start_tick or not isinstance(lyric, str) or not lyric:
                raise SessionError("invalid USTX pitch, duration, or lyric")
            start = session["passage"]["start"] + _seconds(start_tick, tempos)
            end = session["passage"]["start"] + _seconds(end_tick, tempos)
            if start < session["passage"]["start"] - .001 or end > session["passage"]["end"] + .001:
                raise SessionError("USTX note outside session passage")
            raw_notes.append({"start": round(start, 6), "end": round(end, 6), "pitch": pitch,
                              "lyric": lyric, "source_track": track_no,
                              "source_part": part_index, "source_note": note_index})
    if not raw_notes:
        raise SessionError("USTX has no notes")
    raw_notes.sort(key=lambda item: (item["start"], item["source_track"], item["source_part"], item["source_note"]))
    for index, note in enumerate(raw_notes, 1):
        note["id"] = f"{session['session_id']}-{language}-n{index:04d}"
        note["source_event_ids"] = []
        note["review_state"] = "unreviewed"
    unmapped = []
    for event in session["events"]:
        duration = event["end"] - event["start"]
        overlaps = [(max(0.0, min(event["end"], note["end"]) - max(event["start"], note["start"])), note)
                    for note in raw_notes]
        eligible = [note for overlap, note in overlaps if overlap > max(.003, duration * .25)]
        if not eligible:
            unmapped.append(event["id"])
        for note in eligible:
            note["source_event_ids"].append(event["id"])
    source_map = {event["id"]: event for event in session["events"]}
    for note in raw_notes:
        lanes = {source_map[event_id]["lane"] for event_id in note["source_event_ids"]}
        note["lane"] = lanes.pop() if len(lanes) == 1 else "unknown"
    score = {
        "schema": SCHEMA, "score_id": f"{session['session_id']}-{language}-import-01",
        "session_id": session["session_id"], "source_score_sha256": session["sources"]["score"]["sha256"],
        "import_source": session["sources"][source_key], "language": language,
        "selection_state": "unselected-draft", "passage": session["passage"],
        "pitch_claim": "Imported USTX tones are unapproved performance proposals",
        "notes": raw_notes, "unmapped_source_event_ids": unmapped,
    }
    validate_performance_score(session, score)
    return score


def validate_performance_score(session: dict[str, Any], score: dict[str, Any]) -> None:
    validate_session(session)
    if (score.get("schema") != SCHEMA or score.get("session_id") != session["session_id"]
            or score.get("source_score_sha256") != session["sources"]["score"]["sha256"]
            or score.get("selection_state") != "unselected-draft"
            or score.get("language") not in ("es", "en")):
        raise SessionError("performance score/session mismatch")
    if score.get("import_source") not in session["sources"].values() or score.get("passage") != session["passage"]:
        raise SessionError("performance score import source or passage changed")
    if not isinstance(score.get("score_id"), str) or not ID.fullmatch(score["score_id"]):
        raise SessionError("invalid performance score ID")
    notes = score.get("notes")
    if not isinstance(notes, list) or not notes:
        raise SessionError("performance score notes required")
    source_ids = {event["id"] for event in session["events"]}
    seen = set()
    last_start = -1.0
    coverage = Counter()
    for note in notes:
        note_id = note.get("id")
        if not isinstance(note_id, str) or not ID.fullmatch(note_id) or note_id in seen:
            raise SessionError("invalid or duplicate performance note ID")
        seen.add(note_id)
        start, end, pitch = note.get("start"), note.get("end"), note.get("pitch")
        if (not isinstance(start, (float, int)) or not isinstance(end, (float, int))
                or isinstance(start, bool) or isinstance(end, bool)
                or not math.isfinite(start) or not math.isfinite(end)
                or start < session["passage"]["start"] - .001
                or end > session["passage"]["end"] + .001 or end <= start or start < last_start):
            raise SessionError(f"invalid performance note clock: {note_id}")
        last_start = start
        if not isinstance(pitch, int) or isinstance(pitch, bool) or not 0 <= pitch <= 127:
            raise SessionError(f"invalid performance pitch: {note_id}")
        if not isinstance(note.get("lyric"), str) or not note["lyric"]:
            raise SessionError(f"missing performance lyric: {note_id}")
        if note.get("lane") not in LANES or note.get("review_state") not in ("unreviewed", "candidate"):
            raise SessionError(f"invalid performance lane/review state: {note_id}")
        links = note.get("source_event_ids")
        if (not isinstance(links, list) or any(not isinstance(link, str) for link in links)
                or len(set(links)) != len(links) or set(links) - source_ids):
            raise SessionError(f"invalid source-event links: {note_id}")
        coverage.update(links)
    declared = score.get("unmapped_source_event_ids")
    if (not isinstance(declared, list) or len(set(declared)) != len(declared)
            or set(declared) != source_ids - coverage.keys()):
        raise SessionError("unmapped source-event ledger does not match score links")


def relationship_summary(session: dict[str, Any], score: dict[str, Any]) -> dict[str, Any]:
    validate_performance_score(session, score)
    counts = Counter(event_id for note in score["notes"] for event_id in note["source_event_ids"])
    return {"performance_notes": len(score["notes"]), "source_events": len(session["events"]),
            "merged_notes": [note["id"] for note in score["notes"] if len(note["source_event_ids"]) > 1],
            "split_source_events": [event_id for event_id, count in counts.items() if count > 1],
            "unmapped_source_events": score["unmapped_source_event_ids"],
            "unlinked_notes": [note["id"] for note in score["notes"] if not note["source_event_ids"]],
            "unknown_lanes": sum(note["lane"] == "unknown" for note in score["notes"]),
            "unreviewed_notes": sum(note["review_state"] == "unreviewed" for note in score["notes"])}


def new_score_candidate(score: dict[str, Any], score_sha256: str) -> dict[str, Any]:
    return {"schema": SCORE_CANDIDATE_SCHEMA, "score_id": score["score_id"],
            "score_sha256": score_sha256, "edits": {}}


def apply_score_candidate(session: dict[str, Any], score: dict[str, Any],
                          candidate: dict[str, Any], score_sha256: str) -> dict[str, Any]:
    validate_performance_score(session, score)
    if (candidate.get("schema") != SCORE_CANDIDATE_SCHEMA
            or candidate.get("score_id") != score["score_id"]
            or candidate.get("score_sha256") != score_sha256
            or not isinstance(candidate.get("edits"), dict)):
        raise SessionError("performance score candidate/import mismatch")
    allowed = {"pitch", "start", "end", "lyric", "lane", "review_note", "phonetic_hint"}
    effective = copy.deepcopy(score)
    by_id = {note["id"]: note for note in effective["notes"]}
    for note_id, fields in candidate["edits"].items():
        if note_id not in by_id or not isinstance(fields, dict) or not fields or set(fields) - allowed:
            raise SessionError(f"invalid performance score edit: {note_id}")
        note = by_id[note_id]
        for field, value in fields.items():
            if field in ("start", "end"):
                if not isinstance(value, (int, float)) or isinstance(value, bool) or not math.isfinite(value):
                    raise SessionError(f"invalid {field} edit: {note_id}")
            elif field == "pitch":
                if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value <= 127:
                    raise SessionError(f"invalid pitch edit: {note_id}")
            elif field == "lane":
                if value not in LANES:
                    raise SessionError(f"invalid lane edit: {note_id}")
            elif not isinstance(value, str) or len(value) > 500 or (field == "lyric" and not value):
                raise SessionError(f"invalid {field} edit: {note_id}")
            note[field] = value
        note["review_state"] = "candidate"
    effective["notes"].sort(key=lambda note: (note["start"], note["id"]))
    validate_performance_score(session, effective)
    return effective


def export_ustx(session: dict[str, Any], score: dict[str, Any], path: Path) -> None:
    """Write a singer-free OpenUtau draft at 120 BPM for manual engine selection."""
    validate_performance_score(session, score)
    if score["unmapped_source_event_ids"]:
        raise SessionError("resolve unmapped source events before USTX export")
    lanes = list(dict.fromkeys(note["lane"] for note in score["notes"]))
    tracks = [{"singer": "", "phonemizer": "", "renderer_settings": {"renderer": "DIFFSINGER"},
               "track_name": f"{lane} · {score['language']} · unselected", "mute": False, "solo": False,
               "volume": 0, "pan": 0} for lane in lanes]
    parts = []
    for lane_index, lane in enumerate(lanes):
        notes = []
        last_end = -1
        for note in (item for item in score["notes"] if item["lane"] == lane):
            start = round((note["start"] - session["passage"]["start"]) * 960)
            end = round((note["end"] - session["passage"]["start"]) * 960)
            if start < last_end or end <= start:
                raise SessionError(f"overlapping or sub-tick notes in lane {lane}")
            last_end = end
            notes.append({"position": start, "duration": end - start,
                          "tone": note["pitch"], "lyric": note["lyric"],
                          "pitch": {"data": [{"x": -40, "y": 0, "shape": "io"},
                                             {"x": 40, "y": 0, "shape": "io"}], "snap_first": True},
                          "vibrato": {"length": 0}, "phoneme_expressions": [],
                          "phoneme_overrides": []})
        parts.append({"duration": max(round((session["passage"]["end"] - session["passage"]["start"]) * 960), last_end),
                      "name": f"{score['language']} {lane} draft", "track_no": lane_index,
                      "position": 0, "notes": notes})
    project = {"name": f"{session['title']} · {score['language']} unselected draft",
               "comment": "PERFORM source-linked draft; pitches, roles, words, and singer unapproved",
               "ustx_version": "0.9", "bpm": 120, "beat_per_bar": 4, "beat_unit": 4,
               "time_signatures": [{"bar_position": 0, "beat_per_bar": 4, "beat_unit": 4}],
               "tempos": [{"position": 0, "bpm": 120}], "tracks": tracks, "voice_parts": parts}
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        raise SessionError("refusing to overwrite a USTX export")
    path.write_text(_yaml().safe_dump(project, allow_unicode=True, sort_keys=False), encoding="utf-8")
