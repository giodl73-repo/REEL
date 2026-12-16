# PROSE membership and acceptance

This host-owned record points to the [project entry point](../prose/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/prose`, run `pwsh -NoProfile -File tools/check-prose-proof.ps1` on the retained summaries. | Work 0048 passes the 60-point gate under PROSE v1.8. | The proof checked the score caps and arithmetic and confirmed Work 0048 at 89.9 with PASS. |
| One failure and recovery | Compare Work 0042, then change the expected Work 0048 disposition to ADVISORY in a scratch fixture and rerun with `-Fixture`. Rerun the original. | Work 0042 remains advisory. The incorrect expectation fails and the retained fixture passes again. | The proof confirmed Work 0042 at 47.6 with ADVISORY, refused the altered expectation, and passed both retained cases again. |

Tested revision: REEL `def13feb881b47d065ba43795822f2f7775aae39`.
Reviewer and review date: Automated PowerShell fixture replay, December 16, 2026 UTC.
Decision and open evidence: The proof verifies the retained review records and their score mechanics. Literary judgment remains with the project panel.
