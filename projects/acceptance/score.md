# SCORE membership and acceptance

This host-owned record points to the [project entry point](../score/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/score`, run `pwsh -NoProfile -File tests/check-proof.ps1` and inspect the canonical Bach panel. | The complete panel passes with all five dimensions, the aggregate, and a structured gate. | The checker exited zero. The record reports a weighted sum of 92.91 and a displayed aggregate of 93.0. |
| One failure and recovery | Inspect the rejected incomplete fixture, then rerun `pwsh -NoProfile -File tools/check-score-summary.ps1 works/0001-bach-crab-canon/panel/SUMMARY.md`. | The missing Economy dimension is diagnosed and the complete panel is accepted on retry. | The incomplete fixture exited 2 with `missing weighted dimension: Economy`. The canonical panel passed again. |

Tested revision: REEL `def13feb881b47d065ba43795822f2f7775aae39`.
Reviewer and review date: Automated PowerShell fixture replay, December 16, 2026 UTC.
Decision and open evidence: The proof verifies the structure and completeness of the retained panel. It preserves the panel's reported aggregate and scoring judgment.
