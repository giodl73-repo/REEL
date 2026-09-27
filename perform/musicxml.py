"""Read a monophonic MusicXML singer sheet without turning it into authority."""

from __future__ import annotations

from pathlib import Path
from xml.etree import ElementTree as ET

from .session import SessionError


def read_score(path: Path, session: dict) -> dict:
    root = ET.parse(path).getroot()
    part = root.find("part")
    if part is None:
        raise SessionError("MusicXML has no part")
    measures = []
    source_events = session["events"]
    lyric_index = 0
    divisions, beats, beat_type, fifths = 1, None, None, None
    tempo = None
    for measure_index, measure in enumerate(part.findall("measure"), 1):
        attrs = measure.find("attributes")
        if attrs is not None:
            divisions = int(attrs.findtext("divisions") or divisions)
            beats = int(attrs.findtext("time/beats") or beats or 0) or None
            beat_type = int(attrs.findtext("time/beat-type") or beat_type or 0) or None
            key_text = attrs.findtext("key/fifths")
            if key_text is not None:
                fifths = int(key_text)
        if divisions <= 0:
            raise SessionError("invalid MusicXML divisions")
        for sound in measure.findall("direction/sound"):
            if tempo is None and sound.get("tempo"):
                tempo = float(sound.get("tempo"))
        cursor = 0
        notes = []
        for note in measure.findall("note"):
            duration = int(note.findtext("duration") or 0)
            if duration <= 0:
                raise SessionError("MusicXML note duration missing")
            lyric = note.findtext("lyric/text")
            event_id = None
            if lyric is not None:
                if lyric_index < len(source_events):
                    event = source_events[lyric_index]
                    if lyric != event["spanish"]:
                        raise SessionError(f"MusicXML lyric order differs at {event['id']}: {lyric!r}")
                    event_id = event["id"]
                lyric_index += 1
            pitch = note.find("pitch")
            notes.append({"beat": round(cursor / divisions, 4), "duration_beats": round(duration / divisions, 4),
                          "rest": note.find("rest") is not None, "unpitched": note.find("unpitched") is not None,
                          "pitch": None if pitch is None else {"step": pitch.findtext("step"),
                                                                 "octave": pitch.findtext("octave"),
                                                                 "alter": pitch.findtext("alter")},
                          "lyric": lyric, "event_id": event_id})
            if note.find("chord") is None:
                cursor += duration
        measures.append({"number": measure.get("number") or str(measure_index),
                         "beats": beats, "beat_type": beat_type, "key_fifths": fifths,
                         "notes": notes})
    if lyric_index < len(source_events):
        raise SessionError("MusicXML does not cover all session event IDs")
    last_id = source_events[-1]["id"]
    last_measure = next((index for index, measure in enumerate(measures)
                         if any(note["event_id"] == last_id for note in measure["notes"])), None)
    if last_measure is None:
        raise SessionError("last session event missing from MusicXML")
    return {"schema": "perform.written-score-view.v1", "tempo_bpm": tempo,
            "lyric_notes_total": lyric_index, "mapped_session_events": len(source_events),
            "measures": measures[:last_measure + 1],
            "claim_boundary": "Imported MusicXML rhythm and unpitched noteheads; this view does not approve pitches, key, meter, or performance-score status."}
