# REEL assembly workbench acceptance

## Promise and scope

Inspect the public synthetic scene graph and distinguish selected assets, excluded effects, and explicit silence.

[Authored graph](../browser/assembly/fixtures/graph.json) · [Native adapter tests](../browser/assembly/src/lib.rs) · [Public workbench](https://giodl73-repo.github.io/REEL/assembly/)

Run from the repository root:

    cargo test --locked --manifest-path browser/assembly/Cargo.toml --lib

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Run the authored graph against node `episode`. | Closure contains `episode` and `scene`, two selected assets, and a two-second event. | Native inspection returned the expected closure. See the [scene walkthrough](../browser/assembly/one-scene.md). |
| One failure and recovery | Add a reachable cycle, then restore the authored graph. | The cyclic graph remains structurally valid but closure fails. The restored graph yields the original closure. | The native cycle and authored-graph tests passed. |
| Delivery-specific check | Run the locked assembly adapter suite. | The adapter preserves native lock and pointer distinctions and refuses excess inputs. | All 4 tests passed. |

Tested revision: 621628b0be0c55f184e778cbff176cfa5aaaf1a1
Environment and tool versions: Windows, locked Cargo dependencies.
Reviewer and review date: Automated verification run by Codex, December 9, 2026.
Decision and open evidence: The listed fixtures passed. This record applies to the named workflow and tested revision.
