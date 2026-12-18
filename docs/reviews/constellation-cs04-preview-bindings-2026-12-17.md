# CONSTELLATION CS-04 companion: portable preview bindings

Local branch: `codex/constellation-cs04-preview-bindings`.
Base: `691c6f8` (CS-02 source and programme ledger).

The producer pilot exposed a real integration dependency: an immutable public
board/mapping cannot pin a different set of absolute host paths on every device.
This companion adds path-free static v2 boards plus exact pinned trusted local
preview bindings, preserving v1 boards and existing payload admission.
The [owner contract](../../crates/reel-workflow-ui/docs/portable-preview-bindings.md)
defines the boundary and platform claims.

Checks on Windows:

- Rust formatting passes.
- Clippy all-targets with `-D warnings` passes.
- Focused Rust: 12 library and 19 board tests pass, including native two-root
  equivalence, binding lifetime protection and refusal cases.
- Binary plus synthetic fixture example builds pass.
- Node model/handoff/observer/timing: 29 tests pass.
- Full real-host Edge browser suite passes; its synthetic rendering observation
  reports 60 cards/1,169 nodes for the existing 3,000-item fixture. This is no
  new performance claim; the work concerns identity/transport portability.
- Whitespace checks pass.

Applied the `codex-review` skill using the established read-only manual agent
fallback. The configured CLI previously failed `model_not_found` and was not
retried with other models/accounts. Final manual review found no actionable
findings in schema admission, path privacy, exact pin/key binding, native guards,
snapshot source wiring or compatibility. Review did not claim Unix execution.

No film producer/native receipt or selected source was rewritten. No original
media was read at startup or copied into published metadata. Final producer
mapping, Folio transport qualification, Octavo registration, the complete browser
round trip and second-format proof remain subsequent requirements of Wave 1.
No remote PR, merge or release is implied by this local source checkpoint.
