# Project opening review — 2026-12-16

## CONSTELLATION CS-00 source closeout — 2026-12-17

The existing local audition/timing/guarded-replay/compact-input/public-encoding/
shared-hash work is preserved as the Wave 1 baseline. Fresh checks on Windows:
UI crate `cargo +1.99.1 fmt --check`, Clippy all targets with warnings denied,
and all-target tests pass (12 library, 14 board, 4 film tests; Unix snapshot-host
tests are platform-gated here). The shared workflow handoff suite passes all 9
tests. The 22 Node model/observer/timing checks and real Edge interaction suite
pass, including 60 visible groups plus one resident audition and one player.
No additional performance improvement is claimed from these regression checks.

The focused shared-hash closeout received a manual review by the
`review_closeout` agent with no actionable findings. Earlier Codex CLI review
failed with `model_not_found`; it was not retried or reported as a successful
automated review. Chronological sections below retain their own review and
measurement scope. Source qualification does not establish a deployed reader,
release-build performance, actual two-device media access or production adoption.

Scope: production board overview and declaration-only `inspect` command, based
on main `71c57e330dba0e0622b69f45e30a4881a4335d72`. This is a checklist review
using `.roles`, not human production approval.

## Editor

The overview places unresolved declarations and unselected candidates before
the existing scene board. Its links preserve unit/version identities and use
the selected language's cue clock. Navigation does not start playback, replace
selected recordings, or rewrite spans. The panel collapses to keep the visual
board accessible. The full source and selected designation remain unchanged
after candidate inspection in the browser fixture.

## Platform and audience

Desktop and 360px browser checks use the real Windows guarded host, fixture
artwork and bilingual test tones. Screenshots were inspected at both sizes;
no horizontal overflow was observed. Attention rows wrap on narrow screens,
tabs support arrow/Home/End keys, and refreshed attention rows retain focus.
Disconnect/reconnect preserves the existing view. Snapshot wording is checked
with an intercepted state response; native Unix execution remains unqualified
in this Windows session.

## Rights and provenance

`inspect` accepts an exact board pin and reads only bounded metadata using the
existing platform loader. Tests replace media and journal paths with absent
files and confirm successful inspection, wrong-pin refusal and unchanged board
bytes. The overview calls previews declarations; neither counts nor journal
retention imply verified availability, custody, authority or approval. Candidates
remain unselected. No generation, upload, execution, approval or adoption endpoint
was added. Local identity-bearing inspection output must remain private.

## Evidence and limits

- Windows workflow UI suite: 15 tests pass, including the new inspection test.
- Workflow UI formatting, Clippy with warnings denied, and JavaScript syntax pass.
- Repeatable Playwright checks cover real media, language clocks, candidate
  navigation, keyboard tabs, missing declarations, unavailable preview requests,
  reconnect, attention focus and snapshot wording.
- Source-host transport and journal execution semantics are unchanged.

No disagreement was found among these scoped checklist lenses. Full real-project
multi-scene qualification, macOS/Linux browser execution, native media integration,
and the integrated production acceptance gates remain separate work.

## Navigation follow-up

The same lenses were applied to search, card sizing and collapsible scenes.
Editor: scene and cue filtering follows declared spans, while selected audio
continues on its existing language clock through searches. Overview links reveal
the exact referenced unit/version even when filters or collapsed scenes hide it.
Platform/audience: desktop and 360px checks cover comfortable/compact sizing,
accent-insensitive multiword search, empty results, keyboard scene toggling,
temporary search expansion and collapsed state across observation refresh.
Rights/provenance: filters and size/collapse preferences are held only in the
viewer; the pinned board is unchanged, and candidates remain visibly unselected.

The browser fixture now has two synthetic scenes and separate cue identities
which explicitly reuse generated test media. It also checks discovery of a new
journal-returned candidate by its label. This exercises the navigation contract;
it does not qualify real-project multi-scene projection or adoption. Collapsed
scenes omit card DOM/media elements, and cue/unit/candidate maps replace repeated
full-array lookups in playback and browsing. No production-scale timing benchmark
has been performed, so no numerical speed claim is made.

Shot inspection now updates focus and the inspector while retaining the existing
board cards. A version change replaces only the affected card. Browser checks
assert neighboring card identity is preserved and keyboard focus remains on the
chosen version button. This avoids re-creating unrelated previews during routine
inspection without changing source selection or playback.

## Picture comparison follow-up

Editor: the existing inspector opens two versions of the same cel/page in a
larger dialog. Selected, historical and unselected candidate labels remain
explicit, and each preview is contained without cropping. Comparison selectors
change only their own panels, while selected cue playback and the inspected
version remain unchanged. This is picture comparison; spoken recording audition
continues to use the existing independent audio controls.

Platform/audience: desktop and 360px screenshots are inspected. Narrow screens
stack the two references and retain the close control while scrolling. Native
dialog behavior supplies keyboard focus containment and Escape; checks cover
focus return even after observation refresh replaces the original opener.

Rights/provenance: comparison captures immutable viewer references and language
at opening. A synthetic journal retention update produces a notice while leaving
the comparison's original image elements and copied review reference intact.
Each side exposes the exact asset identity and a scoped review reference; no
approval, selection, custody, provider, or adoption operation is added. Reopening
is explicit when the user wants newer observations. Technical acceptance here
remains separate from any creative decision or production approval.

## Review queue follow-up

Editor: the overview's same references form an ordered, language-scoped
navigation queue. Filters separate unselected candidates, absent preview/version
declarations, and journal observations. Previous/Next changes only the viewed
reference, using existing language-local spans. A shortcut opens the same picture
comparison. No reviewed/completed flag or creative decision is inferred from
visiting an item.

Platform/audience: desktop and 360px screenshots are inspected. Sticky controls
wrap on narrow screens, expose queue position and language, disable at list ends,
and retain a usable focus target. Language changes exit the queue. Browser checks
cover filtered/empty lists, task/cue/unit navigation, comparison focus return,
and leaving an empty queue.

Rights/provenance: queue position follows the stable reference key rather than
its array offset. A real synthetic journal candidate inserted before the current
item changes the count without silently moving the inspector. A filtered-out or
removed current item is labeled outside the queue; the viewer does not skip it,
mark it reviewed, restart work, or write a decision. Filters and queue position
remain in memory only, and the fixture's exact board bytes stay unchanged.

## Combined comparison references — 2026-12-17

Editor: one copy action captures the two displayed versions and their shared
story identity, language and declared clock span. Changing either side updates
that pair; later observations preserve the original comparison snapshot.
Platform/audience: denied clipboard access exposes selectable JSON, and changing
a side replaces the old fallback rather than leaving stale review text available.
Rights/provenance: the versioned reference contains exact asset identities,
designations, source commit, board pin and observation basis. It excludes preview
URLs and filesystem/journal locations. It remains identity-bearing private review
context, with no decision, approval, selection, custody or public receipt claim.

## Code review closeout — 2026-12-17

`codex review --uncommitted` exited before reviewing because the configured CLI
model was unavailable for the account. No account configuration was changed and
no automated clean-review result is claimed.

Manual code review found one actionable focus issue: a live observation replaced
focused inspector/version and shot-title controls with the page body. The fix
captures stable scene/unit/version focus identities around a full render, restores
the corresponding control, and falls back to a visible board control if necessary.
The dialog retains its own focus handling. Two simultaneous synthetic real-host
viewers now check inspector-chip and shot-title focus through actual journal
advance/retention observations. Manual recheck found no remaining actionable issues.

The Windows Rust suite, focused host/metadata tests, formatting, Clippy, JavaScript
syntax checks and synthetic browser checks pass. This remains local component
qualification; no production adoption, publication, real generation or upstream
integration gate is closed by this checkpoint.

## Reference reopening — 2026-12-17

Editor: pasted review references return to exact versions and declared clock
context. Single references reveal the item's language and target; picture pairs
open in their own language without changing background playback or filters.
Missing or changed versions are refused rather than replaced by the selection.
Platform/audience: the paste dialog has bounded input, fixed explanatory errors,
Cancel/Escape, focus return and a 360px layout. Browser checks cover round trips
and refusals, including removed versions and ambiguous legacy identities.
Rights/provenance: validation compares all supplied identity/clock fields against
current board declarations and accepts no URLs or paths from input. New copies
include stable unit IDs and board pins. Old single copies must resolve uniquely.
An earlier comparison basis remains an unverified origin declaration; opening
requires exact current asset/designation matches, and newly copied context uses
the current observed basis. No historical authority, selection, approval, decision,
generation, provider request or project write is implied by opening a reference.

Manual code review found no actionable issues in identity resolution, dialog
lifecycle, reference transport, or language isolation. The earlier automated CLI
review failure remains unresolved; no automated clean-review result is claimed.


## Recording references — 2026-12-17

Editor: cue-sheet controls copy and reopen exact selected takes and returned
recordings through `reel.workflow-cue-reference.v1`. The recording asset is
separate from the selected-take/sample-clock context; returned recordings also
identify their observed task. Opening clears conflicting scope/search, reveals
the cue language and exact recording, pauses players and focuses its copy control.
It neither selects an audition nor seeks the selected take with audition timing.
Platform/audience: recording controls retain keyboard focus through rerenders;
clipboard denial provides selectable JSON. Desktop and 360px screenshots were
inspected. Missing, changed and ambiguous auditions and changed selected clock
context are rejected without navigation. Rights/provenance: references omit
transcript text, preview capabilities and paths; they use current sanitized
metadata and the original board pin, with no supplied URL fetches or writes.

Qualification: 15 Rust tests passed (2 library, 9 board, 4 film), as did formatting,
Clippy with warnings denied, JavaScript syntax and the synthetic Edge browser
suite. The browser suite now prepares a synthetic speech journal before pinning
the board, imports a real two-second returned WAV, and checks playback isolation
from the six-second selected take. Removed/duplicate observation checks use
intercepted sanitized states, distinct from real-host journal qualification.
Manual closeout review found no actionable findings. The previously attempted
`codex review --uncommitted` remains unavailable because the configured CLI model
returned `model_not_found`; it was not retried and no automated clean result is
claimed. This is local component qualification only.


## Board domain boundaries — 2026-12-17

The browser now imports DOM-free modules for reference construction/resolution
and language-local query indexes. The UI captures current board context and owns
navigation, rendering, dialogs, clipboard and playback; the domain modules own
no I/O or selection effects. The current-observation cache reuses declared
language projections and drops all prior projections when the basis or board pin
changes. It accepts no undeclared language keys. Both native hosts expose fixed
embedded module routes under their existing session capability.

Editor lens: reference schemas and language-specific selected/audition clocks
remain unchanged. Platform/audience lens: shared query logic has direct tests,
and the browser suite still checks real previews, narrow layout and focus.
Rights/provenance lens: extraction retains exact identity checks, ambiguity
refusal and sanitized metadata boundaries; imports do not introduce dynamic
record-authored code loading, media scans or project writes.

Eight DOM-free Node tests pass, covering reference round trips/refusals,
nonmutation with frozen fixtures, shared format identity behavior, language-local
search and cache reuse/invalidation/eviction. The 15 Windows Rust tests,
formatting, Clippy with warnings denied and JavaScript syntax checks pass. Native
host tests check the new modules' JavaScript MIME and capability scope. Unix-only
snapshot route tests were extended but were not executed on Windows.

The expanded Edge suite passes against the rebuilt host. During qualification,
a late duplicate-audition check intermittently timed out. The paste helper
previously observed `dialog.open === false` before the queued close handler
finished its reference navigation, allowing the next language change to race
that handler. It now registers a close promise before submitting and waits for
the application handler; failure screenshots and synthetic structural diagnostics
also improve investigation. Manual closeout review found no actionable issues.
The earlier `codex review --uncommitted` model-not-found failure remains; no
automated clean-review result is claimed.

## Persistent audition playback — 2026-12-17

The cue-sheet DOM now belongs to `board-cues.mjs`, with explicit current query
context and view/selected-audio callbacks. Stable cue/language/semantic/task/exact
artifact identities retain existing audition elements and buffers. Display labels
and artifact property order do not change playback identity. Selected-clock
context updates refresh copied references independently of audition media.
The selected dock's identity now also includes exact take, sample clock and
preview, so a changed subject at the same URL pauses/resets that dock.

Editor lens: actual audition playback survives a real synthetic journal retention
observation, filtering, scene changes and tab switches with zero additional media
requests or load events. Hidden groups remain connected, and a visible banner
provides Show and Pause/Resume controls. Returned audio never drives selected-take
sample timing. Platform/audience lens: exact rows and copy controls retain focus;
retirement restores focus to an explained status. Both desktop and 360px banner
layouts are inspected. Rights/provenance lens: removed, replaced, missing-preview
or ambiguous identities pause/unload old media and never autoplay replacements.
A language change retires the previous language's players. Records remain bounded
to the current language's declared cues/candidates, including previously visible
filtered rows; removed identities are disposed rather than kept as history.

Qualification includes 9 DOM-free Node tests, the 15 Windows Rust tests,
formatting, Clippy with warnings denied, JavaScript syntax and the expanded Edge
suite. Real-host checks use a two-second returned WAV, hold its native journal in
synthetic pending state, then resume retention while it plays. Intercepted
sanitized observations separately exercise insertion/reordering, changed labels,
selected-clock reference refresh, missing previews, changed exact assets,
ambiguity and same-URL selected-take changes. State-preserving moves use native
`Element.moveBefore`; older browsers explicitly pause affected active media on
reorder instead of claiming uninterrupted playback. Unix-only snapshot module
route tests are extended but not executed on Windows.

Manual closeout review found no actionable issues. The earlier automated
`codex review --uncommitted` model-not-found failure remains; no automated clean
review is claimed. These are local playback and component qualifications; broad
section-level invalidation, large-project windowing and upstream integration
remain separate increments.


## Targeted storyboard and activity updates — 2026-12-17

Scene groups, shot cards, activity rows and overview buttons retain stable DOM
identity across observations. Cards update metadata, preview badges, version
controls and exact picture previews independently. Adding an unselected version
or changing a task label keeps the existing selected image connected. Collapsed
and filtered cards are still disposed; retained scene summaries remain lazy.
Handlers resolve current unit/review identities before acting, preventing stale
captured metadata after an in-place update.

The inspector uses explicit displayed/reference dependencies to skip unrelated
updates. Relevant changes stage new details and reconcile them around an
unchanged exact preview. Source disclosure state and a still-declared panel target
survive updates of the same item/language. Related approval evidence invalidates
the details, while viewing a different exact version does not inherit it. Activity
text updates in its existing row; removing a focused row restores focus to the
activity heading. Explicit Refresh retries failed visible board/inspector images
in their existing elements, leaving frozen comparison snapshots alone.

Editor lens: actual synthetic journal advance/retention preserves current shot
and inspector controls. Platform/audience lens: retained nodes avoid repeat image
requests and preserve disclosure/focus state. Rights/provenance lens: copied
references use current exact metadata and evidence remains subject-specific,
with no selection, approval or authority inference from in-place rendering.

Qualification: 9 Node model checks, 9 focused Windows board/host Rust tests, a
rebuilt guarded host, JavaScript syntax and the expanded Edge browser suite pass.
The browser checks retain picture/inspector/version/activity/overview elements
through real journal updates with zero repeated selected-picture requests.
Intercepted sanitized updates separately verify current-data navigation and
reference copying, changed evidence without image replacement, later-candidate
viewing without approval transfer, updated task focus and focused-row removal.
Refresh recovers a request-time failed preview using its original image element.
Manual closeout review found no actionable issues. The earlier automated
`codex review --uncommitted` model-not-found failure remains; no automated clean
review is claimed.

This reduces DOM/media churn without changing source transport. Rendering still
visits visible metadata; observation coalescing, header-control reconciliation
and large-project windowing remain explicit follow-ups.

## Coalesced refresh and bounded storyboard — 2026-12-17

`board-observer.mjs` now serializes metadata reads and separates pin/revision/basis
acceptance from UI effects. Polls join an active read; manual bursts schedule one
trailing forced read. A 15-second metadata deadline preserves the last view and
never cancels workflow jobs. Refresh exposes busy state through the entire drain.
Language options, scene buttons and workspace labels retain unchanged nodes;
scene navigation exposes its active scope.

Storyboard paging bounds card DOM to 60 items globally across scenes. Search and
counts still cover matching metadata. Imported exact references and overview or
review targets reveal their page. Page changes preserve selected playback; scene,
language and search changes reset the page. Shrinking observations clamp the page
and restore focus when its pager becomes hidden or disabled.

Editor lens: off-page exact references remain reachable without changing asset
selection or selected-take clocks. Platform/audience lens: retained header focus,
page status, keyboard fallback and the wrapped 360px pager were checked.
Rights/provenance lens: stale revisions and changed board pins cannot replace the
accepted view; frozen comparisons and current exact-reference validation remain
intact. These are engineering lenses, not human approvals.

Qualification: 16 DOM-free Node tests and the expanded Edge browser suite pass
against the rebuilt Windows guarded host. A held metadata response plus 20 manual
clicks produces exactly two reads with maximum concurrency one. Native changes
are limited to explicit embedded module routes; 9 focused Windows board/host
tests, formatting, Clippy with warnings denied, syntax and diff checks pass.
Unix-only snapshot route tests are updated but were not executed on Windows.

The optional comparison uses pre-paging commit
`f3adbe2e3422815ee06d6e01494a1e7c98d8ee9d` with identical intercepted sanitized
3,000-item metadata and real guarded preview routes. The final single run measured
3,000 cards / 48,217 DOM nodes / 747 ms before and 60 cards / 1,172 nodes / 237 ms
after. Earlier runs varied; these timings are illustrative, not production latency
guarantees. The intercepted view exceeds the native 2,048-unit declaration limit
and does not qualify native loading or episode-scale operation. Metadata transfer,
index construction and cue-sheet work still cover the declared board. Browser
checks also cover full-data search, final-page exact reference reveal, page
removal/focus, 100 small scenes, collapse/expand, playback and narrow overflow.

Manual closeout and incremental focus-path review found no actionable findings.
The earlier `codex review --uncommitted` attempt failed with `model_not_found`;
it was not retried and no automated clean-review result is claimed. Private
screenshots and metrics remain in ignored `.local` artifacts. This change is
local component qualification, with no upstream integration or publication.

## Native-limit profiling and deferred cue mounting — 2026-12-17

Added `npm run test:performance` with two native-admitted synthetic profiles:
64 scenes / 2,048 units with four shared bilingual cues, and the same unit count
with 2,048 monolingual cues. Each board passes the actual native `check` and
hosting commands. Metadata is not intercepted. Explicit fixture bindings reuse
synthetic artwork and test tones; artificial one-sample spans probe viewer costs,
not film assembly or creative timing. Five fresh contexts per profile record
median, nearest-rank p95, maximum and sample count. Host/OS caches may warm.

Test-only decorators wrap the actual embedded index and cue APIs. A fetch
decorator separates body reading and JSON parsing using `text()`/`JSON.parse()`;
its instrumented costs are not an unmodified `response.json()` measurement.
There are no shipped timing globals or debug controls. The harness asserts
structural budgets: 60 initial cards, no never-opened cue DOM, at most two initial
preview requests, zero extra preview requests on unchanged manual refreshes
before/after cue mounting, and reuse of the language index. It measures first
usable view, decoded metadata bytes, headers/body/parse, indexing, cue reveal,
subsequent rendering, hidden/mounted refresh and filtered search separately.

Profiling exposed eager construction of the hidden cue sheet. It now mounts only
on first reveal with the current language/index/filters. Once mounted, it still
reconciles while hidden, retaining existing audition playback and exact retirement
checks. The 2,048-cue profile's initial DOM fell from 17,604 nodes in the preceding
five-run baseline to 1,220 in all five final runs. First opening still creates
17,604 total nodes; its final median synchronous cost was 19.8 ms, with 19.5 ms
inside cue rendering. This defers work rather than claiming bounded mounted cues.
Overall navigation timings varied between batches, so no end-to-end speedup is
claimed. The shared-cue profile retains its large selected marker strip.

Final medians: initial index construction 11.8 ms (shared) / 15.8 ms (many cues);
cached access rounds to 0 ms at browser timer resolution. Unchanged observations
still carry 1,482,976 / 2,084,243 decoded metadata bytes. These diagnostic values
point to conditional observation transport as the next architectural target.
They are Windows/Edge synthetic evidence, not production latency guarantees,
native custody qualification or macOS/Linux execution evidence. Numeric reports
remain under ignored `.local` artifacts without URLs, paths or source text.

Editor lens: direct recording references and overview navigation can reveal an
unmounted cue sheet; selected clocks and asset choices are preserved. Platform/
audience lens: first reveal respects current filters and opposite-language
recording imports, including focus and paused playback. Rights/provenance lens:
deferred DOM introduces no new asset resolution, authority or execution behavior.
The roles are review lenses, not human approvals.

Qualification: rebuilt Windows host, 16 Node checks, the expanded Edge interaction
suite and both five-run native performance profiles pass. Syntax and diff checks
pass. Manual closeout review found no actionable findings. The earlier
`codex review --uncommitted` CLI failure (`model_not_found`) remains; it was not
retried and no automated clean-review result is claimed.

## Conditional observation transport — 2026-12-17

Both hosts now expose a strong SHA-256 ETag for the exact serialized observation,
including its revision. `If-None-Match` is considered only after capability,
Host/Origin and method parsing. The Windows host refreshes guarded journal
observations on the existing 750ms schedule before comparing validators. It
reuses immutable serialized bytes for unchanged bases and releases its state
mutex before writing borrowed `Arc` bytes to the socket. Changed metadata commits
body, revision and validator together after the existing size bound. Snapshot
metadata remains fixed and does not begin observing journals.

A matching response is 304 with no payload, an exact ETag and the full
representation's Content-Length as permitted by HTTP. Conditional evaluation
precedes range handling. Responses retain `Cache-Control: no-store`; media and
static-resource behavior remain unchanged. The shared loopback parser exposes
the bounded conditional header, rejects duplicate validators and supports weak
comparison, validator lists and wildcard matching for GET/HEAD.

The browser sends only its last accepted observation's tag. Stale revisions and
wrong board pins cannot install a validator. A matching 304 reuses in-memory data,
restores connection status after a failed read and still allows explicit Refresh
to rerender and retry failed images. An unsolicited or mismatched 304 preserves
the last view, clears the tag and requests a full representation next time.
Untagged full observations still work. No persistent or cross-session cache is
introduced, and frozen comparisons retain their captured context.

In both five-run native-admitted profiles, each viewer received one full JSON
body followed by six unchanged, body-free manual refreshes. The shared-cue and
2,048-cue full bodies remain 1,482,976 and 2,084,243 bytes respectively; each
unchanged refresh now transfers zero JSON body bytes and does no JSON parsing.
HTTP headers still transfer, host observation/basis construction still runs on
its prior schedule, and changed state transfers in full. Initial previews stay
at two requests and unchanged refreshes add none before or after cue mounting.
These are synthetic Windows/Edge measurements, not general latency guarantees.

Editor lens: actual journal candidate updates invalidate the tag without
changing selected assets or clocks. Platform/audience lens: connection recovery,
first-read/mismatched 304 fallback, retained focus/playback and failed-preview
retry are exercised. Rights/provenance lens: response tags cover sanitized bytes
behind the existing scoped session; no paths, source text or capabilities enter
committed reports. The role lenses are not human approvals.

Qualification: all 16 Windows UI Rust tests, one focused shared-parser test,
11 editor-host regression tests, 16 Node checks, the full Edge interaction suite
and both five-run performance profiles pass. Formatting, Clippy with warnings
denied and JavaScript syntax/diff checks pass. Unix-only snapshot conditional
tests were added and manually reviewed, but were not executed on Windows.
Manual closeout review found no actionable findings. The earlier
`codex review --uncommitted` CLI failure (`model_not_found`) remains; it was not
retried and no automated clean-review result is claimed. Private numeric
artifacts remain under ignored `.local`; no publication or upstream integration
qualification is implied.

## Paged cue sheet with persistent auditions — 2026-12-17

`board-cues.mjs` now owns a 60-cue page and uses the existing DOM-free page slice
helper shared with the storyboard. Language, scene and search changes reset the
page; observations clamp it, and tab switches preserve it. Imported recording
references, overview actions and Show audition reveal the exact target page.
Pager controls expose counts/status and restore focus to the status or supplied
tab when a control becomes disabled or hidden.

Ordinary off-page cue groups are disposed rather than accumulated. Instantiated
audition groups remain connected and hidden outside the page/filters, preserving
playing and paused elements and positions. They continue reconciling against the
current language observation: removed, changed or ambiguous recordings still
retire; an empty off-page group is then disposed. This is a 60-visible-cue bound
plus retained audition groups, not a universal bound on DOM nodes or media.
The component receives its pager and fallback tab explicitly and exposes reveal
and visibility operations; it does not navigate selected-take clocks itself.

Editor lens: actual returned WAV playback survives leaving its cue page with no
new load, and Show audition returns to the same player/focus. Exact recording
imports and overview actions reach the last page. Platform/audience lens: page
bounds, language/scene/search reset, selected playback continuity, tab visibility,
disabled-control focus and page removal are checked. The wrapped 360px pager was
visually inspected. Rights/provenance lens: off-page auditions remain subject to
exact current-identity retirement, and imported references do not select assets,
seek auditions or infer approval. These roles remain engineering lenses.

The final five-run native-admitted 2,048-cue profile renders 60 cue groups with
1,704 total nodes after opening, versus 2,048 groups / 17,604 nodes in the previous
profile. Median synchronous first reveal is 2.5 ms (2.2 ms inside cue rendering),
versus approximately 20 ms in the preceding batch. Subsequent cue renders have
a 1.3 ms median in this run. Timings are local instrumented Windows/Edge
diagnostics, not production latency guarantees. Full metadata/index and selected
marker work remain; instantiated audition groups retain their documented bound
exception. Each viewer still receives one full metadata body followed by six
body-free unchanged refreshes and zero repeat preview requests.

Qualification: rebuilt Windows host, 16 Node checks, the expanded Edge interaction
suite and both five-run native performance profiles pass. The separate 130-cue
intercepted navigation fixture reuses real host audio but retargets sanitized
copies; it does not qualify native journal-to-cue binding for those copies.
JavaScript syntax and diff checks pass. No Rust transport or model logic changed.
Manual closeout and the small explicit-tab follow-up review found no actionable
findings. The previously attempted `codex review --uncommitted` remains unavailable
with `model_not_found`; it was not retried and no automated clean result is
claimed. Private screenshots/metrics remain under ignored `.local` artifacts.

## Selected marker pages and fixed-metadata reuse — 2026-12-17

The selected recording's marker strip now belongs to `board-markers.mjs`, with
current cue metadata, selected sample position and an explicit seek callback.
It renders at most 60 semantic-keyed marker buttons using the shared page helper.
Unrelated observations preserve nodes and focus. Changed word/sample/rate data
updates in place, and clicks resolve the current semantic marker before passing
its current sample to the UI's selected-recording clock. Missing previews disable
seeks. Cue/language changes reset the page; removed pages clamp and restore focus
to the status or supplied recording control.

Binary marker lookup preserves the previous last-at-a-tie rule over validated
ordered samples. Time updates visit only rendered buttons, without allocating a
full filtered-marker list. Page browsing preserves playback. Show current marker
reveals/focuses the playhead's page without seeking or starting audio; playback
does not automatically move the browsed page. The marker component receives no
audition clock and owns no media lifecycle. Both hosts expose its module through
an explicit embedded resource under the existing session capability.

Windows boards with no declared journal watches now reuse their first successful
serialized observation without rebuilding the basis on later requests. Their
pinned declarations have no mutable metadata input. Declared media still follows
its independent verification path; watched boards retain guarded journal reads
and the existing 750ms observation throttle. Session/Host/Origin checks and exact
metadata validators continue to apply to every HTTP request.

The five-run native shared-cue profile now has 60 selected marker buttons and
1,348 initial DOM nodes, down from 1,024 buttons / 3,271 nodes in the previous
profile. Opening its two visible cue groups gives 1,364 nodes. The many-cue profile
has one selected marker and 1,229 initial / 1,709 opened nodes. Both still receive
one full metadata body followed by six unchanged body-free refreshes, with zero
repeat preview requests. Timings remain diagnostic Windows/Edge measurements;
no end-to-end speed or watched-journal polling improvement is inferred from
these fixtures without watches.

Editor lens: actual selected WAV playback continues across marker pages, current
marker reveal preserves time/paused state, and clicked sample positions follow
updated metadata. A 24kHz-to-48kHz observation check exercises current rate
conversion and the selected dock's pause/reset behavior. Platform/audience lens:
retained focus, disabled controls, page shrink, language reset and the wrapped
360px marker controls are checked and visually inspected. Rights/provenance lens:
artificial intercepted marker words/rates test UI behavior, not native film
alignment or custody. No marker navigation selects assets or seeks auditions.

Qualification: rebuilt Windows host, 17 Node checks, 10 focused Rust board/host
tests, Clippy with warnings denied, formatting, syntax/diff checks, the expanded
Edge interaction suite and both five-run native profiles pass. Native host tests
check MIME and capability scope for the new module. Unix-only snapshot module
route checks are updated but were not executed on Windows. Manual closeout review
found no actionable findings. The earlier `codex review --uncommitted` CLI
`model_not_found` failure remains; it was not retried and no automated clean-review
result is claimed. Private artifacts remain under ignored `.local`.

## Watched-board projection reuse — 2026-12-17

Windows observations now validate journals first, then compare a digest of
sanitized task observations and exact retained results/languages against the
last successful projection. Matching inputs reuse the existing body, basis,
revision, validator and media bindings without converting or serializing the
full board. The existing 750ms throttle, guarded journal reopening, ticket
binding and shared 16 MiB observation budget remain. Counts and mtimes do not
authorize reuse. Changed inputs build media bindings separately and commit
them and the input key only after successful projection and response bounds.

The native HTTP regression now crosses the throttle before checking unchanged
bytes, introduces unexpected journal entries, verifies a new recovery response
with the exact previous candidate still present, checks unchanged recovery 304s,
then repairs the journal and verifies a newer restored observation. Selected
assets remain unchanged throughout.

The native browser benchmark adds a Windows shared-cue board with an actual
returned-result journal and an admitted output target. Review identified that
automatic polling could overlap an 800ms manual-refresh delay and make a
supposed post-throttle measurement use the throttle. A test-only wrapper now
suppresses only the known 2-second board poll for this profile, leaving request
deadlines intact; reports explicitly record the isolation. Each of six measured
manual reads follows an unmeasured 800ms wait. The two fixed-board profiles keep
normal polling. This qualifies one small synthetic watch, not maximum watch
counts/bytes, episode-scale assembly or native custody.

Against a copy of the preceding committed Windows binary, the isolated five-run
watched profile's median hidden refresh falls from 196.4ms to 39.9ms, and mounted
refresh from 203.4ms to 37.7ms. Their nearest-rank p95 values are 287.3/111.4ms
and 254.7/228.4ms respectively (15 samples each); automation and OS scheduling
remain part of these instrumented local Windows/Edge timings. Each context
receives one 1,483,686-byte full body and exactly six body-free 304s, with no
repeat previews and one language-index build. DOM counts remain unchanged.
No production latency guarantee or improvement to initial full-board transfer
is inferred.

Qualification: all 16 Windows UI Rust tests pass (`cargo test --all-targets`),
along with Clippy with warnings denied, formatting, 17 Node checks, the full
Edge interaction suite, and all three five-run native performance profiles.
JavaScript syntax and diff checks pass. Unix-only snapshot tests do not execute
on Windows. Manual closeout review has no remaining actionable findings after
the benchmark fix. The earlier `codex review --uncommitted` CLI failure with
`model_not_found` was not retried; no automated clean-review result is claimed.
Before/after diagnostics remain private under ignored `.local` artifacts.

## Shared normalized search sources — 2026-12-17

Language indexes now normalize each item's own fields and each cue's text once.
Item/cue search documents reference those strings instead of repeatedly joining
and normalizing linked transcripts and item fields. The DOM-free matcher applies
AND across the existing whitespace-delimited tokens, allowing different tokens
to match different sources. Accent/case folding, language-specific versions,
scene fields, cue-only recording candidate labels and exact reference behavior
remain. A new basis/pin still discards all language indexes; updated narration,
version labels and candidate labels enter the new index without retaining old
search terms.

A native-admitted 2,048-item shared-cue profile adds 11,500-byte synthetic text
per cue, within existing control/text limits. It checks a query spanning a shared
transcript and item identity, with unchanged paging, playback, preview and
conditional metadata budgets. The test-only source-character metric counts
distinct normalized strings reachable from search documents; it is not a browser
heap/retained-byte measurement. Its cost is excluded from index timing. This
fixture's normalized source characters must fit within its manifest byte count.

Against a copy of the preceding committed binary, the five-run long-text
profile decreases from 23,041,022 to 233,750 normalized source characters. Median
index construction decreases from 209.6ms to 6.3ms; p95/max decreases from
215.1ms to 6.9ms. First usable view median is 454.6ms before and 244.6ms after
(p95/max 627.0/452.6ms). These are instrumented local Windows/Edge diagnostics,
not production latency or heap guarantees. The ordinary shared-cue and
many-cue profiles also preserve their DOM and transport budgets. Host journal
validation, initial metadata transfer and native declaration limits are unchanged.

Qualification: rebuilt embedded Windows host, all 18 Node model/observer checks,
the full Edge interaction suite and all four five-run native performance profiles
pass. Model checks cover token matching across sources, language/candidate
isolation, shared long text and current/previous observation search terms.
Syntax and diff checks pass. No Rust transport/model logic changed; Rust protocol
tests were not repeated for this JavaScript-only slice. Unix browser behavior
was not executed locally. Manual closeout review found no actionable findings.
The earlier `codex review --uncommitted` CLI `model_not_found` failure was not
retried; no automated clean-review result is claimed. Private before/after
artifacts remain under ignored `.local`.

## Single-encoding metadata responses — 2026-12-17

The shared metadata boundary now encodes each sanitized object once, preserving
those unstamped bytes for the basis hash. It encodes only the small basis/revision
stamp separately and replaces the original closing brace to append its fields.
Windows changed observations and Unix snapshot construction use the same helper.
The basis definition is unchanged; final JSON member order can change, and the
ETag continues to hash the exact final representation. No mutable source input
is skipped, and Windows commits response bytes, basis, revision and input reuse
state only after the final response bound succeeds.

The helper rejects nonobjects and existing stamp keys. Shared unit tests cover
empty objects, nested/escaped Unicode payloads, exact unstamped hash coverage,
payload preservation, maximum-width revisions, exactly 8 MiB final responses,
and rejection one byte over the bound including stamps. Native HTTP tests now
recompute the basis after removing stamps from initial, returned-candidate,
recovery and restored responses, alongside exact ETags and conditional framing.

The Windows watched benchmark now reports a separate changed-response protocol
series after its UI checks: six post-throttle requests per fresh context, toggling
unexpected entries and repair within its disposable journal. Thirty samples
require full 200 bodies, strictly increasing revisions, exact digest ETags and
the retained candidate beside unchanged selected artwork. The timer includes
native observation, encoding and loopback body transfer through the request
client; it excludes artificial waits, response assertions/JSON parsing and UI
rendering. Unchanged UI budgets are evaluated separately before this series.

Against a copy of the preceding committed binary, the changed-response series
decreases from a 202.3ms median to 158.2ms over 30 samples in five contexts.
Nearest-rank p95 decreases from 235.8ms to 176.5ms, and maximum from 238.0ms to
176.7ms. These are local instrumented Windows/Edge diagnostics for one small
journal and a 2,048-item synthetic board, not production latency guarantees.
Response sizes vary with task state and revision width; unchanged UI reads still
transfer their body once per context, followed by six body-free 304s and no
repeat previews. Full JSON transfer and guarded journal work remain.

Qualification: 15 focused Rust library/board tests pass, including the three
new shared encoder cases; Clippy with warnings denied, formatting, 18 Node
checks, the full Edge interaction suite and all four five-run performance
profiles pass. JavaScript syntax and diff checks pass. The Unix snapshot caller
uses the helper, but Unix-only host tests were not run on Windows. Manual
closeout review found no actionable findings. The earlier
`codex review --uncommitted` CLI `model_not_found` failure was not retried; no
automated clean-review result is claimed. Private metrics remain ignored under
`.local`.

## Indexed returned-picture placement — 2026-12-17

Windows viewers now build a bounded exact unit-ID-to-ordinal map from pinned
unit order once. Returned picture outputs resolve through that map instead of
scanning every public unit for each candidate. The JSON unit array still follows
the pinned source order; display IDs and lexical ID order are irrelevant.
Candidate task/output ordering, exact media bindings, source validation and
selection behavior are unchanged. A new viewer builds a new lookup for its pin.

The shared synthetic support/example gains explicit candidate-load preparation
for disposable boards: 32 fake lifecycle journals with 32 returned outputs each,
targeting the last 32 of 2,048 units. It reuses declared synthetic picture bytes
under distinct logical identities and grants no native retention/custody. The
native regression gives units duplicate display IDs, then checks forward and
reversed unit order in separate pinned viewers. All 1,024 candidates must follow
their exact unit/task and preserve the original selected artifacts/source bytes.

The fifth native Windows performance profile admits this actual journal/control
fixture and retains ordinary card/marker/cue, index, transport and preview
budgets. Its changed-response series toggles the first journal through recovery
and repair, verifies all 1,024 candidates survive, and preserves selected assets.
This establishes a 32-watch/1,024-output synthetic case, not maximum watch/byte
qualification. The initial DOM count is 4,610, exposing candidate overview work
for a later slice; this host lookup change does not bound that UI allocation.

Against a copy of the preceding committed binary, the five-context candidate
profile's 30 changed-response samples decrease from 342.9ms to 249.9ms median.
Nearest-rank p95 decreases from 378.3ms to 284.9ms, and maximum from 393.5ms to
287.3ms. These are local instrumented Windows/Edge timings including guarded
journal reads, projection, encoding and loopback transfer, not production
guarantees. No improvement is inferred for unchanged journal work or initial
loading. Both versions preserve one full UI body followed by six unchanged 304s,
two initial selected-preview requests and zero repeat previews per context.

Qualification: all 11 focused native board tests, 18 Node model/observer checks,
the full Edge interaction suite and all five five-run native performance
profiles pass. Clippy with warnings denied, formatting, JavaScript syntax and
diff checks pass. Execution was on Windows; it does not qualify Unix hosting or
real project assembly. Manual closeout review found no actionable findings.
The earlier `codex review --uncommitted` CLI `model_not_found` failure was not
retried; no automated clean-review result is claimed. Private before/after
artifacts remain under ignored `.local`.

## Bounded overview review list — 2026-12-17

`board-attention.mjs` now owns the overview list's keyed buttons, 60-item pages
and focus handling. Counts and the complete filtered review queue remain in the
UI. The list creates no review buttons before first opening; afterward it keeps
only the current page, including while collapsed. Explicit queue actions reveal
the corresponding page without opening a closed list. Queue Previous/Next still
traverses all matching items. Button clicks resolve the current key/action, and
page browsing alone never opens an item or touches a media clock.

Language/filter changes reset paging. Observations clamp removed pages and keep
a surviving focused key visible after reordering, preserving its button node.
Removed items and disabled/hidden paging controls move focus to a usable page
status or summary. Both hosts embed the module through explicit scoped routes.

An intercepted 130-item browser fixture checks closed-list deferral alongside
full queue startup, boundary-crossing queue navigation, current candidate opens,
clock preservation during paging, language/filter reset, updated label handlers,
node/focus continuity, focused-key reorder, shrink/removal focus and disabled
controls. The wrapped 360px pager is checked for overflow and visually inspected.
These copied candidates qualify UI behavior; real journal/output binding remains
covered by native tests and the candidate-load profile.

The performance harness now measures both unopened and opened overview DOM.
It requires zero initial review buttons, then at most 60 after first opening,
retained nodes through mounted refreshes, and the existing index/preview/304
budgets. Review caught a benchmark expectation that omitted the single-watch
profile's one returned candidate; its expected count and retention check were
corrected. No product-code finding was raised.

In the five-run native 1,024-candidate profile, initial DOM decreases from the
preceding slice's 4,610 nodes to 1,542. After opening both cue sheet and overview,
the new view has 1,738 nodes and 60 review buttons, versus the previous 4,626
nodes with all 1,024 review buttons already allocated. The full queue still
contains all 1,024 candidates. Each context retains two initial selected-preview
requests, zero repeat previews, one index build and six body-free unchanged
metadata reads after its initial full response. Timing remains diagnostic; no
host journal, metadata size or production latency improvement is inferred.

Qualification: rebuilt Windows host, 11 focused native board tests, 18 Node
checks, Clippy with warnings denied, formatting, syntax/diff checks, the expanded
Edge interaction suite and all five five-run native profiles pass. The 360px
pager screenshot was visually inspected. Unix module routes/tests are updated
but were not executed on Windows. Manual closeout has no remaining actionable
findings after correcting the benchmark expectation. The prior
`codex review --uncommitted` CLI `model_not_found` failure was not retried; no
automated clean-review result is claimed. Private screenshots and metrics remain
under ignored `.local` artifacts.

## Cached review metadata and current-target navigation — 2026-12-17

`board-review.mjs` now derives review descriptors, preview/candidate/workflow
counts and four filter arrays inside the existing current-language index.
Unchanged forced refreshes, mounting the overview and changing review filters
reuse that projection instead of rescanning every version and creating a new
set of action closures. Pin/basis invalidation evicts it with the other derived
queries; returning to a cached language reuses its current projection.

Descriptors carry unit/version/cue/task IDs and display metadata. Opening or
comparing a review item resolves those IDs against the current index at the UI
boundary, with no callbacks retaining earlier board objects. Candidate/missing
filters share descriptors when both reasons apply. Queue ordering, observation
states and count scopes remain: the header counts all declared units' versions
in the active language, while overview items use its unit/span projection.

Model checks cover film/comic/spoken presentations, language-specific versions,
overlapping filters, missing units, cue candidates, all relevant task states,
scope differences and pin/basis invalidation without mutating frozen metadata.
The interaction suite opens a retained button after its candidate label changes
in a new observation, then checks the inspector uses the updated candidate.
Host route tests cover the new module. The benchmark decorates the actual
host-served review builder, requiring one build across six unchanged refreshes,
overview/cue mounting, search and cycling all four review filters. Review timing
is part of cold index construction; no timing hooks ship in the application.

All 25 fresh contexts across the five native profiles build the review
projection exactly once during those unchanged interactions. In the candidate
profile the diagnostic cold builder median is 1.8ms (p95/max 2.1ms); it remains
part of cold index work, and no before/after production latency improvement is
inferred. The candidate fixture retains 1,542 initial nodes, 60 opened review
buttons, two initial selected-preview requests, zero repeat previews and six
body-free unchanged metadata reads per context. Full metadata and guarded
journal work are unchanged.

Qualification: rebuilt Windows host, 11 focused native board tests, 19 Node
model/observer checks, the expanded Edge interaction suite and all five five-run
native profiles pass, along with Clippy with warnings denied, formatting and
syntax/diff checks. Unix module route checks are updated but were not executed
on Windows. Manual closeout review found no actionable findings. The earlier
`codex review --uncommitted` CLI `model_not_found` failure was not retried; no
automated clean-review result is claimed. Private metrics remain ignored under
`.local`.


## Bounded audition ownership (2026-12-17)

Separated audition media lifetime into `board-auditions.mjs`. The cue sheet now
owns only paged rows/references and target reveal. Candidate Listen controls
allocate no media until explicitly activated; one resident player survives
refresh, paging, filters and tab changes. Switching auditions saves the exact
position, pauses/unloads/detaches the previous player, then mounts the requested
recording. Up to 128 current exact recording/preview positions are retained as
plain in-memory values with oldest-entry eviction. Metadata arrival restores the
requested position; pending loads cannot overwrite a previously saved seek.

Only the resident audition's group remains connected outside the visible page,
with only its resident candidate row. Other off-page groups and row maps are
discarded. Thus browsing history is bounded to 60 visible groups plus at most one
off-page group, one audition audio element, and 128 lightweight positions.
Visible candidate controls and full metadata still cover all declared candidates;
these are not absolute node/heap or observation-work bounds.

Exact current language/cue/semantic/task/asset identity and preview validation
remain independent of row visibility. Missing, changed or ambiguous recordings
retire the player and saved positions; replacement media requires another Listen
action. Stale media events are guarded against the resident record, errors
release the player, and changed previews clear stale failure state. Both native
hosts explicitly embed the new fixed module under the existing capability.

The expanded Edge suite adds an intercepted sanitized 180-cue/310-recording
fixture over real guarded synthetic WAV routes. On identical metadata, the fixed
pre-change module at `2f9f764fb5b138e51b6b7b608a16b89cc8bd2334` retains 180 groups,
310 audition players and 4,838 body nodes after all three pages are visited. The
new implementation creates zero audition players before Listen, retains at most
one player and 61 groups during repeated browsing, and releases every hidden
group when its resident recording is removed. Checks cover exact position
restoration, paused and playing continuity, 128-position eviction, off-page
saved-preview invalidation, failed-preview recovery and 360px overflow. These
counts qualify browser lifetime on synthetic observations; they do not measure
heap/decoder memory, admit native journals or establish production latency.
Private resource reports/screenshots remain ignored under `.local`.

Qualification: 19 Node model/observer tests, all 20 Windows Rust library/board/film
tests, rebuilt real-host Edge interactions including the resource fixture,
formatting, Clippy all-targets with warnings denied and syntax/diff checks pass.
Unix snapshot module-route tests are updated but not executed on Windows.
Manual closeout review found no actionable findings. Automated
`codex review --uncommitted` remains unavailable due the earlier `model_not_found`
failure; it was not retried and no automated clean-review result is claimed.

All five native-admitted profiles pass in five fresh browser contexts each (25
contexts total), retaining index/review reuse, six body-free unchanged refreshes,
zero repeat preview requests and existing DOM budgets. These profiles exercise
the unchanged board paths alongside the separate audition-heavy resource fixture.


## Opt-in host observation stage evidence (2026-12-17)

Added Windows `serve ... --timings`, disabled by default, to report a per-request
Server-Timing header outside the immutable observation representation. The fixed
labels/numeric aggregates expose lock wait, guards, upstream journal replay,
watch/ticket binding, exact input-key construction, public projection, full JSON
encoding/basis hashing, and stamped response commit/ETag hashing. Stage attempts
are counted even when an operation refuses a journal. Normal host requests make
no diagnostic clock reads; enabled requests retain no samples and expose no
source paths, ticket IDs, tasks or capability URLs. Metadata bytes, revisions,
ETags, 304/range/HEAD behavior and response freshness remain independent of the
option. Snapshot hosts pass no live-observation measurements.

The journal stage includes reads, JSON parsing and chain/event/ticket validation
inside the upstream Journal::open API; it is not presented as isolated disk I/O.
Record bytes are the existing accumulated admission budget, not physical bytes
read or returned. Stage durations are disjoint, while the observation total also
includes uninstrumented glue/temporary drops and snapshot extraction, and excludes
HTTP parsing, socket writes and browser work. Results are grouped by actual
fixed/throttled/reused/projected path. Five browser contexts share one native
host per profile, so there is only one initial cold host projection per profile.

The performance command opts Windows hosts in and asserts work-count budgets:
every eligible watch is guarded; healthy journals replay and bind; a guard-refused
watch stops before replay while others continue; exact reuse performs zero
projection/encode/commit calls; changed fixtures perform one of each. Millisecond
figures remain diagnostics rather than hardware-dependent pass/fail thresholds.
The header parser rejects missing, duplicate, malformed and nonfinite metrics.
The existing model/observer checks and three new timing-parser/budget checks also
run directly in the cross-platform workflow-UI CI lane without npm dependencies.

The native regression compares default and timed response bytes, verifies that
default responses omit timings, and covers initial work, throttled/reused HEAD
and 304 paths, post-throttle guard validation, recovery attribution, default
capability/origin refusal and fixed-board reuse. An initial fixed test fixture
omitted the removal of its unit's task reference after removing task watches;
the validator correctly refused it. The fixture was corrected and the regression
passed. Manual review also caught accidental benchmark Unicode re-encoding;
the existing accent-search assertion failed as expected, the original UTF-8
fixture lines were restored exactly, and the complete profiles were restarted.
No host timing issue was found in the manual fallback review. The previous
`codex review --uncommitted` model_not_found limitation remains; no retry or
automated clean-review claim was made.


Final qualification: all 18 focused Windows Rust library/board tests pass,
including exact timed/default bodies and ETags, admitted 206/HEAD/304 timing
headers, guard-refusal attribution and unchanged freshness checks. All 22 Node
checks, the expanded default-host Edge interaction/resource suite, all five native
profiles in five fresh contexts each, Clippy all-targets with warnings denied,
formatting, JavaScript syntax and diff checks pass. The shared snapshot response
call is updated for the optional header; Unix transport execution remains outside
this Windows qualification.

Local Windows/Edge diagnostic medians in milliseconds:

| Profile | Actual outcome | Samples | Observation | Journal | Inputs | Projection | Encode | Commit |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| watched-shared-cues | reused | 30 | 1.367 | 1.068 | 0.049 | 0.000 | 0.000 | 0.000 |
| watched-shared-cues | projected | 31 | 131.676 | 0.860 | 0.074 | 25.744 | 67.847 | 23.448 |
| 1024-candidates | reused | 30 | 75.424 | 58.196 | 8.022 | 0.000 | 0.000 | 0.000 |
| 1024-candidates | projected | 31 | 246.031 | 56.920 | 8.072 | 36.671 | 87.174 | 31.258 |

Each projected group contains one cold host observation and 30 changed-journal
observations. Each reused group contains 30 post-throttle manual refreshes;
all have zero projection/encode/commit calls. Stage medians do not necessarily
sum to the total median. Fixed-board warm observations report a 0.007ms median
in this run and perform no journal/projection work. The candidate-heavy unchanged
path is dominated by upstream replay/read/validation (58.196ms of a 75.424ms total
median), while encoding and response commit remain substantial projected work.
This evidence prioritizes guarded replay reuse investigation and changed encoding;
it does not justify skipping source guards or establish production latency.
Private complete reports remain ignored under `.local/host-stages`.

## Guarded journal replay reuse evidence (2026-12-17)

The Windows watcher now retains one successfully validated and exactly bound
sanitized observation under its existing persistent record/directory leases.
Every eligible refresh still checks the exact contiguous entry names, rollback,
new record handles and the shared 16 MiB admission budget before reuse. An
unchanged leased prefix skips upstream replay and ticket-digest binding work;
new records still use the original `Journal::open` and binding checks. This is
not a timestamp cache and retains no additional raw-record bytes.

A read-only upstream `Journal::record_count()` lets the watcher refuse an append
seen by replay after the guard pass. The count must match before publishing a
result or advancing the successful cache; a mismatch retries on the next
eligible refresh. Failed binding, malformed tails and guard errors never install
a successful observation. Existing last-successful exact candidates remain
available during recovery. The optimization depends on Windows deny-write/delete
record handles and pinned ordinary ancestors; it grants no native custody
authority and makes no live Unix caching claim.

Qualification: all seven Windows UI library tests and 14 native board tests
pass, including deterministic guard/replay append races, failed binding,
exhausted shared budget before reuse, denied record writes/rename/delete,
hard-link writes, directory rename, unexpected entry names, removal/recovery,
valid retention append and repeated malformed-tail recovery. All nine upstream
workflow handoff tests pass, including the new record-count assertions. All 22
Node model/observer/timing checks, the complete default-host Edge interaction
and audition-resource suite, UI Clippy all-targets with warnings denied, and
UI/workflow formatting checks pass. The latest host and synthetic example were
built before browser qualification.

All five native performance profiles pass in five fresh browser contexts each
(25 contexts). Work-count gates require cold replay/binding per watch and warm
zero-replay/binding refreshes with one guarded reuse per healthy watch. Every
unchanged candidate-heavy sample runs all 32 guards and reports 32 journal
reuses, with zero projection/encoding/commit work. Recovery/repair mutations
exercise entry errors, not valid journal appends; valid appends are qualified
separately by native tests.

Local Windows/Edge observation medians in milliseconds, compared with the
preceding timing baseline on the same fixtures:

| Profile | Actual outcome | Samples | Before | After | Reduction |
| --- | --- | ---: | ---: | ---: | ---: |
| watched-shared-cues | reused | 30 | 1.367 | 0.361 | 73.6% |
| watched-shared-cues | projected | 31 | 131.676 | 128.651 | 2.3% |
| 1024-candidates | reused | 30 | 75.424 | 9.881 | 86.9% |
| 1024-candidates | projected | 31 | 246.031 | 188.058 | 23.6% |

Each profile shares one host across its five contexts. Projected groups contain
one cold observation and 30 changed protocol observations; they do not measure
31 valid append replays. These are sequential local synthetic diagnostics, not
production latency guarantees or isolated causal measurements. Deterministic
work counters confirm the intended replay elimination. The candidate-heavy
unchanged path now spends a median 8.018 ms constructing its exact input key;
projected encoding (91.552 ms) and commit (32.306 ms) remain material work.
Private complete reports remain ignored under `.local/journal-reuse`.

Manual implementation review and a narrow final documentation review found no
actionable findings. The earlier `codex review --uncommitted` model_not_found
failure remains an automated-review limitation; the CLI was not retried and no
automated clean result is claimed. Final JavaScript syntax and diff checks pass.

## Exact compact projection inputs (2026-12-17)

Replaced per-refresh serialization and SHA-256 hashing of all retained artifact
metadata with an exact structural comparison of sanitized task observations and
each watcher's last successfully bound leased prefix identity. Watcher order and
source declarations are immutable within the viewer, and the existing leases
preserve the record bytes. Therefore the successful prefix owns a fixed retained
result and language, including while current observation errors recur. Raw entry
counts without those successful binding and lease invariants are not identities.
The saved key contains only small observations and optional prefix counts, not
another copy of returned artifacts. Every live guard still runs first; only a
successful projection/encoding/final size check commits a new input key.

The new native regression exercises a successful watcher update that has not
yet committed a projection, followed by the same public guard error as before.
It requires the newly retained candidate to change the view and revision even
though public task observations are identical. Repeated errors reuse that view;
repair updates the observation, and subsequent healthy reads reuse it. This
guards against an observation-only key losing retained-result invalidation.

All eight Windows library tests and 14 native board tests pass, as do UI Clippy
all-targets with warnings denied, formatting and final diff checks. The host and
synthetic example were rebuilt before qualification. All five native Edge
performance profiles pass across five fresh contexts each (25 contexts),
including exact guard/replay/reuse work budgets, six body-free unchanged reads
per context, zero repeat preview requests and existing browser resource bounds.
No browser code changed in this increment; the previous complete interaction
suite remains the separate interaction qualification.

Local Windows/Edge medians compared with the immediately preceding journal-reuse
run, in milliseconds:

| Profile | Actual outcome | Samples before/after | Observation before | Observation after | Inputs before | Inputs after |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| watched-shared-cues | reused | 30/30 | 0.361 | 0.256 | 0.084 | 0.012 |
| watched-shared-cues | projected | 31/31 | 128.651 | 140.942 | 0.094 | 0.009 |
| 1024-candidates | reused | 30/32 | 9.881 | 4.177 | 8.018 | 0.101 |
| 1024-candidates | projected | 31/31 | 188.058 | 243.358 | 7.975 | 0.015 |

The candidate-heavy input stage is about 98.7% lower on unchanged reads; total
unchanged observation is about 57.7% lower in this run. All 32 guards still run,
all 32 successful snapshots reuse, and replay/binding/projection/encoding/commit
calls remain zero. Input timing now includes structural comparison; the former
stage measured serialization/hashing before the final digest comparison.

These are sequential local synthetic diagnostics, not production guarantees or
an isolated causal measurement. Changed observations were slower in this run:
candidate-heavy projection/encoding/commit medians were 56.917/117.547/38.873 ms,
and the unchanged-path guard median was also higher at 3.287 ms. Even cold
no-watch shared-cue observation rose from 213.202 to 262.112 ms. No overall cold
or changed-projection speedup is claimed. Each profile still shares one host
across five contexts; the 32 reused candidate samples include two additional
eligible warm reads, beyond the 30 post-throttle manual refreshes. Each projected
group remains one cold observation plus 30 changed entry-error/repair protocol
observations, not 31 valid append replays. Complete private reports remain ignored
under `.local/projection-inputs`.

Manual closeout review found no actionable invalidation, lease-ownership or
commit-order findings and confirmed the regression detects a real omitted-input
bug class. The earlier automated `codex review --uncommitted` model_not_found
limitation remains; no CLI retry or automated clean-review result is claimed.

## Encoded public projection reuse (2026-12-17)

Windows changed observations now reuse encoded public fields when their
successful leased prefixes match the last committed projection. Those prefixes
own all retained candidate results/languages, while the source declarations and
preview bindings remain pinned. Only the task-observation map changes in this
case. A structurally known task slot separates two boxed public byte slices;
serde_json encodes every original key/value in the full view's map order, and
encodes each replacement task map. No JSON text search or raw private control
bytes are used. Assembling the slices produces the same unstamped bytes and
stamped response as the complete Value encoder for an identical view/revision.

Newly bound prefixes still rebuild the complete public candidate projection and
resource map. The template/resources/input key commit only after response
validation. Every changed response still assembles its entire body, hashes all
unstamped bytes for the basis, appends stamps, checks the final 8 MiB bound and
hashes the final bytes for its ETag. The viewer retains at most one extra public
encoding below that limit, without spare growth capacity or historical templates;
temporary replacements can coexist during a rebuild. Unix snapshots retain
their fixed full-view encoding path; no live Unix optimization is claimed.

Qualification: all 11 Windows library tests and 14 native board tests pass.
New encoder cases cover empty task maps, tasks at either edge of the object,
nested/quoted task-like text, Unicode, escaping, reserved stamp rejection and
both unstamped/final response bounds. They compare exact bytes and basis with
the existing complete Value encoder, including maximum-width revision stamps.
A native cached-versus-forced-full regression compares exact response bytes,
basis, ETag, revision and resources through recovery, repair and valid retention
append. The existing candidate-behind-an-identical-error regression also passes.
Native timing responses now qualify the new reuse counter on unchanged and
changed paths. All 22 Node checks, UI Clippy all-targets with warnings denied,
formatting, JavaScript syntax and diff checks pass.

The rebuilt default-host full Edge interaction/resource suite passes, including
live candidate updates, recording continuity, desktop/mobile layouts and the
one-player/61-group audition bounds. All five native performance profiles pass
in five fresh contexts each (25 contexts). The fixed-schema timing parser and
budgets now require `projection_reuses=0` on cold observations and unchanged
responses, and `projection_reuses=1` on every entry-error/repair update. Those
updates keep the same successful leased prefixes; valid append rebuilding is
qualified separately by native tests. Existing journal guards/replay/reuse
budgets, six body-free unchanged reads per context and zero repeat preview
requests remain intact.

Local Windows/Edge development-host medians in milliseconds, compared with the
immediately preceding compact-input-key run:

| Profile | Actual outcome | Samples before/after | Observation before | Observation after | Projection before | Projection after | Encode before | Encode after |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| watched-shared-cues | projected | 31/31 | 140.942 | 51.252 | 26.980 | 0.001 | 73.172 | 25.989 |
| 1024-candidates | projected | 31/31 | 243.358 | 64.924 | 56.917 | 0.002 | 117.547 | 30.758 |

These projected medians are about 63.6% and 73.3% lower respectively. Each group
contains one cold observation plus 30 changed entry-error/repair observations,
not 31 valid append replays. Every changed protocol observation reports one
public-template reuse; cold/new-prefix observations rebuild. Candidate-heavy
commit remains 32.236 ms, so full-response assembly/basis/ETag work now dominates
these task-only updates. Reused observations remain projection/encode/commit
free: their medians in this run are 0.278 ms (shared cues, 30 samples) and
2.233 ms (candidates, 30 samples), versus 0.256 and 4.177 ms previously. This
increment does not change the unchanged-response path, and those differences
are not attributed to this cache.

Timings are sequential local synthetic diagnostics from the unoptimized
development host, not production/release latency guarantees or isolated causal
measurements. Cold no-watch results remain single samples per profile and vary:
shared cues 262.112 to 251.754 ms, 2,048 cues 224.545 to 235.945 ms, and long text
178.982 to 156.772 ms. No cold-start speedup is claimed. Deterministic work gates
and exact-byte regressions establish the skipped work and preserved output.
Private complete reports remain ignored under `.local/task-view`.

Manual code review found no actionable correctness, invalidation, bounds or
commit-order findings. A narrow documentation review found one stale sentence
claiming all changed observations serialize the full object; it was corrected
to describe full-byte assembly and hashing. Boxed-slice retention and the final
allocation/length-check path were also reviewed. The earlier automated
`codex review --uncommitted` model_not_found limitation remains; no retry or
automated clean-review result is claimed.

## Shared response-hash prefix and reserved stamps (2026-12-17)

The Windows response encoder now hashes each full object prefix before its final
brace once. A cloned unfinished SHA-256 state plus the brace produces the
unchanged basis digest. Extending the original unfinished state with the actual
comma/stamp bytes produces the exact final response ETag without a second body
scan. This shares running hash state, not a finalized digest or a length-extension
construction. The Windows host uses the returned ETag only after successful
stamping/final size validation, before committing response/cache state as before.
Unix fixed-view transport retains its existing final-byte ETag scan; this is not
a Unix transport performance claim.

Cached task encodings also reserve the maximum stamp growth, derived from the
fixed field literals, 64 hexadecimal digest characters and maximum 20-digit u64
revision. Capacity is capped at the existing 8 MiB response limit. This avoids
growing/copying the full buffer at stamp insertion while preserving both
unstamped and final byte checks. Hash state is temporary to an encoding and
adds no history or persistent cache.

Qualification: all 12 Windows library tests and 14 native board tests pass.
The new independent digest regression covers empty objects, every text length
from 0 through 130, 1 KiB and 64 KiB boundaries, and revision widths including
zero, one/two digits and u64::MAX. Existing task-slot cases now independently
compare final ETags with the full returned bytes and assert that reserved stamps
preserve buffer capacity. The maximum-size response test checks its exact final
digest at 8 MiB and refuses one additional byte. Existing exact default/timed
bodies, conditional/range transport, cached/full projection comparisons and
candidate/error/append regressions all pass. UI Clippy all-targets with warnings
denied, formatting and final diff checks pass. No browser code or timing schema
changed in this increment; the preceding full interaction suite remains the
separate interaction qualification.

The latest host and synthetic example were rebuilt before qualification. All
five native Edge performance profiles pass across five fresh contexts each
(25 contexts), including independent SHA-256 comparisons against every changed
protocol response's entire final byte buffer. Journal guard/replay/reuse and
public-template reuse work gates, six body-free unchanged reads per context,
zero repeat preview requests and existing DOM/resource bounds remain intact.

Local Windows/Edge development-host medians in milliseconds, compared with the
immediately preceding encoded-public-projection run:

| Profile | Actual outcome | Samples before/after | Observation before | Observation after | Encode before | Encode after | Commit before | Commit after |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| watched-shared-cues | projected | 31/31 | 51.252 | 23.475 | 25.989 | 22.707 | 25.446 | 0.446 |
| 1024-candidates | projected | 31/31 | 64.924 | 32.274 | 30.758 | 30.117 | 32.236 | 0.607 |

Changed observation medians are about 54.2% and 50.3% lower respectively. Each
projected group still contains one cold observation plus 30 changed entry-error/
repair updates, not 31 valid append replays. The candidate-heavy changed path
now spends a median 30.117 ms in encoding/common-prefix hashing, 1.366 ms in
guards, 0.010 ms in exact input comparison and 0.607 ms in commit. Stage medians
do not necessarily sum to the total median. All changed protocol samples still
reuse the public template, while cold/new-prefix observations rebuild.

Unchanged-path medians in this run are 0.263 ms (shared cues, 30 samples) and
1.444 ms (candidates, 30 samples), versus 0.278 and 2.233 ms previously. This
increment does not change that path, and those variations are not attributed to
hash sharing. Cold no-watch observations are single samples per profile:
152.952 ms (shared cues), 159.617 ms (2,048 cues) and 115.262 ms (long text).
All timings are sequential local synthetic diagnostics from the unoptimized
development host, not production/release guarantees or isolated causal
measurements. Complete private reports remain ignored under
`.local/shared-response-hash`.

Manual closeout review found no actionable hash-prefix, stamp-capacity, bounds,
commit-order or platform findings. The earlier automated
`codex review --uncommitted` model_not_found limitation remains; no retry or
automated clean-review result is claimed.

[Architecture and proposed increments](../production-board-architecture.md)
record the next priorities: preserve exact media elements across unrelated
updates, invalidate/render affected sections, measure and bound large-project
work, then qualify format adapters and catalogue handoff contracts. This change
does not claim large-project performance or upstream integration qualification.
