"""Generate a small, public-domain synthetic PERFORM song in a chosen folder."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import shutil
import sys
import wave
from array import array
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from perform.analysis import analyze  # noqa: E402
from perform.musicxml import read_score  # noqa: E402
from perform.session import new_candidate, validate_session, verify_asset  # noqa: E402

RATE = 16000
DURATION = 4.0
EVENTS = [
    ("n1", .50, .90, "sol", "sun", 60, 60, "male", "phrase-a", 1),
    ("n2", .90, .97, "y", "and", 62, 62, "male", "phrase-a", 1),
    ("n3", 1.10, 1.50, "mar", "sea", 64, 64, "male", "phrase-a", 1),
    ("n4", 2.10, 2.50, "sol", "sun", 67, 67, "female", "phrase-a", 2),
    ("n5", 2.50, 2.90, "mar", "sea", 66, 69, "female", "phrase-a", 2),
]


def write(path: Path, value: dict) -> None:
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def stored(cache: Path, source: Path, name: str) -> dict:
    data = source.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    target = cache / "objects/sha256" / digest[:2] / digest
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists():
        shutil.copyfile(source, target)
    if target.read_bytes() != data:
        raise ValueError("synthetic cache object mismatch")
    return {"logical_id": f"synthetic-two-lane-{name}",
            "sha256": digest, "bytes": len(data),
            "cache_uri": f"cache://sha256/{digest}"}


def wav(path: Path, samples: list[float]) -> None:
    pcm = array("h", (round(max(-1, min(1, value)) * 26000) for value in samples))
    with wave.open(str(path), "wb") as output:
        output.setnchannels(1)
        output.setsampwidth(2)
        output.setframerate(RATE)
        output.writeframes(pcm.tobytes())


def audio(out: Path) -> None:
    backing = [0.06 * math.sin(2 * math.pi * 110 * i / RATE) for i in range(round(DURATION * RATE))]
    vocal = [0.0] * len(backing)
    for _, start, end, _, _, _, truth, _, _, _ in EVENTS:
        first, last = round(start * RATE), round(end * RATE)
        frequency = 440 * 2 ** ((truth - 69) / 12)
        for sample in range(first, last):
            local = (sample - first) / RATE
            duration = end - start
            envelope = min(1.0, local / .015, (duration - local) / .015)
            vocal[sample] += .30 * max(0.0, envelope) * math.sin(2 * math.pi * frequency * local)
    wav(out / "backing.wav", backing)
    wav(out / "vocal.wav", vocal)
    wav(out / "original.wav", [a + b for a, b in zip(backing, vocal)])


def musicxml(out: Path) -> None:
    pitches = [("C", 4, 0), ("D", 4, 0), ("E", 4, 0), ("G", 4, 0), ("F", 4, 1)]
    notes = []
    for event, (step, octave, alter) in zip(EVENTS, pitches):
        notes.append(f"<note><pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch>"
                     f"<duration>4</duration><lyric><text>{event[3]}</text></lyric></note>")
    xml = ('<?xml version="1.0" encoding="utf-8"?>'
           '<score-partwise version="4.0"><work><work-title>Synthetic Two-Lane</work-title></work>'
           '<part-list><score-part id="P1"><part-name>Guide</part-name></score-part></part-list>'
           '<part id="P1"><measure number="1"><attributes><divisions>4</divisions>'
           '<time><beats>4</beats><beat-type>4</beat-type></time></attributes>'
           + "".join(notes[:3]) + '<note><rest/><duration>4</duration></note></measure>'
           '<measure number="2">' + "".join(notes[3:]) + '</measure></part></score-partwise>')
    (out / "score.musicxml").write_text(xml, encoding="utf-8")


def build(out: Path) -> dict:
    out.mkdir(parents=True, exist_ok=True)
    cache = out / "cache"
    audio(out)
    musicxml(out)
    sources = {name: stored(cache, out / filename, name) for name, filename in
               (("score", "score.musicxml"), ("written_musicxml", "score.musicxml"),
                ("original", "original.wav"), ("vocal", "vocal.wav"),
                ("backing", "backing.wav"))}
    events = [{"id": event_id, "start": start, "end": end,
               "spanish": spanish, "english": english,
               "pitch_candidate": written, "vocal_pitch_candidate": truth,
               "pitch_status": "synthetic written proposal; one seeded wrong note",
               "lane": lane, "phrase_id": phrase, "occurrence": occurrence,
               "evidence": "Synthetic fixture with disclosed ground truth. No real singer."}
              for event_id, start, end, spanish, english, written, truth, lane, phrase, occurrence in EVENTS]
    session = {"schema": "perform.song-session.v1", "session_id": "synthetic-two-lane-v1",
               "title": "Synthetic two-lane song", "source_status": "synthetic fixture",
               "passage": {"start": 0.0, "end": DURATION,
                           "note": "Five note-like events; seeded error, short slot, repeat, and handoff"},
               "sources": sources, "events": events,
               "claim_boundary": "Generated tones and invented words only; no human voice or CAIMITOS material."}
    validate_session(session)
    read_score(verify_asset(cache, sources["written_musicxml"]), session)
    write(out / "session.json", session)
    write(out / "candidate.json", new_candidate(session))
    report = analyze(session)
    write(out / "review-events.json", report)
    truth = {"schema": "perform.synthetic-two-lane-truth.v1",
             "wrong_note": {"event_id": "n5", "written_midi": 66, "sounded_midi": 69},
             "short_slot": {"event_id": "n2", "duration_seconds": .07},
             "repeat": {"phrase_id": "phrase-a", "occurrences": [1, 2]},
             "handoff": {"from_event_id": "n3", "to_event_id": "n4",
                         "from_lane": "male", "to_lane": "female"},
             "audio_source": "deterministic sine waves; no human voice"}
    write(out / "truth.json", truth)
    return {"session": session, "review": report, "truth": truth, "cache": cache}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    result = build(args.out)
    print(json.dumps({"events": len(result["session"]["events"]),
                      "findings": len(result["review"]["findings"]),
                      "cache": str(result["cache"])}))


if __name__ == "__main__":
    main()
