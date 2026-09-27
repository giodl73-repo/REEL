"""Conservative event-level screens; no screen approves a score or performance."""

from __future__ import annotations

import hashlib
import json
from typing import Any


def analyze(session: dict[str, Any]) -> dict[str, Any]:
    events = session["events"]
    findings = []
    seen_phrases: set[str] = set()
    seen_occurrences: set[tuple[str, int]] = set()

    def add(event_id: str, code: str, detail: str, value: float | None = None):
        finding = {"id": f"{event_id}/{code}", "event_id": event_id,
                   "code": code, "detail": detail, "status": "review-open"}
        if value is not None:
            finding["measured_seconds"] = round(value, 3)
        findings.append(finding)

    for index, event in enumerate(events):
        event_id = event["id"]
        phrase, occurrence = event.get("phrase_id"), event.get("occurrence")
        if isinstance(phrase, str) and isinstance(occurrence, int):
            key = (phrase, occurrence)
            if key not in seen_occurrences and phrase in seen_phrases:
                add(event_id, "repeat_occurrence_review",
                    f"Phrase {phrase} appears again as occurrence {occurrence}; verify repeated words and score form.")
            seen_occurrences.add(key)
            seen_phrases.add(phrase)
        duration = event["end"] - event["start"]
        if duration < 0.09:
            add(event_id, "short_source_slot", "Source slot is under 90 ms; inspect against vocal and original before changing it.", duration)
        if event.get("english") not in (None, "", "+") and duration < 0.16:
            add(event_id, "english_word_fit", "Working English word begins in a slot under 160 ms; inspect its full phone span.", duration)
        if event.get("pitch_candidate") is None or "withheld" in event["pitch_status"].lower() or "unapproved" in event["pitch_status"].lower():
            add(event_id, "pitch_unapproved", "Displayed pitch is absent or provisional; compare with the recording and composer score.")
        score_pitch, vocal_pitch = event.get("pitch_candidate"), event.get("vocal_pitch_candidate")
        if score_pitch is not None and vocal_pitch is not None:
            difference = vocal_pitch - score_pitch
            chroma_distance = min(difference % 12, (-difference) % 12)
            if chroma_distance >= 2:
                add(event_id, "pitch_class_disagreement",
                    f"Written-score candidate {score_pitch} and isolated-vocal proposal {vocal_pitch} differ in pitch class; neither is selected.")
            elif chroma_distance == 0 and abs(difference) >= 12:
                add(event_id, "register_disagreement",
                    f"Written-score candidate {score_pitch} and isolated-vocal proposal {vocal_pitch} differ by {abs(difference)} semitones; review octave/register.")
        if event["lane"] == "unknown":
            add(event_id, "lane_unresolved", "Singer lane has not been verified for this event.")
        if index + 1 < len(events):
            following = events[index + 1]
            if event["lane"] != "unknown" and following["lane"] != "unknown" and event["lane"] != following["lane"]:
                add(event_id, "lane_change_review",
                    f"Singer lane changes from {event['lane']} to {following['lane']} at {following['id']}; check the recorded handoff.")
            gap = following["start"] - event["end"]
            if gap > 0.35:
                add(event_id, "gap_review", f"Gap before {following['id']} may be breath, rest, or alignment error.", gap)
            elif gap < -0.05:
                add(event_id, "overlap_review", f"Source span overlaps {following['id']}; inspect voice/ornament evidence.", -gap)

    raw = json.dumps(session, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    counts: dict[str, int] = {}
    for finding in findings:
        counts[finding["code"]] = counts.get(finding["code"], 0) + 1
    return {"schema": "perform.review-events.v1", "session_id": session["session_id"],
            "session_content_sha256": hashlib.sha256(raw).hexdigest(),
            "rules": {"short_source_slot_seconds": 0.09, "english_word_fit_seconds": 0.16,
                      "gap_review_seconds": 0.35, "overlap_review_seconds": 0.05,
                      "pitch_class_disagreement_semitones": 2},
            "summary": counts, "findings": findings,
            "claim_boundary": "Candidate screens only. Acoustics, composer score, singer roles, and listening decisions remain separate."}
