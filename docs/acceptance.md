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

## Public browser recovery replay

On REEL `70a5a406662541ab4fbd0a2e5d28fab3a29fbae7`, the
[public build receipt](https://giodl73-repo.github.io/REEL/assembly/provenance.json)
identified the same revision and wasm-bindgen 0.2.127. At 390 CSS pixels,
the NETWORK entry and standalone route loaded. In the standalone workbench,
loading the authored example and pressing **Inspect graph** by keyboard
produced a passing report identical to the download.

Replacing the graph with malformed JSON disabled the previous export.
Inspecting that input produced a downloadable rejection report. Restoring
the authored graph returned the original passing report byte for byte.
The check exercised the public WebAssembly graph inspector and did not
open or render media.

Reproduce from TRACKER with
`node scripts/check-workbench-ux.cjs <path-to-playwright>`. The 2026-12-13
run used Chromium with Playwright 1.63.0. The locked
`cargo test --locked -p reel-assembly` run passed all 51 native tests.

## Launcher readiness

The assembly worker checks that Rust can return an admission diagnostic for
a fixed incomplete graph before signaling readiness. The startup check
leaves the editor and report untouched. The embedded mobile browser test
forces a WASM failure, retries by keyboard, and verifies that malformed
graph input clears the stale export. Restoring the authored fixture restores
the exact inspection report.
