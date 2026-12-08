# Pulse 02: Inspect a synthetic song

## Product outcome

Generate a reproducible song-session fixture with actual audio, MusicXML,
known pitch truth, a short syllable, a repeat, and two singer lanes. Open it in
the same workbench as a private project song.

## Evidence

`fixtures/synthetic-two-lane-v1/build.py` generates five cache-backed source
assets, a session, edit candidate, review-event report, and truth ledger. A
test verifies that the sounded last note is A4 while the written proposal is
F♯4, the 70 ms slot exists, the repeated phrase has two occurrences, and the
lane changes male to female. The analysis emits review prompts for each case.
The loopback workbench loaded five events and two MusicXML measures. No human
voice or CAIMITOS data is used.

## Validation and next pulse

The targeted synthetic fixture and workbench tests passed on 2026-09-27.
Pulse 03 must demonstrate editing a separate candidate and inspecting all four
prompts in the UI, then record limitations. This pulse does not prove singer
quality or a corrected project score.
