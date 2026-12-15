# PERFORM membership and acceptance

This host-owned record points to the [project entry point](../perform/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Generate the [synthetic two-lane fixture](../perform/fixtures/synthetic-two-lane-v1/README.md) in a temporary folder, then run the documented `python -m perform validate` against that session and its cache. | The generated score and audio evidence remain distinct, and the cache-backed session verifies. | Passed. The fixture contained five events and validated five sources. |
| Review the seeded mismatch | Compare `truth.json` and `review-events.json` from the generated artifact. | MIDI 66 in the score and MIDI 69 in the synthetic vocal produce a pitch discrepancy, while the short slot, repeat, and lane handoff remain reviewable. | The report showed six open findings, including `pitch_class_disagreement` for `n5` and `lane_change_review` for the transition to `n4`. Neither pitch was selected. |
| One failure and recovery | Run `cargo test --locked score::tests::source_bound_edit_exports_two_lanes_and_rejects_lost_phonetics` from `projects/perform`. | The source-bound edit fixture exports two lanes and rejects a variant that loses phonetics. | Passed the targeted native regression test. |

Tested revision: REEL `70a5a406662541ab4fbd0a2e5d28fab3a29fbae7`.
Reviewer and review date: Automated portfolio check, 2026-12-13.
Decision and open evidence: The fixture uses generated sine waves. It
demonstrates score and audio evidence separation. Listening quality
and human score approval remain project-owned checks.

## Cache integrity replay

On REEL `b7b650642a8b7f50ae3fdedaacd3d29e6e11fbd1`, the documented
fixture builder and session validator produced five events, verified five
sources, and left all six findings open for review.

In the disposable fixture output, locate the backing track in the cache
using the SHA-256 in the session source record for
`synthetic-two-lane-backing`. Save its bytes, flip the last byte in place,
and repeat the documented validation command. It exits nonzero and reports
`hash mismatch: synthetic-two-lane-backing`. Restore the saved bytes and
rerun validation. All five sources verify again. The SHA-256 of
`review-events.json` was identical before rejection and after recovery.
