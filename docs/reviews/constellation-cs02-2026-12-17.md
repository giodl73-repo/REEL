# CONSTELLATION CS-02 receiver closeout

Source branch `codex/constellation-cs02-receiver`, parent CS-00
`b5da4adf425b478e1b7fda9ecbb4c6abc640d188`. Folio contract dependency
`0b313cd97cd5037ee1eacfea450262b16bbfb1d8`; exact vendored file digests are in
the [consumer manifest](../../crates/reel-workflow-ui/docs/contracts/folio-review-handoff.provenance.json).
These are local companion commits, not opened/merged/released PRs.

The [receiver boundary](../../crates/reel-workflow-ui/docs/folio-handoff.md)
documents owner/reader validation, current candidate admission, format
capabilities, first-launch and same-document fragment handling and the
data-only return fallback. No producer mapping or trusted Folio launch is
claimed by this slice.

Validation on Windows:

- Rust formatting check and all-target Clippy with warnings denied passed.
- UI library/board tests: 12 + 15 passed. They include capability-scoped serving
  of new modules/data and CLI/browser capability consistency. CS-00's unchanged
  film projection suite passed all four tests in the preceding baseline check.
- Node model suite: 29 passed, including seven new owner-provenance, fixture,
  exact-reference, current-candidate and bounded-fragment checks.
- Rebuilt binary/synthetic generator and ran the full real-host Edge suite:
  passed, including the new Folio helper, keyboard correction, 360px layout,
  return-copy clipboard refusal and unchanged source board bytes. Existing
  audition bounds remain 61 resident groups/one player.
- The initial helper exposed absent same-document hash handling; the receiver
  now handles it. A later test observed the native dialog's asynchronous close
  before focus restoration; the assertion now waits for its documented focus
  result. Focused helper and full suite passed after correction.
- Syntax and `git diff --check` passed. No new speed claim is made here.

The `review_closeout` agent completed a focused manual code review with no
accepted/actionable findings. The earlier Codex CLI `model_not_found` failure
was not retried or presented as a successful automated review. Unix snapshot
routes have platform-gated tests but were not executed on this Windows host.
Fixture byte identity is checked locally; owner revisions have not been
qualified as published releases.

Author role checks preserve native item/edition and REEL target identities,
separate current candidate observations from declarations, preserve original
return context and keep acceptance/production effects outside this receiver.
These are source/fixture checks, not independent collection/release approvals.
CS-03–CS-07 and actual live-device/media qualification remain open.
