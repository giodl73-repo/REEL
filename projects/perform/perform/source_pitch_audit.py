"""Conservative source-vocal F0 screen for an unselected performance score."""

from __future__ import annotations

import json
from pathlib import Path

from .mix import sha256
from .performance_score import validate_performance_score
from .session import SessionError, read_json, validate_session, verify_asset

SCHEMA = "perform.source-pitch-audit.v1"


def audit_source_pitch(session_path: Path, score_path: Path, cache_root: Path,
                       output_path: Path, source_key: str = "vocal") -> dict:
    """Report stable source/score pitch differences as listening prompts only."""
    try:
        import librosa
        import numpy as np
        import soundfile as sf
    except ImportError as exc:
        raise SessionError("source-pitch audit requires librosa, numpy and soundfile") from exc
    session, score = read_json(session_path), read_json(score_path)
    validate_session(session)
    validate_performance_score(session, score)
    for source in session["sources"].values():
        verify_asset(cache_root, source)
    score_asset = {"logical_id": score["score_id"], "sha256": sha256(score_path),
                   "bytes": score_path.stat().st_size}
    verify_asset(cache_root, score_asset)
    if source_key not in session["sources"] or source_key not in ("vocal",):
        raise SessionError("source-pitch audit requires the isolated vocal asset")
    source = session["sources"][source_key]
    path = verify_asset(cache_root, source)
    vocal, rate = sf.read(path, dtype="float32", always_2d=True)
    if not np.isfinite(vocal).all() or rate < 8000:
        raise SessionError("invalid isolated vocal signal")
    start, end = session["passage"]["start"], session["passage"]["end"]
    if len(vocal) >= round(end * rate) - 2:
        source_clock_origin = 0.0
    elif abs(len(vocal) / rate - (end - start)) <= .02:
        source_clock_origin = start
    else:
        raise SessionError("isolated vocal does not cover the session clock")
    mono = vocal.mean(axis=1, dtype=np.float64)
    windows = []
    for note in score["notes"]:
        duration = note["end"] - note["start"]
        margin = min(.04, duration * .2)
        first = round((note["start"] + margin - source_clock_origin) * rate)
        last = round((note["end"] - margin - source_clock_origin) * rate)
        if first < 0 or last > len(mono) or last <= first:
            raise SessionError(f"source pitch window outside vocal: {note['id']}")
        sample = mono[first:last]
        windows.append((note, note["start"] + margin, note["end"] - margin,
                        sample, float(np.sqrt(np.mean(sample * sample)))))
    reference = float(np.median([item[4] for item in windows if item[2] - item[1] >= .08]))
    if reference <= 0:
        raise SessionError("isolated vocal has no measurable note energy")
    energy_floor = max(.01, .12 * reference)
    events = {event["id"]: event for event in session["events"]}
    rows = []
    for note, window_start, window_end, sample, rms in windows:
        prior_values = {events[event_id].get("vocal_pitch_candidate") for event_id in note["source_event_ids"]}
        prior = next(iter(prior_values)) if len(prior_values) == 1 else None
        if not isinstance(prior, int) or isinstance(prior, bool):
            prior = None
        row = {"note_id": note["id"], "source_event_ids": note["source_event_ids"],
               "start": note["start"], "end": note["end"], "score_pitch_midi": note["pitch"],
               "window_start": round(window_start, 6), "window_end": round(window_end, 6),
               "source_rms": round(rms, 9), "prior_vocal_pitch_proposal_midi": prior,
               "source_vs_prior_proposal_semitones": None, "source_pitch_midi_yin": None,
               "source_pitch_20th_midi_yin": None, "source_pitch_80th_midi_yin": None,
               "score_minus_source_semitones": None, "status": ""}
        if window_end - window_start < .08:
            row["status"] = "short-window"
        elif rms < energy_floor:
            row["status"] = "low-energy"
        else:
            f0 = librosa.yin(sample.astype(np.float32), sr=rate, fmin=75,
                             fmax=1100, frame_length=2048, hop_length=256)
            midi = librosa.hz_to_midi(f0)
            low, median, high = (float(np.percentile(midi, 20)), float(np.median(midi)),
                                 float(np.percentile(midi, 80)))
            row.update({"source_pitch_midi_yin": round(median, 3),
                        "source_pitch_20th_midi_yin": round(low, 3),
                        "source_pitch_80th_midi_yin": round(high, 3),
                        "score_minus_source_semitones": round(note["pitch"] - median, 3)})
            if prior is not None:
                row["source_vs_prior_proposal_semitones"] = round(median - prior, 3)
            if high - low > 1.5:
                row["status"] = "unstable-f0"
            elif abs(note["pitch"] - median) >= 7:
                row["status"] = "register-disagreement-review"
            else:
                row["status"] = "screened"
        rows.append(row)
    counts = {status: sum(row["status"] == status for row in rows) for status in
              ("register-disagreement-review", "screened", "unstable-f0", "low-energy", "short-window")}
    comparable = [row for row in rows if row["status"] == "register-disagreement-review"
                  and row["source_vs_prior_proposal_semitones"] is not None]
    counts["flagged_with_prior_proposal"] = len(comparable)
    counts["flagged_within_two_semitones_of_prior"] = sum(
        abs(row["source_vs_prior_proposal_semitones"]) <= 2 for row in comparable)
    report = {"schema": SCHEMA, "session_id": session["session_id"],
              "language": score["language"], "selection_state": "machine-screen-only",
              "session_sha256": sha256(session_path),
              "performance_score": {**score_asset, "cache_uri": f"cache://sha256/{score_asset['sha256']}"},
              "source_vocal": source, "source_clock_origin": source_clock_origin,
              "sample_rate": rate, "frames": len(vocal),
              "method": "YIN median and 20th–80th MIDI percentiles on central note windows; stereo mean; no voicing confidence. Prior event pitch proposals may derive from the same isolated vocal and are not independent confirmation",
              "thresholds": {"minimum_window_seconds": .08, "source_energy_floor_rms": round(energy_floor, 9),
                             "maximum_stable_spread_semitones": 1.5,
                             "register_difference_semitones": 7},
              "summary": {"notes": len(rows), **counts}, "notes": rows,
              "claim_boundary": "Review prompts only. Separation leakage, harmony, ornaments, and octave errors can mislead YIN; no score note is corrected or approved."}
    output_path.parent.mkdir(parents=True, exist_ok=True)
    if output_path.exists():
        raise SessionError("refusing to overwrite an existing source-pitch audit")
    output_path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return report
