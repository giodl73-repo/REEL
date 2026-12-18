# Project CONSTELLATION: implementation PR plan

Status: plan established; Wave 1 goal active, 2026-12-17. `CS-*` identifiers are
planning IDs, not GitHub PR numbers. No implementation PR is created or marked
complete by this plan. The execution ledger distinguishes local drafts from
validated, opened, merged and released changes.

**Outcome:** browse a registered entity in Folio, follow its connections, open
the exact rendition or REEL review target, keep personal context across devices,
and complete supported producer workflows back into the registered library.

The [integration roadmap](board-integration-roadmap.md) records current source
checkpoints and ownership. Folio's existing six product milestones remain the
product definition. CONSTELLATION turns them into repository-sized deliveries.
Its source/fixture goals do not imply private production adoption or publication.

## Programme at a glance

**Codename: CONSTELLATION.** Each application keeps its existing ownership;
registered identities, exact references and versioned contracts connect them.

| Wave | User outcome | Planned PRs |
| --- | --- | --- |
| 1 — Review round trip | Browse in Folio, open the exact REEL target, return with context | CS-00 baseline; CS-01–CS-07 |
| 2 — Discovery | Fast, recoverable search across large libraries | CS-08–CS-11 |
| 3 — Delivery | Understand what is available here and repair portable deliveries | CS-12–CS-15 |
| 4 — Connections | Follow provenance and compare exact editions | CS-16–CS-19 |
| 5 — Personal library | Carry shelves, annotations and selected offline editions | CS-20–CS-23 |
| 6 — Studio | Connect production, review, acceptance, delivery and catalog refresh | CS-24–CS-29 |

This is 29 implementation slices plus the existing-work baseline closeout.
Rows may split into smaller companion PRs when needed. Start with one bounded
wave goal; later waves remain planned until selected.

## First goal: the review round trip

Deliver **Wave 1, CS-01 through CS-07**, using CS-00's recorded baseline. Stacked
source/fixture qualification can use its exact reviewed parent; final release
qualification must use the accepted published dependencies.
The visible result is Folio → exact REEL review context → Folio, with one
source-backed producer mapping and a second format exercised through the same
capability boundary. Keep optional later waves outside this first goal.

The first activity in CS-01 is a source/contract inventory: confirm the current
heads, choose the pilot producer and record its actual available inputs. Comic
publication through Tidelight is the preferred pilot because REEL already has
`project-comic`; its prepared book, review receipt, source commit and published
Folio edition must be explicitly relatable. If those inputs are unavailable,
record the gap and select an existing qualified film/spoken producer instead.
Do not fabricate an Octavo mapping to make a demonstration pass.

Wave 1 closes when:

1. A registered item opens its declared board and exact target, including its
   language and edition/source pins, through a trusted test installation.
2. Return restores the supported Folio item/browse/shelf context. Any context
   that remains device-local is documented and degrades usefully elsewhere.
3. Missing installation, unsupported capability, changed board/source, unavailable
   edition and ambiguous target have tested outcomes without substitution.
4. A second format uses the same shared handoff/action boundary; collection IDs
   do not select custom behavior in the shared browser.
5. Two different fixture mount roots resolve the same logical selection.
   Actual two-device access/delivery proof remains an explicitly separate gate.
6. Each repository's relevant checks pass; dependent versions/PRs and remaining
   installation or live-device checks are recorded in the execution ledger.

## Baseline closeout

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-00 | Qualify and publish the existing board performance foundation | REEL | — | Preserve all current work; organize the already-written audition, timing, guarded-reuse, compact-input, public-encoding and shared-hash changes for review. Retain focused/native/browser evidence and platform limits. Record actual merged source before consumers pin it. Split into stacked PRs if review scope requires it. |

CS-00 packages existing local work; it is not permission to rewrite or discard
it. Contract planning can proceed before it lands. Implementation branches that
depend on it must declare their exact base, and final consumer qualification
must run against the accepted baseline.

## Wave 1 — connect browsing and review

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-01 | Define exact reader handoff and return-context fixtures | Folio | — | Specify the bounded, versioned library-facing envelope; reuse portable link/identity fields. Declare which target payload belongs to REEL. Publish positive/refusal fixtures, compatibility rules and a pilot source/gap map. No launch effects. |
| CS-02 | Validate and resolve exact review handoffs in REEL | REEL | CS-00, CS-01 | Consume pinned owner fixtures, validate the REEL-owned target payload against an admitted board and expose supported reader capabilities. Cover picture/comparison/recording references and stale/foreign/ambiguous refusal; validation performs no production action. |
| CS-03 | Add registered reader actions and trusted local launch/return | Folio | CS-01, CS-02 | Offer the supported review action through the shared UI; keep installed command configuration in trusted machine bindings. Preserve a data-only export/import fallback. Exercise installed, missing and unsupported readers plus return/focus restoration. |
| CS-04 | Export an exact edition-to-board mapping from the pilot producer | Pilot producer selected in CS-01 | CS-01, CS-02 | Publish the mapping from actual producer IDs, source commit, rendition/edition evidence and board/target pins. Verify against original producer records; distinguish a candidate from an accepted edition. No title/path matching. |
| CS-05 | Register the pilot review action and pinned mapping | Octavo | CS-03, CS-04 | Add declarative metadata only, pinned to producer-published mapping evidence. Older readers retain usable browsing; missing local capability is explained. Preserve native IDs, editions and existing links. |
| CS-06 | Qualify the complete library-review-return journey | Folio | CS-03, CS-05 | Use pinned REEL/producer fixtures in a browser/host integration test. Open the exact target and return with context; cover two fixture mount roots, failure states, keyboard navigation and a narrow layout. Record live-device checks separately. |
| CS-07 | Share review capabilities across a second media format | REEL | CS-02, CS-06 | Exercise a second format through the same handoff boundary. Keep exact references and candidate rules common; adapt supported labels, comparisons and media behavior through tested format capabilities. Retain selected/audition clock separation. |

The canonical library-facing envelope/fixtures live with Folio; the viewer
payload and resolution rules live with REEL. Consumers pin the owning fixture
revision instead of maintaining independently evolving copies of one schema.
Cross-repository changes are companion PRs with explicit merge/release order.

## Wave 2 — discovery and scale

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-08 | Add a rebuildable persistent metadata index | Folio | — | First record the storage/query baseline and choose the simplest adequate local implementation. Key derivatives by exact inputs/parser/registration versions; stage and atomically activate a validated index. Failed/interrupted upgrade preserves the previous snapshot and personal overlays. |
| CS-09 | Serve shared indexed search and relationship queries | Folio | CS-08 | Alias/full-text/relationship queries preserve deterministic pagination, filter intersections and snapshot isolation. Index only admitted metadata/extracts; ordinary searches do not hydrate original media. Check parity with existing native IDs and results. |
| CS-10 | Refresh the index incrementally and qualify 100,000 entities | Folio | CS-09 | Incremental and complete rebuilds agree on identities/results; cancellation and failed refresh retain a usable snapshot. Publish cold/warm query and rendering measurements separately on a skewed 100,000-entity fixture. Set budgets from the recorded baseline before claiming improvements. |
| CS-11 | Qualify release-build and declared-limit board performance | REEL | CS-00 | Record release/debug configurations, cold opening, 128-watch/shared-record-budget edge fixtures and resource bounds. Keep deterministic work gates distinct from machine timings. Add a representative project rehearsal only with admitted inputs; report any unrun live/project gate. |

CS-08 and CS-11 can proceed independently of launch UI work. Runtime/performance
measurements that share a machine run sequentially to avoid contaminating results.

## Wave 3 — delivery people can understand

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-12 | Explain rendition availability and source capabilities | Folio | — | Separate catalog declarations from device observations. Show preview/original/package identity, provider capability, observation scope/time and useful missing/unknown states. Preserve existing verified byte access and mounted/GitHub provider boundaries. |
| CS-13 | Preview selected-folder imports in a delivery inbox | Folio | CS-08, CS-12 | Inventory only explicit scope with cancellation and persistent source-scoped IDs. Preview uncertain renames/duplicates and extracted provenance. A disconnected mount is not deletion; failed inventory preserves the previous snapshot. |
| CS-14 | Validate portable delivery packages and produce repair reports | Folio | CS-12 | Reuse existing catalog/preview bindings; add bounded package validation/reporting and exact rendition/source checks. Partial/missing files remain visible. Explicit byte validation is separate from metadata-only browsing. Consume the thumbnail workstream rather than regenerate it. |
| CS-15 | Register and demonstrate a portable delivery pilot | Octavo | CS-13, CS-14 | Register an actual producer package with exact published bindings. Exercise different mount roots in fixtures and record real receiving-device readback separately. Preserve the selected edition when only its preview is currently accessible. |

## Wave 4 — connected entities and meaningful comparisons

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-16 | Add edition-scoped item and cross-library relationships | Folio | CS-01 | Extend existing references additively, with explicit library/collection/native-ID scope, provenance, predicate direction and edition pins. Preserve existing same-library links and explain unavailable external targets. No name-based identity merging. |
| CS-17 | Support registered multi-parent hierarchies | Folio | CS-16 | Validate the declared hierarchy rules and reject hierarchy cycles; keep ordinary graph cycles distinct. Deduplicate filtered entity counts and preserve direct versus descendant membership. Existing single-parent registrations behave identically. |
| CS-18 | Add composable connection queries and provenance navigation | Folio | CS-09, CS-16 | Reuse indexed APIs for filtering/backlinks and show why a connection exists. Preserve direction, evidence and edition scope through navigation, Back and pagination. Keep producer facts distinct from editorial/private assertions. |
| CS-19 | Compare selected editions and renditions from one tray | Folio | CS-03, CS-12, CS-16 | Keep exact selected comparison sides, labels and source pins. Reuse an installed REEL capability where appropriate and existing readers elsewhere. Refresh cannot silently replace a side; missing old editions and unsupported comparisons are explained. |

## Wave 5 — a personal library that travels

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-20 | Save exact review targets in entity/item Shelves | Folio | CS-03, CS-07, CS-16 | Add registered review-reference support through the existing workspace model. Keep notes and exact targets reopenable; preserve existing v1/v2 imports, IDs, edition pins and conflict behavior. A stale target remains identifiable. |
| CS-21 | Sync exact-edition annotations and resume context | Folio | CS-20 | Add image/PDF/time anchors with the correct rendition/clock identity. Round-trip through export and existing repository merge/conflict handling. New editions do not rewrite old notes; missing historical bytes retain the annotation and an explanation. |
| CS-22 | Retain selected offline renditions under a quota | Folio | CS-12, CS-14 | Add a durable selected store distinct from ephemeral media reuse. Verify selected bytes, retain pins and protect active/pinned selections during eviction. Never evict authoritative producer payloads or mistake a temporary lease for offline retention. |
| CS-23 | Prepare, resume and inspect offline selections across devices | Folio | CS-21, CS-22 | Expose preparation progress, cancellation/retry and receiving-device availability. Resume the intended edition with explicit unavailable states. Qualify interrupted preparation and quota pressure; record actual sync/access separately from fixture simulation. |

## Wave 6 — close the collection studio loop

| ID | Proposed PR title | Repository | Depends on | Acceptance |
| --- | --- | --- | --- | --- |
| CS-24 | Pass pinned collection and shelf context into production plans | Folio | CS-05, CS-20 | Extend existing production templates/transports with exact selected inputs and a return context. Freeze source/template/command pins in the job. Keep execution and permissions in SideCraft/native owners; do not introduce another scheduler. |
| CS-25 | Adapt one producer operation to existing REEL workflow contracts | Pilot producer selected in CS-01 | CS-24 | Map one already-supported operation to actual task/result and original-operation recovery contracts. Record runtime/producer dependencies before implementation; unsupported operations refuse before effects. Use controlled fixtures, then separately record project adoption. |
| CS-26 | Export exact candidate review and native-owner acceptance context | REEL | CS-07, CS-25 | Bind returned candidates to the originating task/attempt/artifacts and produce review/acceptance-planning context for the native owner. Preserve selected-versus-candidate identity. A copied reference grants no creative acceptance, voice authority or release decision. |
| CS-27 | Reconcile acceptance through delivery and catalog refresh | Folio | CS-24, CS-25, CS-26 | Reuse frozen step/receipt recovery for native registration, retention, delivery and catalog publication. Demonstrate success and interruption/uncertain outcomes without replaying completed effects. Final browsing resolves the accepted exact edition. |
| CS-28 | Register the studio pilot and publish its qualification scope | Octavo | CS-27 | Publish only source-backed producer/template/catalog bindings with exact receipt evidence. Distinguish controlled-fixture qualification, mounted readback, audience access and real project adoption. Preserve prior catalog snapshots and edition history. |
| CS-29 | Project producer/catalog/delivery health into TRACKER | TRACKER | CS-12, CS-15 | First map the existing Octavo-registry consumer and status API. Add bounded read-only observations with source revision/scope/time; no private job state or invented live statuses. Test stale/unknown/unavailable producers independently. Consume studio receipts only when their later contracts are available. |

The studio lane consumes existing qualified producer/native contracts. If a
needed speech/provider capability, affected-consumer rebuild, packaged runtime
or project-owned adoption/rollback is missing, record that dependency against the
existing REEL workflow plan. Do not silently include an unrelated engine rewrite
or call the studio production-qualified through a synthetic substitute.

## Execution rules and progress

- One PR has one repository and one reviewable outcome. Split a row if its
  implementation becomes too broad, keeping its planning ID as the parent.
- Recheck actual branches, source heads, open PRs and applicable repository
  instructions before work. Preserve unrelated worktrees and local changes.
- Use exact accepted contract versions for dependent PRs. Stacked development is
  allowed; final checks and release ordering use the accepted dependency heads.
- Schema changes are additive/versioned with old-link/workspace fixtures. A new
  source adapter is separate from shared presentation and byte-provider policy.
- Run checks appropriate to each change and the repository's required gates.
  Record commands/results and platform limitations; planning/docs changes need
  link/consistency checks rather than a new runtime test harness.
- Apply the relevant collection, asset, experience, production and release role
  responsibilities as review checklists. Record who reviewed; do not label an
  author checklist as an independent approval.
- A source merge does not imply installed capability, delivered bytes, audience
  access, creative acceptance or project adoption. Keep those observations
  explicit; continue independent source work when an external gate is unavailable.
- Update the ledger after each PR with its URL, exact head, dependency versions,
  validation and next unresolved requirement. A failed gate stays open.

Rows not listed below remain **planned**. Current execution checkpoint:

| Planning ID | Repository / branch / PR | Status | Dependency heads | Validation / evidence | Next requirement |
| --- | --- | --- | --- | --- | --- |
| Programme | This document; local plan | Wave 1 goal active | Source checkpoints in integration roadmap | Local document links and dependency graph checked | Deliver the Wave 1 acceptance demonstration; keep later waves planned |
| CS-00 | REEL / `codex/reel-audition-lifetime` / local source `b5da4adf425b478e1b7fda9ecbb4c6abc640d188`; no remote PR | Source/Windows fixture checks complete; reviewable | Base `2f9f764fb5b138e51b6b7b608a16b89cc8bd2334` | [Closeout and dated evidence](reviews/project-opening-2026-12-16.md): formatting, Clippy, 30 UI Rust + 9 shared handoff + 22 Node tests and full Edge suite pass | Publish/release state remains separate; Unix runtime and release/declared-limit performance gates remain explicit |
| CS-01 | Folio / `codex/constellation-cs01-handoff` / source `0b313cd97cd5037ee1eacfea450262b16bbfb1d8`, evidence addendum `eaeaaec1edddcae3766b2f825d2d7f467918e9ac`; no remote PR | Contract/source inventory complete; reviewable | Base `0e89b1ff4612162b3bd669c455f66fafc274c1af` | `docs/constellation-cs01-review.md` in Folio: Python 135 (11 existing skips), Node 76, schema/fixture checks and final full Edge 70/70 pass; manual review fixes verified | Android harnesses could not start without a JDK; no Android runtime support is claimed. Producer mapping/install/round trip remain downstream |
| CS-02 | REEL / `codex/constellation-cs02-receiver` / source `15f34196907441cbae2390f05ea25239a90d00e0`; no remote PR | Receiver/source fixtures complete; reviewable | CS-00 `b5da4adf425b478e1b7fda9ecbb4c6abc640d188`; CS-01 owner `0b313cd97cd5037ee1eacfea450262b16bbfb1d8` | [Receiver closeout](reviews/constellation-cs02-2026-12-17.md): formatting, Clippy, 27 focused Rust, 29 Node and full real-host Edge suite pass; manual review found no actionable findings | Implement trusted Folio launch/return and verify registered producer mappings; Unix transport qualification remains separate |
| CS-03 | Folio / `codex/constellation-cs03-reader-actions` / source `8fd7135bddedd43fb0e6e2388d7b36e8aa8984cb`; no remote PR | Registered actions/trusted transport/return UI complete; reviewable | CS-01 evidence/base `eaeaaec1edddcae3766b2f825d2d7f467918e9ac`; CS-02 `15f34196907441cbae2390f05ea25239a90d00e0` | Folio `docs/constellation-cs03-review.md`: Python 147 (11 existing skips), Node 79, full Edge 74/74 and final focused Edge 4/4 pass; manual review fixes for metadata depth and shutdown race verified | Browser prepared-link success is stubbed; actual producer mapping/registration and real-host two-root round trip remain CS-04–CS-06 |
| CS-04 | Tidelight / `codex/constellation-cs04-mapping` / source-chain checkpoint `b3b9a4d24b4fb1b0c0a035655f0c64f4b93a7947`; no remote PR | In progress: source chain verified; admitted board/mapping still open | Original producer `6ec640a89bdddf6d43d1dc85a4179481d0b4f547`; Octavo catalog `2904e8b4a1b4769d3ca6510b30422a69d1887fdd`; CS-03 mapping contract `8fd7135bddedd43fb0e6e2388d7b36e8aa8984cb` | Tidelight `docs/constellation-afterglow06-source.md`: all 28 ordered SVG/PNG identities, selected edition, PDF source/operation evidence and Octavo reading digest verified; 5 focused test groups pass, final receipt reproduced byte-for-byte; author role/code review only | Bridge canonical producer records into native board admission without inventing the missing historical receipt; add trusted portable preview bindings so stable public board/mapping bytes contain no machine paths |

Folio already supports entity returns through `folio.link.v2`; preserve its
`group` field and the existing item `folio.link.v1` behavior. Item edition pins
remain distinct from REEL board pins. The selected comic pilot is **Tidelight
Afterglow #6, Last Runner**, inspected at producer revision
`6ec640a89bdddf6d43d1dc85a4179481d0b4f547`. Folio's
`docs/constellation-pilot-inventory.md` records its matching delivery/catalog PDF
digest and canonical-book/REEL/PDF-source evidence. CS-04's producer checkpoint
now verifies all 28 ordered sheets and the selected-book/PDF/Octavo source chain.
It must still bridge the producer canonical-book versus native prepared-book
contract; the referenced historical native composition receipt is not
available locally. Current native board previews require absolute paths, so
trusted local preview bindings are also required before a stable public board
mapping can be pinned across fixture mount roots. No native receipt or exact admitted board mapping has been
fabricated. Octavo remains unchanged at
`2904e8b4a1b4769d3ca6510b30422a69d1887fdd`.

The immediate PR queue is **CS-04 producer mapping** against the recorded local
companion heads. CS-03 trusted Folio launch/return is locally committed and
qualified within its documented synthetic scope. CS-05 registration joins them. CS-06 qualifies the
round trip, and CS-07 proves the common boundary with a second format. Do not
open a downstream PR as ready while its required upstream contract is unsettled.

## Goal-ready instructions

Use a bounded goal per wave. Dependencies determine eligibility; the wave labels
do not block independent backend work behind an unrelated UI release.

| Goal | PR scope | Completion demonstration |
| --- | --- | --- |
| CONSTELLATION 1 — Review round trip | CS-01–CS-07, with CS-00 baseline | Exact Folio → REEL → Folio journey and a second format |
| CONSTELLATION 2 — Discovery | CS-08–CS-11 | Persistent/recoverable 100,000-entity queries plus release/limit board evidence |
| CONSTELLATION 3 — Delivery | CS-12–CS-15 | Honest rendition availability, import/validation and a registered portable pilot |
| CONSTELLATION 4 — Connections | CS-16–CS-19 | Edition-scoped relationships, hierarchy rules, provenance queries and comparison |
| CONSTELLATION 5 — Personal library | CS-20–CS-23 | Pinned review notes/annotations, sync and selected durable offline retention |
| CONSTELLATION 6 — Studio | CS-24–CS-29 | Supported producer/review/recovery/catalog journey and read-only health projection |

The first goal can be invoked with this objective:

> Deliver Project CONSTELLATION Wave 1 using docs/constellation-pr-plan.md.
> Reconcile the current local baseline as CS-00 without losing existing work,
> then implement CS-01 through CS-07 in dependency order across their owning
> repositories. Begin by confirming source heads and choosing a pilot from
> existing qualified producer inputs. Produce focused, reviewable PR changes,
> run each repository's required relevant checks, and maintain the execution
> ledger with exact dependencies and evidence. Complete the controlled Folio →
> exact REEL target → Folio journey and a second-format fixture, including stale,
> unavailable and unsupported cases. Keep later waves outside this goal. Record
> unresolved live-device or project-adoption gates explicitly; do not report
> implementation or external acceptance that has not been demonstrated.

Goal completion means the specified source/fixture deliverables and their checks
are complete and reviewable. Record whether each PR is local, opened, merged or
released; these states are not interchangeable. Follow the session's actual
publishing/merge authorization when advancing them. No token budget is assumed.
