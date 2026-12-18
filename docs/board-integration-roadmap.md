# Board integrations and the remaining product roadmap

Status: historical priority inventory from 2026-12-17. The source checkpoint and
proposals below preserve that planning baseline. Current implementation heads,
validation and remaining work live in the [CONSTELLATION execution ledger](constellation-pr-plan.md). [Wave 1 publication](reviews/constellation-wave1-publication-2026-12-18.md) now records accepted source and final qualification; the checkpoint below remains historical.
Wave 1 qualifies the bounded source/fixture journey at two mount roots on one
Windows computer. The two-machine demonstration below remains a separate,
unrun deployment/adoption gate; it is not implied by those fixture checks.

This complements the [board architecture](production-board-architecture.md) and
the existing [Folio entity-browser roadmap](https://github.com/giodl73-repo/folio/blob/0e89b1ff4612162b3bd669c455f66fafc274c1af/docs/entity-browser-roadmap.md).
Folio's six milestones remain the product roadmap. This document maps REEL's
contribution, integration dependencies and next deliverable onto that roadmap.

The [CONSTELLATION PR plan](constellation-pr-plan.md) assigns repository owners,
dependencies and acceptance checks, with a bounded first execution goal for the
review round trip.

## Source checkpoint

Inspected local source, without fetching or changing the other repositories:

| Source | Checkpoint | Relevant foundation |
| --- | --- | --- |
| Folio | `0e89b1ff4612162b3bd669c455f66fafc274c1af` | Generic inspector, typed fields, same-library cross-collection links, entity Shelves, portable links, snapshot-aware metadata APIs, producer transports and receipt-driven job recovery |
| Octavo | `2904e8b4a1b4769d3ca6510b30422a69d1887fdd` | Collection/type/navigation registration, exact catalog/producer bindings, authored entity connections and production-template metadata |
| REEL board | Local changes on `2f9f764fb5b138e51b6b7b608a16b89cc8bd2334` | Film/comic/spoken projections, exact private review references, guarded live observations, comparison/navigation, bounded playback/DOM and measured refresh improvements |

REEL performance work remains local and uncommitted at this checkpoint. The
[dated evidence](reviews/project-opening-2026-12-16.md) records synthetic checks
and platform limits. It does not establish a deployed cross-app experience.

## Next: one complete browse, review and return journey

Start in Folio on an existing item or shelf, open its exact registered REEL
review target, inspect or compare it, then return to the original Folio context.
Keep the selected edition, language and target explicit throughout. Demonstrate
one concrete format first, then a second format through the same shared boundary.

The first implementation slice is a versioned, bounded, data-only handoff
contract and positive/refusal fixtures on both sides. Reuse Folio's existing
`folio.link.v1`/`folio.link.v2` and identity fields for the return context, and REEL's existing
reference resolver for the review target. Do not equate Folio edition pins with
REEL board pins: an explicit producer/registration binding must relate them.

| Boundary | Existing owner | Work still needed |
| --- | --- | --- |
| Entity/item identity, selected edition, browse trail and shelf context | Folio and its current portable-link/workspace contracts | Define which return context can be carried directly and which remains local; preserve existing item-only and entity-containing exports |
| Mapping a collection item/edition to a board, source commit and exact review target | Producer metadata, registered through Octavo | Add an explicit supported binding; a display title, matching filename or newer producer revision is insufficient |
| Finding/starting a locally installed viewer | Trusted machine application binding | Negotiate installed capabilities and platform support; executable configuration stays outside collection metadata |
| Resolving picture/comparison/recording context | REEL's current reference resolver | Validate the handoff against the admitted board and explain missing, ambiguous or stale targets before changing navigation |
| Returning to the library | Folio portable navigation | Restore the intended context, or explain a changed snapshot/edition without silently choosing another one |

A portable handoff carries logical identities and exact pins, not live viewer
capability URLs, host paths or command text. It can be inspected/imported before
an installed launch binding is available. Registering an action alone does not
make an unavailable board or runtime openable.

Exit demonstration:

1. A selected item opens the exact declared picture or recording target in REEL.
2. The return link restores its Folio item and supported browse/shelf context.
3. Missing installation, unsupported format, stale board/source, unavailable
   edition and ambiguous target each produce a useful result without substitution.
4. A second collection uses registration and its producer adapter, with no
   collection-ID branches added to the shared browser.
5. Different mount roots on two test machines resolve the same logical selection.
   This is navigation qualification, separate from media delivery/access proof.

## Integration opportunities in order

| Priority | User-visible result | Reuse and remaining boundary |
| --- | --- | --- |
| 1. Folio / Octavo / REEL handoff | Open the right review context and return to the collection | Existing portable links, producer IDs and REEL reference resolver; define the exact mapping and launch-capability contract above |
| 2. Review references in personal workspaces | Save a meaningful review target with a shelf note and reopen it later | Extend registered workspace/reference support with explicit target/edition pins; preserve older exports and distinguish stale targets |
| 3. Shared rendition and delivery observations | See whether a preview, original or production package is available here, and why | Reuse Folio storage providers and native retained-artifact observations; retain observation source/time and exact rendition identity; preview presence is not original availability |
| 4. Folio / SideCraft / producer / REEL production loop | Start from collection context, review returned candidates and refresh into the accepted edition | Reuse production templates, trusted producer transports, REEL task/result contracts and original-operation recovery; add a concrete producer adapter rather than another scheduler |
| 5. TRACKER status projection | See which producer, catalog or delivery needs attention | Build on Octavo's existing producer registry; project bounded read-only observations, with their revisions and scope, instead of copying private runtime state |

Thumbnail generation/delivery is already a separate workstream. These
integrations should consume its exact derivative bindings rather than introduce
another thumbnail producer. Mounted Drive and existing GitHub/native storage
paths come first; new cloud-specific APIs need a demonstrated capability gap.

## The six product milestones: current footing and remaining work

These are source observations, not completion claims. Existing components cover
parts of several milestones; the original exit demonstrations still apply.

| Milestone | Available foundation | Remaining work / next proof |
| --- | --- | --- |
| 1. Universal entity browser | Generic inspectors, registered field/section presentation, entity navigation, same-library links and entity Shelves | Negotiated reader/action capabilities, item-level and cross-library reference/pin contracts, multi-parent hierarchy support and the full additional-collection/accessibility demonstration |
| 2. Fast, deep discovery | Compact bootstrap, lazy snapshot-aware metadata, paginated entity directories and current in-memory caches | Persistent rebuildable index, alias/full-text/relationship queries, incremental refresh and changed-item summaries; qualify the documented 100,000-entity fixture and failed-upgrade recovery |
| 3. Reliable delivery across computers | Exact catalog pins, mounted/provider byte access, verified ephemeral media reuse and delivered-preview bindings | Delivery/import inbox, explicit source capabilities, rendition/replica inspector, repair reports and two differently mounted computers; durable offline retention remains separate from temporary caching |
| 4. Connections and comparison | Authored cross-collection links with evidence/inverses, connection search and REEL exact version comparison | Edition-pinned item-level connections, broader backlinks/provenance journeys, composable queries and generic rendition comparison; validate duplicate memberships and hierarchy cycles |
| 5. A personal library that travels | Favorites, entity/item shelves, saved views, progress, portable links and repository workspace conflict handling | Image/PDF/time annotations pinned to exact editions, direct cross-app handoff, explicit sharing scope and quota-managed selected offline retention with honest receiving-device state |
| 6. Collection studio | Registered production templates, producer transport/recovery and some working producer commands; REEL candidates and native workflow contracts | Finish concrete producer adapters and collection-context handoff; prove candidate acceptance, native registration, retention, delivery, catalog refresh and interrupted-operation reconciliation end to end |

The inspector contract explicitly still calls milestone 1 partial. Persistent
100,000-entity discovery and durable offline retention must not be marked done
because UI paging, metadata caching or playback reuse improved.

## REEL architecture and production work beyond speed

Shared presentation capabilities across film, comic and spoken formats remain
next to the handoff work. Keep exact references, candidate identity and
observation rules common; adapt labels, supported comparison and media controls
where actual format behavior differs. Avoid a universal action engine before
two real formats demonstrate the shared interface.

Keep a small performance qualification lane: release-build measurements, cold
opening, declared-limit watch/record fixtures, resource bounds and a representative
project rehearsal. Existing development-build synthetic medians do not establish
release or episode-scale performance. Further caching follows measured evidence.

The broader [workflow entry](workflow-entry.md) and
[development status](development-status.md) retain their separate production
gates: provider/speech integration, complete affected-language/consumer rebuild
qualification, packaged tool adoption/rollback and episode-scale execution.
Read-only review integration does not close those gates. SideCraft keeps native
execution/permissions; producers keep native selection, registration and effect
recovery; library publication and destination access need their own readback.

## Delivery order

1. Define and qualify the read-only Folio-to-REEL handoff, then implement the
   registered launch/return path for one producer and a second format fixture.
2. Finish the shared capability boundary and remaining milestone 1 reference
   semantics; carry useful review targets into personal workspaces.
3. Deliver persistent discovery and the delivery/availability inspector in
   independently reviewable slices of milestones 2 and 3.
4. Extend connections/comparison and exact-edition annotations/offline selection
   through milestones 4 and 5, preserving current links and workspace data.
5. Connect one complete production/review/acceptance/delivery/catalog-refresh
   journey through milestone 6 and the existing producer-owned contracts.

Each slice needs a concrete end-to-end demonstration, compatibility/failure
fixtures and an updated status record. Performance, source availability,
installed capability, delivery and project adoption remain distinct observations.
