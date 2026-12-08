"""Versioned song-session validation and candidate editing.

The imported session is immutable. A candidate contains only reviewed edits,
keyed by stable event ID. No edit changes the imported score or audio source.
"""

from __future__ import annotations

import hashlib
import json
import re
from pathlib import Path
from typing import Any

SCHEMA = "perform.song-session.v1"
CANDIDATE_SCHEMA = "perform.candidate.v1"
SHA = re.compile(r"^[0-9a-f]{64}$")
ID = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
EDIT_FIELDS = {"pitch", "start", "end", "lane", "english", "spanish", "note"}


class SessionError(ValueError):
    pass


def read_json(path: Path) -> dict[str, Any]:
    value = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise SessionError(f"expected JSON object: {path}")
    return value


def validate_session(session: dict[str, Any]) -> None:
    if session.get("schema") != SCHEMA:
        raise SessionError("unsupported song-session schema")
    for key in ("session_id", "title", "source_status"):
        if not isinstance(session.get(key), str) or not session[key].strip():
            raise SessionError(f"missing {key}")
    if not ID.fullmatch(session["session_id"]):
        raise SessionError("invalid session_id")
    passage = session.get("passage")
    if not isinstance(passage, dict) or not _time_pair(passage.get("start"), passage.get("end")):
        raise SessionError("invalid passage clock")
    sources = session.get("sources")
    if not isinstance(sources, dict) or not {"score", "original", "vocal", "backing"} <= sources.keys():
        raise SessionError("score, original, vocal, and backing sources required")
    for name, source in sources.items():
        if not isinstance(source, dict) or not isinstance(source.get("logical_id"), str):
            raise SessionError(f"invalid {name} identity")
        digest = source.get("sha256")
        if not isinstance(digest, str) or not SHA.fullmatch(digest):
            raise SessionError(f"invalid {name} hash")
        if source.get("cache_uri") != f"cache://sha256/{digest}":
            raise SessionError(f"invalid {name} cache URI")
        if not isinstance(source.get("bytes"), int) or source["bytes"] < 1:
            raise SessionError(f"invalid {name} byte count")
    events = session.get("events")
    if not isinstance(events, list) or not events:
        raise SessionError("events required")
    seen: set[str] = set()
    last_start = -1.0
    for event in events:
        if not isinstance(event, dict):
            raise SessionError("event must be an object")
        event_id = event.get("id")
        if not isinstance(event_id, str) or not ID.fullmatch(event_id) or event_id in seen:
            raise SessionError(f"duplicate or invalid event id: {event_id}")
        seen.add(event_id)
        start, end = event.get("start"), event.get("end")
        if not _time_pair(start, end) or start < passage["start"] or end > passage["end"]:
            raise SessionError(f"event {event_id} outside passage")
        if start < last_start:
            raise SessionError("events must be ordered by source onset")
        last_start = start
        if not isinstance(event.get("spanish"), str) or not event["spanish"]:
            raise SessionError(f"missing Spanish source syllable: {event_id}")
        if event.get("pitch_candidate") is not None and not _pitch(event["pitch_candidate"]):
            raise SessionError(f"invalid pitch candidate: {event_id}")
        if event.get("vocal_pitch_candidate") is not None and not _pitch(event["vocal_pitch_candidate"]):
            raise SessionError(f"invalid vocal pitch candidate: {event_id}")
        if event.get("lane") not in ("unknown", "male", "female", "chorus", "duet"):
            raise SessionError(f"invalid lane: {event_id}")
        if not isinstance(event.get("pitch_status"), str):
            raise SessionError(f"missing pitch status: {event_id}")


def _number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and abs(value) < 1e8


def _time_pair(start: Any, end: Any) -> bool:
    return _number(start) and _number(end) and 0 <= start < end


def _pitch(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and 0 <= value <= 127


def validate_candidate(session: dict[str, Any], candidate: dict[str, Any]) -> None:
    if candidate.get("schema") != CANDIDATE_SCHEMA or candidate.get("session_id") != session["session_id"]:
        raise SessionError("candidate/session mismatch")
    if candidate.get("source_sha256") != session["sources"]["score"]["sha256"]:
        raise SessionError("candidate score source changed")
    edits = candidate.get("edits")
    if not isinstance(edits, dict):
        raise SessionError("candidate edits must be an object")
    event_map = {event["id"]: event for event in session["events"]}
    for event_id, fields in edits.items():
        if event_id not in event_map or not isinstance(fields, dict) or not fields:
            raise SessionError(f"unknown or empty edit: {event_id}")
        if set(fields) - EDIT_FIELDS:
            raise SessionError(f"immutable source field edit: {event_id}")
        source = event_map[event_id]
        start = fields.get("start", source["start"])
        end = fields.get("end", source["end"])
        if not _time_pair(start, end) or start < session["passage"]["start"] or end > session["passage"]["end"]:
            raise SessionError(f"invalid edited clock: {event_id}")
        if "pitch" in fields and fields["pitch"] is not None and not _pitch(fields["pitch"]):
            raise SessionError(f"invalid edited pitch: {event_id}")
        if "lane" in fields and fields["lane"] not in ("unknown", "male", "female", "chorus", "duet"):
            raise SessionError(f"invalid edited lane: {event_id}")
        for key in ("english", "spanish", "note"):
            if key in fields and (not isinstance(fields[key], str) or len(fields[key]) > 500):
                raise SessionError(f"invalid {key}: {event_id}")


def new_candidate(session: dict[str, Any]) -> dict[str, Any]:
    return {"schema": CANDIDATE_SCHEMA, "session_id": session["session_id"],
            "source_sha256": session["sources"]["score"]["sha256"], "edits": {}}


def resolve_asset(cache_root: Path, source: dict[str, Any]) -> Path:
    digest = source["sha256"]
    path = cache_root / "objects" / "sha256" / digest[:2] / digest
    if not path.is_file() or path.stat().st_size != source["bytes"]:
        raise SessionError(f"missing or wrong-sized cache object: {source['logical_id']}")
    return path


def verify_asset(cache_root: Path, source: dict[str, Any]) -> Path:
    path = resolve_asset(cache_root, source)
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    if h.hexdigest() != source["sha256"]:
        raise SessionError(f"hash mismatch: {source['logical_id']}")
    return path
