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
| `board-cues.mjs` | Bounded cue rows, references and audition reveal | Explicit current query data and view callbacks; no media lifetime ownership |
| `board-auditions.mjs` | One resident audition player and recent exact positions | Current language index, selected-audio pause boundary and view callbacks; no selected-clock seek or project writes |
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

`board-cues.mjs` reconciles current-language cue groups and audition rows by stable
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

`board-auditions.mjs` owns at most one resident audio element, independently of
cue-row lifetime. Candidate rows offer Listen to audition without allocating
media. Only that explicit action creates a player and requests playback. Switching
recordings saves the previous position, pauses and unloads its player, and
detaches it before mounting the next one. Up to 128 recent positions are retained
as plain exact-recording/preview/time values in memory, with oldest-entry eviction.
Returning to a saved recording offers Resume audition and restores its position
after metadata loads. No buffered media or detached player is retained as history.

Ordinary off-page cue groups are disposed, including their candidate controls.
Only the resident audition's group remains connected outside pages or filters,
with just its resident candidate row. It remains connected while paused as well
as playing. The bound is 60 visible cue groups plus at most one off-page group,
and one audition audio element, regardless of browsing history. Candidate controls
within a visible cue still cover all its declared candidates; this is not a
universal DOM-node or metadata bound.

The audition banner remains available across tabs and filters, with Show and
Pause/Resume controls. The owner reconciles exact identities on every new language
index, independently of visible rows. A language change or removed/changed/ambiguous
audition pauses and unloads its player and explains the interruption. Saved
positions are also discarded when their identity disappears, becomes ambiguous,
or changes preview. Restored and replacement recordings require a fresh Listen
action; observation changes never allocate or start substitute media. Position
history is current-language/session-local, never persistent storage.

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
throttle and guarded journal observations. Unchanged bases reuse immutable serialized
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

Both hosts share the metadata hashing/stamping path for the sanitized JSON
object. It hashes the unstamped encoding for the basis, then appends a separately encoded small
object containing the basis and revision by replacing the closing brace. This
avoids serializing the full changed observation twice. Existing stamp fields and
nonobject input are rejected, and the final bound includes both stamps. The
basis retains its previous definition; JSON member order in the stamped response
is not an identity contract. The exact final response bytes determine the ETag.
Windows commits these bytes only after final size validation; snapshot sessions
use the same encoder for their fixed initial observation.

For Windows responses, the encoder hashes the object prefix before its final
brace once. A cloned unfinished SHA-256 state plus the brace produces the basis;
the original unfinished state plus the actual comma and stamp produces the final
ETag. Neither digest changes definition, and no finalized digest is extended.
Commit therefore avoids a second full-body scan. Cached task encodings reserve
the maximum stamp growth within the existing 8 MiB allocation ceiling, avoiding
buffer growth/copy during final stamping. Hash state lives only for that encoding;
no digest-state history is retained. The Unix fixed-view transport still computes
its ETag from its final byte buffer.

Watched Windows sessions also reuse the full projection when freshly validated
inputs match the last successful projection. The key compares sanitized task
observations and the successful leased prefix identity of each watch, including
prefixes that own candidates retained during observation errors. It uses exact
structural equality, without encoding or hashing retained artifact metadata on
warm refreshes. Watcher order and declarations are immutable within the viewer;
each successful bound prefix uniquely owns its retained result and language
because its record bytes remain leased. Every eligible refresh still checks every
declared journal's exact entry set, live record leases and shared byte budget. Successfully
bound snapshots can then reuse replay as described below; file counts or
modification times alone never determine reuse. An unchanged key avoids board
conversion, candidate projection, full serialization and basis hashing. Changed
inputs commit their key and media bindings only after successful projection and
the response byte-limit check. Failure leaves the previous successful key intact.

When task observations change but successful leased prefixes do not, Windows
reuses one encoded public projection around its task-observation slot. Pinned
declarations, candidate results/languages, preview bindings and all other public
fields are unchanged under those identities. This skips full board conversion,
candidate rebuilding and static-field serialization; only the task map is
serialized into the cached prefix/suffix. Every key/value is originally encoded
through serde_json in the same map order as the full view. The slot is structural,
not found by searching JSON text, and private control-file bytes are never reused
as public JSON. The resulting unstamped bytes and final response bytes match the
full encoder exactly for the same view and revision.

A newly successful leased prefix takes the full projection path, even if its
returned artifacts ultimately remain the same. Template, resources and input key
are replaced together only after response validation. The viewer retains at most
one extra public encoding of less than the 8 MiB response limit, stored in boxed
byte slices without growth capacity; temporary replacement buffers can coexist
during a rebuild. No template history is retained. Every changed response still
assembles the full body, covers every unstamped byte in its basis hash, applies
stamps/final bounds and derives the exact final-byte ETag using the common
unfinished hash state described above. Snapshot hosts retain their fixed-view
encoding path and do not use this live optimization.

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

## Guarded journal replay reuse

Each Windows watcher retains one successful sanitized observation and its validated
record count alongside its existing record handles and last exact returned result.
The watcher belongs to one immutable watch/project in the pinned source. Record
handles deny write and delete sharing, including writes through hard links;
directory guards pin ordinary ancestors against rename/deletion. These live
leases preserve the identity and bytes of the admitted prefix for this viewer.

Every eligible refresh enumerates and sorts at most three journal entries,
requires the exact contiguous `00000.json` sequence, refuses rollback, pins any
new records and applies the shared 16 MiB record-size budget. Only after these
checks may an unchanged successfully bound prefix reuse its observation. Reuse
does not depend on file times, unguarded counts or a negative/error cache. It
avoids upstream filesystem reopening, JSON/chain/event replay, ticket digest
recalculation and returned-result cloning. No raw record bytes are retained as a
new cache. Existing candidates remain last-successful observations during errors.

Newly admitted records still use the original `Journal::open` and exact watch/
ticket/project binding checks. Its read-only `record_count()` must match the
guarded prefix before updating results or the success cache: an append between
the guard pass and upstream enumeration returns `board-journal-advanced` and
retries on the next eligible observation. A valid append after enumeration can
be observed next time; this does not change the existing refresh interval.
Malformed tails, entry errors, budget refusal and failed binding never advance
the successful snapshot. Dropping the viewer releases its leases and cache;
this optimization is Windows-only and grants no native custody authority.

Native qualification checks denied record writes/rename/delete, writes through a
hard link, directory rename, unexpected names within the count limit, valid
retention append, preserved malformed tails, a deterministic append between guard
and replay, rejected binding and byte-budget refusal before cache reuse.

## Opt-in host stage measurements

Windows `serve BOARD SHA256 --timings` adds a fixed-schema `Server-Timing` header
to each admitted metadata response, including HEAD, partial and 304 responses.
The default path has no diagnostic clock reads or retained timing samples. The
measurement object belongs to one observation request, outside immutable board
bytes, basis/revision/ETag calculation and the observation reuse key. Headers
contain only fixed labels, numeric durations/call counts and aggregate counts.
Capability/Host/Origin checks still precede observation; refused requests and
media routes do not expose these measurements. Snapshot hosts pass no timings.

| Stage | Measured boundary |
| --- | --- |
| `wait` | Acquiring the observation mutex |
| `guards` | Directory/entry checks, pinned record handles and shared byte-budget checks, including any newly guarded record reads |
| `journal` | Upstream `Journal::open`, including file reads, JSON parsing, chain/event replay and ticket validation |
| `binding` | Current watch/project/ticket/attempt binding checks |
| `inputs` | Building and exactly comparing sanitized task observations and successful leased prefix identities |
| `projection` | Successful-prefix comparison, with public board conversion, preview rewriting and candidate/resource rebuilding when needed |
| `encode` | Encoding new public fields or assembling cached public fields around encoded task observations, hashing the common object prefix and finalizing the unstamped basis branch |
| `commit` | Revision stamping, final byte bound, finalizing the stamped ETag hash branch and state publication; no second full-body hash scan |

Stages are disjoint. Total observation time includes these stages plus intervening
work, cloning/dropping temporary values and snapshot extraction; it excludes HTTP
request parsing, socket writes and browser work. Upstream journal reading and
validation are one stage because its public API owns both. `watches` counts
attempted watches; `record_bytes` is the accumulated admitted journal record-size
budget, not measured disk traffic or transferred response bytes. `journal_reuses`
counts successful bound snapshots reused only after that request's guards.
`projection_reuses` is one when a changed observation successfully encodes its
task map using the committed public template; it is zero on cold/new-prefix
rebuilds, unchanged responses, fixed reads and throttled reads.
Timings use
milliseconds rounded to three decimal places. Outcomes identify actual work:
`fixed`, `throttled`, `reused` after guarded validation, or `projected` for changed
inputs, including task-only updates through a cached public template. They do not
determine the HTTP status or artifact authority.

The five native performance profiles enable timings on Windows and report samples
by actual outcome. Each profile shares one host across its five fresh browser
contexts, so initial browser loads do not imply five cold host projections.
Deterministic budgets require every eligible refresh to guard every watch;
each healthy watch must either replay and bind or count a guarded snapshot reuse.
Guard-refused watches stop before replay/reuse, while other watches continue.
Cold fixtures require one replay and binding per watch. Unchanged post-throttle
fixtures require zero replay/binding calls and one journal reuse per healthy
watch, in addition to zero projection, encoding and commit calls. The existing
recovery/repair fixtures change entry errors rather than valid records, so their
healthy journals reuse snapshots while changed projections require one encode
and commit and report one `projection_reuses` hit. Cold observations report zero
projection reuses. Native tests compare cached and forced-full bytes, basis,
ETag, revision and resources through recovery, repair and valid append. Millisecond
values remain diagnostics rather than machine-dependent pass/fail thresholds.

## Next architectural increments

These are proposed follow-ups, not implemented guarantees. Deliver each with
focused qualification before broadening it.

The [integration and remaining product roadmap](board-integration-roadmap.md)
maps the next slices onto Folio's six milestones and records existing integration
boundaries. Bounded audition lifetime, guarded journal reuse, exact compact input
comparison, encoded public-field reuse and shared response-hash work are now
implemented locally and qualified in the dated evidence; they do not complete
the broader product roadmap. Next priorities:

1. **Qualify Folio / Octavo review handoff.** Define the exact producer binding
   between a Folio item/edition and a REEL board/reference. Reuse existing portable
   navigation and reference resolution, then implement registered launch/return
   for one concrete producer and a second-format fixture. Trusted local app
   bindings own launch configuration; catalog metadata remains declarative.
2. **Share view capabilities across formats.** Keep exact assets, candidates,
   source context and observations common. Add format adapters for presentation
   labels, target navigation and media controls only where actual behavior
   differs. Avoid a speculative universal entity or action schema.
3. **Keep performance qualification focused.** Add release-build and declared-limit
   evidence before further caching. Current fixtures do not establish full
   128-watch/16 MiB or episode-scale qualification. Tool enrollment, production
   receipts and executable actions retain their upstream contracts; review
   references alone do not provide them.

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

The interaction suite's audition-resource fixture uses 180 cues and 310 returned
recording identities over real host-served synthetic WAV bytes. Its sanitized
metadata is intercepted, so it qualifies browser lifetime rather than native
journal admission. It checks zero audition players before listening, at most
one afterward, at most 61 cue groups across repeated page cycles, paused and
playing off-page continuity, exact position restoration, 128-position eviction,
saved-preview invalidation, failure/retry recovery and hidden-recording removal.
An optional fixed pre-change module comparison measures retained DOM/player
counts on identical metadata. Private reports contain counts rather than heap,
decoder-memory or production latency claims; no runtime timing globals ship.
