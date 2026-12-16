# SCENE membership and acceptance

This host-owned record points to the [project entry point](../scene/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/scene`, run `pwsh -NoProfile -File tools/check-aspect-proof.ps1`. | The 60-point case passes the binding threshold. | The checker returned PASS at 60 points across the six ASPECT dimensions. |
| One failure and recovery | Compare the 59-point case and the 78-point coercion case. Change the 60-point expected verdict to ADVISORY in a scratch fixture, then rerun the retained fixture. | Both advisory cases keep their dispositions, and an altered threshold expectation is rejected. | The proof returned ADVISORY at 59 points and at 78 with confirmed coercion, rejected the altered expectation, and passed all three retained cases on replay. |

Tested revision: REEL `def13feb881b47d065ba43795822f2f7775aae39`.
Reviewer and review date: Automated PowerShell fixture replay, December 16, 2026 UTC.
Decision and open evidence: The check verifies the rubric fixture and gate calculation. Evidence review and persona judgment remain with the project panel.
