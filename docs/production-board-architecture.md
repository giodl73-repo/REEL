# Production board architecture

The read-only board separates exact reference rules and derived queries from
browser interactions. Film, comic and spoken projections still use the existing
board contract. This is a local component boundary, not a new catalogue, storage
engine, execution API or registration contract.

## Current ownership

| Component | Owns | Inputs and effects |
| --- | --- | --- |
| Rust projections and board validation | Native identity, language clocks, exact artifacts, declarations | Existing native records and pinned source; unchanged by this refactor |
| Windows host / Unix snapshot host | Scoped transport and sanitized observations | Explicit embedded resources and guarded media access |
| `board-references.mjs` | Picture, comparison and recording reference construction/resolution | Explicit `{data, pin, language}` context; no browser state, DOM or I/O |
| `board-index.mjs` | Language-local joins, search fields and derived indexes | Sanitized board metadata; no media reads or project writes |
| `board-review.mjs` | Review target descriptors, filter arrays and summary counts | Current language-local index inputs; no callbacks, DOM or I/O |
| `board-observer.mjs` | Serialized refresh scheduling and observation acceptance | Poll/manual intents and pinned metadata; no DOM, media reads or project writes |
| `board-cues.mjs` | Persistent cue rows, audition players and playback controls | Explicit current query data, selected-audio pause boundary and view callbacks |
| `board-markers.mjs` | Selected-cue marker pages, current-marker reveal and marker focus | Current cue metadata, selected sample position and an explicit seek callback; no player lifecycle or I/O |
| `board-attention.mjs` | Bounded overview list, review-item pages and list focus | Complete current queue metadata and a key-only open callback; no asset selection, playback or review decisions |
| `board.js` | Navigation, dialogs, clipboard, focus, selected playback and board rendering | Captures current context at the UI boundary; applies resolved targets |

Reference resolution returns current exact board objects or throws an explained
error. It never navigates, fetches media, approves, selects or substitutes an
asset. The UI revalidates after the paste dialog closes before applying a target.
Comparison views explicitly pass their captured snapshot context when copying.
Selected-take clocks remain distinct from returned-audition playback clocks.

The index cache retains only the current board pin and observation basis, with
at most one projection per declared language. Returning to a language reuses its
index instead of repeating search normalization and joins. A changed pin or basis
drops every cached language. This relies on the host's existing contract that a
basis identifies its sanitized observation; a revision counter alone is not a
content identity. Derived indexes borrow board objects and must be treated as
read-only. Rendering and reference validation do not mutate those objects.

Each index normalizes its own item fields and each cue's transcript once.
Search documents hold references to those source strings instead of joining
the transcript into every linked item and repeating item normalization inside
cue search. `matchesSearch` applies AND across whitespace-delimited query tokens;
each token can match any source in that document. This preserves accent/case
folding, cross-field queries, scene text and language filtering. Cue candidate
labels remain confined to cue search. A changed observation still builds a fresh
index, with current board objects and current candidate metadata; source sharing
does not retain an earlier observation or change reference resolution.

Both hosts serve the modules as explicit embedded JavaScript resources under
the existing session capability. Module paths are fixed in the application,
with no filesystem or record-authored module resolution. The browser uses native
ES modules; a bundler or framework is not required.

## Overview review items

The overview computes counts and the complete filtered review queue from current
metadata. Its list defers button DOM until the overview is first opened, then
retains at most 60 current-page buttons keyed by semantic review identity.
Closing the overview retains that bounded mounted page. Language/filter changes
reset paging; observations clamp removed pages and preserve a surviving focused
key even when reordering moves it to another page. Removed items or disabled/
hidden paging controls send focus to the page status or overview summary.

Explicit queue actions reveal their corresponding list page without opening a
closed overview. Previous/Next queue navigation still visits the full filtered
queue, independently of the visible list slice. Page browsing itself never opens
an item, seeks or plays media. Button clicks pass only their key to the UI, which
resolves the latest current action. Exact selected/candidate rules and review
decision authority are unchanged. Metadata/queue computation remains complete;
this bounds list DOM, not all observation or overview work.

Review descriptors and their four filter arrays are built inside the current
language index, once per board pin/basis/language. Header candidate/workflow
counts and overview preview counts share that projection. Unchanged refreshes,
search, list mounting and filter changes reuse the projection; a changed basis
or pin evicts it together with the other derived queries. Counts retain their
existing scopes: header candidates include all declared units in the active
language, while overview items follow the language-local unit/span view.

Descriptors carry unit/version/cue/task IDs and display metadata, with no action
closures over an earlier observation. The UI resolves current IDs when opening
or comparing an item. Candidate and missing-preview filters can reference the
same descriptor without duplicating it or implying selection/approval.

## Persistent recording playback

`board-cues.mjs` reconciles current-language cue groups and auditions by stable
cue/language/semantic/task/exact-asset identity. Asset property order and display
labels do not change that identity. Unrelated observations update row text and
copy controls in place, retaining player elements, buffered media, position and
playback. Selected-context changes refresh audition references independently of
the audition's media clock. The selected dock resets and pauses when its exact
take, clock or preview changes, even when the preview URL stays the same.

The UI defers the never-opened cue sheet's DOM until its first reveal. First
reveal resolves the current language index and filters, including direct imported
recording references. After mounting, it continues reconciling on observations
and filter changes even while hidden. Deferral never suspends the retirement
checks of an existing audition or replaces its playback element.

The cue sheet pages 60 matching cues at a time using the shared DOM-free page
slice helper. Language, scene and search changes reset the page; observations
clamp it. The component owns paging and exposes target reveal plus visibility
updates to the UI. Recording imports, overview actions and Show audition reveal
the target page with current metadata. Pager status and a passed tab focus target
handle disabled/hidden controls after updates. Tab switches preserve the page.

Ordinary off-page cue groups are disposed. Already-instantiated audition groups
remain hidden and connected outside the page or filters, retaining paused and
playing elements and positions. They still reconcile exact identities against
current observations; removed auditions are retired and empty off-page groups
are disposed. Thus the bound is 60 visible cues plus previously-instantiated
current-language audition groups, not an absolute bound on media or DOM nodes.
The audition banner remains available across tabs and filters, with Show and
Pause/Resume controls. A language change or removed/changed/ambiguous audition
pauses and unloads its old player and explains the interruption. Restored or
replacement media starts paused. Retained DOM is limited to cues and auditions
still declared in the current language; removed identities are disposed, and
never-visible filtered groups are created only when revealed.

Insertion avoids moving unchanged nodes. Reordering uses `Element.moveBefore`
when available to preserve media state; on older browsers an affected active
player is paused with an explanation. This compatibility fallback never
restarts a recording. The cue component has no selected-clock seek operation.

## Selected marker navigation

`board-markers.mjs` keeps at most 60 selected-cue marker buttons, reusing the
shared page helper. Buttons retain semantic identity and focus across unrelated
observations; changed labels, sample positions and sample rates update in place.
Only a marker click resolves the current semantic ID and passes its current
sample to the UI's selected-recording seek boundary. Missing previews disable
seeks. Cue/language identity changes reset paging; removed pages clamp and restore
focus to a usable page status or supplied recording control.

The playhead uses binary search over validated ordered sample positions, retaining
the previous last-at-a-tie rule. Highlighting visits only rendered buttons, with
no full filtered-marker allocation on each time update. Browsing pages never
seeks or starts playback. Show current marker reveals and focuses the current
marker page without changing the selected clock. It does not automatically move
pages as playback progresses. Marker state has no audition-clock input.

## Targeted board updates

Scene groups and shot cards retain their roots through observations. Card titles,
task labels, preview badges and version controls update independently. Exact
asset/preview identity determines whether an image is replaced; adding a version
or updating a task does not reload the existing selected picture. Collapse and
filtering still dispose unrendered cards, keeping their prior lazy behavior.
Retained handlers resolve the current unit before navigation or version viewing.

The inspector compares its displayed and copied dependencies: current item and
language, visible versions, chosen version, source context, cue/review spans,
transcript/rate, targets and related approval evidence. Unrelated observations
leave its controls intact. Relevant changes reconcile rebuilt details while
keeping an unchanged exact preview connected, preserving an expanded Source &
lineage disclosure and any still-declared panel target on the same item/language.
Approval references remain subject-specific and authority remains unverified.

Activity rows and overview buttons are keyed by current task/review identity.
Their displayed text updates in place, and review buttons resolve current queue
actions. Removed identities leave the maps; removing a focused activity row moves
focus to the activity heading. Explicit Refresh retries failed card/inspector
images in their existing elements, without refreshing frozen comparisons.

This reduces DOM and media churn. It still visits matching metadata during a
render and does not establish a delta protocol.

## Coalesced observations and bounded storyboard

The refresh queue permits one metadata read at a time. Polls join that read;
manual refresh bursts request at most one trailing forced read. A new manual
request during that trailing read can request another read, without overlap.
Reads have a 15-second abort deadline and failures preserve the last accepted
view. This deadline cancels only the metadata request, never workflow jobs.
Board pins must match, lower revisions are ignored and the observation basis
determines content invalidation. Refresh remains busy until its queue drains.

Both hosts attach a strong SHA-256 ETag to the exact serialized `state.json`
representation, including its revision. The browser sends `If-None-Match` only
for its last accepted tagged response. A matching 304 reuses that in-memory view
without downloading or parsing JSON. It still updates connection status; an
explicit Refresh still renders and retries failed visible previews. A 304 with
no accepted body or a mismatched tag is refused and clears the validator so the
next read requests a full representation. Untagged hosts remain compatible.

Windows observations run before validator comparison, using the existing 750ms
throttle and guarded journal reads. Unchanged bases reuse immutable serialized
bytes; responses borrow an `Arc` after releasing the observation mutex. Changed
content commits a new body, revision and validator together after the byte-limit
check. Conditional requests do not create a new freshness interval or hide
changed/recovery observations. Snapshot sessions compare their fixed body.
For pinned boards with no declared journal watches, Windows reuses its first
successfully serialized body without rebuilding the basis on later reads: those
sessions have no mutable metadata input. Media requests still verify their own
declared resources. Boards with watches retain the guarded observation path.
Capability/Host/Origin checks precede either path. Responses remain `no-store`;
the UI retains one observation in memory, without introducing persistent caching.
Media integrity checks and their response behavior are unchanged.

Both hosts use one metadata encoder for the sanitized JSON object. It hashes
the unstamped encoding for the basis, then appends a separately encoded small
object containing the basis and revision by replacing the closing brace. This
avoids serializing the full changed observation twice. Existing stamp fields and
nonobject input are rejected, and the final bound includes both stamps. The
basis retains its previous definition; JSON member order in the stamped response
is not an identity contract. The exact final response bytes determine the ETag.
Windows commits these bytes only after final size validation; snapshot sessions
use the same encoder for their fixed initial observation.

Watched Windows sessions also reuse the full projection when freshly validated
inputs match the last successful projection. The key covers sanitized task
observations and exact retained results/languages, including candidates retained
during observation errors. Every eligible refresh still opens and validates all
declared journals under the existing guards and shared byte budget; file counts
and modification times do not determine reuse. An unchanged key avoids board
conversion, candidate projection, full serialization and basis hashing. Changed
inputs commit their key and media bindings only after successful projection and
the response byte-limit check. Failure leaves the previous successful key intact.

Windows viewers build an exact unit-ID-to-position lookup from their pinned
unit order once. Returned picture projection uses it instead of scanning the
public unit array per output. Display IDs, scene order and lexical ID order do
not determine placement; a new viewer builds its own positions. Source ticket,
target/task validation and candidate ordering remain unchanged. The lookup is
bounded by the existing unit declaration limit and grants no asset selection.

Language options, scene navigation and workspace labels retain unchanged nodes
and focus. Scene buttons resolve current identities and expose their active
scope with `aria-current`.

The storyboard pages matching items in scene order, with at most 60 cards across
all scenes on a page. Scene counts explain partial pages. Search and overview
counts still use all matching metadata. Scene, language and search changes reset
the page; exact imported references and review/overview navigation reveal their
target page. Paging preserves selected playback. Observations clamp a removed
page, and disabled or hidden paging controls hand focus to a usable status/tab.
Collapsed scenes retain their lazy card behavior within the page.

This bounds storyboard DOM, not metadata transport, index construction, cue-sheet
DOM or every render pass. The host's existing declaration limits are unchanged.
A 3,000-item intercepted synthetic view probes browser behavior beyond the
native 2,048-unit declaration limit; it does not qualify native project scale.

## Next architectural increments

These are proposed follow-ups, not implemented guarantees. Deliver each with
focused qualification before broadening it.

Observation coalescing, stable headers and globally bounded storyboard paging
are implemented above. Remaining priorities:

1. **Measure remaining source and media work.** Storyboard and cue paging now
   bound ordinary visible item DOM; instantiated audition groups retain their
   playback exception. Conditional responses avoid unchanged JSON bodies. Host
   guarded journal reads, full changed metadata and
   audition-heavy observations still need their own budgets before
   further caching or windowing. Current paging does not establish episode-scale
   qualification.
2. **Share view capabilities across formats.** Keep exact assets, candidates,
   source context and observations common. Add format adapters for presentation
   labels, target navigation and media controls only where actual behavior
   differs. Avoid a speculative universal entity or action schema.
3. **Qualify catalogue handoff.** Reuse the reference resolver at the local view
   boundary when a trusted registration/launch contract exists. Tool enrollment,
   return navigation, public receipts and executable actions require their own
   upstream contracts; pasted private references do not provide them.

## Qualification

`node --test crates/reel-workflow-ui/tests/board-model.test.mjs crates/reel-workflow-ui/tests/board-observer.test.mjs`
exercises the domain modules without a browser or Rust build. Frozen fixtures check that
builders, resolution and indexing work without mutating board metadata; cases
cover exact assets, ambiguity, legacy identities, language clocks and cache
invalidation, page bounds/exact-target reveal, refresh coalescing and observation
ordering. The tests do not establish native source validity or media custody.

The browser suite runs those checks before real-host interaction tests. Native
Rust transport tests check capability scoping and JavaScript MIME types for the
new modules. Browser checks retain responsibility for playback, dialogs, focus,
clipboard, real returned media and desktop/narrow layouts. Windows execution
does not qualify the Unix-only snapshot transport tests.

The optional `npm run test:performance` browser command admits synthetic boards
through the native `check` and hosting commands, without intercepted metadata.
Five fresh contexts per profile measure 2,048 units with shared bilingual cues
or 2,048 monolingual cues. A long-text shared-cue variant checks transcript
sharing within the same native limits. A Windows profile adds a real returned-result
journal to the shared-cue board. It disables only the board's automatic polling
in the test browser and spaces manual reads beyond the 750ms host throttle, so
each measures guarded observation rather than throttle reuse. No metadata is
intercepted. Test-only decorators time the host's actual embedded
index and cue APIs; a fetch decorator separates body reading and JSON parsing.
No timing globals ship in the application. Deterministic budgets cover 60 cards,
zero never-opened cue groups, index reuse, body-free unchanged refreshes and no
repeat preview requests. Timings are diagnostics, with median, nearest-rank p95 and
maximum recorded separately. Native declaration admission is established for
these synthetic fixtures; real project assembly, native asset custody and other
platforms still require their own qualification.

The watched profile also times six changed full-response protocol reads per
context after its UI checks, alternating unexpected journal entries and repair
within the disposable fixture. Each read follows the throttle interval, verifies
a new revision, exact ETag and retained candidate, and leaves selected media
unchanged. These timings include native observation, encoding and loopback body
transfer, without UI rendering; they are reported separately from browser refresh.

A second Windows watched profile admits 32 synthetic journals with 32 returned
picture outputs each, targeting the last 32 of 2,048 units. It reuses explicitly
declared picture bytes with distinct logical identities and checks all 1,024
unselected candidates through recovery/repair, alongside the existing DOM,
transport and preview budgets. This is a bounded candidate-load fixture, not
qualification at the 128-watch/16 MiB limits or native asset custody.
