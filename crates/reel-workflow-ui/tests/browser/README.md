# Production board browser checks

These checks create only synthetic artwork, bilingual test tones and an existing
synthetic workflow journal. They start the production board's real local host,
then close it and delete their own temporary fixture. They make no provider calls.

From the repository root, build the binary and fixture generator:

```text
cargo build --manifest-path crates/reel-workflow-ui/Cargo.toml --target-dir target/workflow-ui --locked --bin reel-workflow-ui --example synthetic
```

Then from this directory:

```text
npm ci --ignore-scripts
npx playwright install chromium
npm test
```

To use an installed Chromium/Edge browser, set `REEL_BROWSER_PATH` to its absolute
executable path instead of downloading Chromium. `REEL_BOARD_BINARY` overrides
the default `target/workflow-ui/debug/reel-workflow-ui` location; its sibling
`examples/synthetic` executable must also exist. Set `REEL_QA_ARTIFACTS` to a private
local directory to save desktop and 360px screenshots. Never commit capability
URLs or generated media.

Coverage includes real artwork and selected audio playback, language clocks,
missing declarations and failed preview requests, unselected picture candidates
from an existing synthetic journal on Windows, attention navigation, keyboard
tabs, narrow layout, and connection loss/recovery with preserved references.
Additional intercepted state responses check recovery navigation, focus retention,
and snapshot labels. Those responses do not qualify the native snapshot host;
run the crate's platform-specific Rust tests for that boundary.

The fixture adds a second synthetic scene with independent shot/cue identities
and explicitly reuses existing fixture media. Navigation checks include multiword
and accent-insensitive search, scene-scoped cues, empty results, filter-safe
selected playback, changing card size, keyboard scene toggling, collapse across
refresh, temporary search expansion, and overview navigation through hidden targets.
Shot inspection preserves existing card elements; changing a version updates
only that shot's displayed media and controls and keeps keyboard focus on its version button. The browser
check asserts that neighboring card elements remain connected through both actions.

Picture comparison checks cover selected/historical defaults, missing previews,
unchanged inspected designation and playback, Escape and focus return, and the
same-version notice. Windows additionally exercises selected/candidate comparison,
exact copied review references before/after a synthetic journal retention update,
preserved comparison image elements through that update, desktop and stacked
360px layouts, and focus recovery after the background inspector refreshes.

Review queue checks cover empty and categorized filters, Previous/Next bounds,
language reset, stable current-item identity when a returned candidate appears
earlier in the list, the comparison shortcut and return focus, narrow controls,
an item outside the chosen filter, an observation removed by a later state,
and leaving an empty queue with a usable focus target. None of these operations
records approval, completion, asset selection or a review decision.

Combined comparison references are checked against both displayed assets, their
language-local span and the exact board pin. The checks reject transport/path keys,
verify the reference stays unchanged through a journal update, and exercise denied
clipboard access. Changing a side clears the old fallback and produces the newly
displayed pair. Existing single-version references use the same copy control.

Two simultaneous real-host viewers retain independent inspector-version and
shot-title keyboard focus through synthetic journal `advance`/`retain` updates.

Reference reopening checks cover copied single/pair round trips, background
language/playback preservation for comparisons, language navigation for single
versions, malformed/oversized input, unsupported schemas/fields, wrong project,
pin, language, item, asset, designation and clocks, undeclared targets, and an
untrusted URL that is never fetched. An earlier-basis pair reopens only against
matching current versions and re-copies with the current basis. Intercepted view
updates additionally remove a version and duplicate an item's legacy identity,
checking refusal of missing/ambiguous targets and disambiguation by exact unit ID.


Recording references check selected-take round trips, clipboard denial, language
navigation and selected-clock mismatch refusal. On Windows the synthetic example
prepares a cue journal before pinning, then imports a real two-second returned
WAV during the session. Checks cover exact audition task/asset matching, separate
playback clocks, mutual playback pausing, no autoplay/seek on open, copy-control
focus across rerenders and the 360px layout. Intercepted sanitized observations
add duplicate/removed audition refusal. Source board bytes remain unchanged.


`npm test` first runs `npm run test:model`, the 29 DOM-free reference/index,
observer, host-timing and Folio-handoff tests in the four `../*.test.mjs` files,
then starts the real-host browser suite. The model
checks can run independently without building Rust or launching a browser.
Language-index caching is checked for language reuse, changed basis/board pin,
old-observation eviction and rejection of undeclared languages. Browser startup
loads the shared modules through the host's capability-scoped resource routes.

`handoff.mjs` adds real-host Folio-envelope checks to the browser suite. It
verifies exact launch/clock identity, original v2 entity/browse return-copy
fallback, same-document fragment handling, stale first-launch refusal without
poll-driven substitution, keyboard correction and a 360px layout. These are
synthetic REEL receiver checks; the complete Folio launcher/producer/Octavo
journey remains a companion integration gate.


Audition continuity checks retain an actual WAV player through real journal
retention, search, scene and tab changes, asserting element/position continuity
and no extra loads or media requests. Hidden playback controls are checked at
desktop and 360px. Intercepted observations additionally exercise label/property
order changes, earlier insertions and reordering, selected-context reference
refresh, missing previews, exact recording replacement and ambiguous identities.
Retired players are paused, unloaded and detached; replacement recordings require
a fresh Listen action. Changed selected assets at the same preview URL reset the
selected dock.

`audition-lifetime.mjs` adds an intercepted 180-cue/310-recording resource fixture
using the host's actual synthetic WAV routes. Browsing all pages repeatedly must
retain at most 61 cue groups and one audition player, with zero audition players
until Listen. Switching unloads the prior player and restores recent exact
positions; checks cover 128-position eviction, invalidated off-page previews,
failed-preview recovery, current-player refresh continuity, hidden removal and
360px overflow. This qualifies browser resource lifetime, not native journal
admission, decoder memory or heap size. With `REEL_QA_ARTIFACTS`, it writes private
`audition-resources.json` counts and a mobile banner screenshot.
Set `REEL_AUDITION_BENCHMARK_BASE` to the fixed pre-change commit
`2f9f764fb5b138e51b6b7b608a16b89cc8bd2334` for a retained-player/DOM comparison
on identical metadata. Normal checks have no Git-history dependency.


Targeted update checks retain card/inspector previews, version controls, activity
rows and overview buttons through real journal advance/retention observations,
with zero repeat requests for unchanged selected pictures. Additional intercepted
observations check current-data navigation/reference copying, evidence updates
without preview replacement, expanded source disclosure, later-version viewing
without approval transfer, updated task text/focus and focused-row removal.
Explicit Refresh retries a failed image in its original element. Collapsed scene
summaries also survive refresh while their card DOM stays empty.

Refresh checks hold one metadata response while issuing 20 manual requests,
asserting two reads and maximum concurrency one. They retain header nodes and
language focus, reject stale revisions and changed pins, and verify recovery.
Real-host checks assert conditional request/response tags, reconnect through a
304, refusal of mismatched/first-read 304s and a following unconditioned full read.
Existing failed-image recovery checks also run through conditional Refresh.
The model suite separately checks queued forced promotion, poll joining,
trailing reads, rejection recovery and basis-based acceptance.

An intercepted 3,000-item sanitized view checks the global 60-card bound, paging
without interrupting selected playback, full-data search, off-page exact
reference reveal, page clamping/focus after removal, 100 small scenes,
collapse/expand and 360px overflow. This view reuses real host preview routes;
it exceeds the native 2,048-unit declaration limit and does not qualify native
large-project loading. Full metadata/index and cue-sheet work remain unbounded
by storyboard paging.

Optionally set `REEL_BENCHMARK_BASE` to the pre-paging commit
`f3adbe2e3422815ee06d6e01494a1e7c98d8ee9d` to compare its `board.js` with the
current view on identical intercepted metadata. The revision must be present in
local history. Default tests have no history dependency. Do not use a moving
`HEAD` as this baseline. With `REEL_QA_ARTIFACTS`, the suite saves
`large-board-metrics.json` and `large-board-mobile.png`. Elapsed times are single
synthetic runs, not production latency guarantees.

## Native-admitted performance checks

On Windows the benchmark starts each host with `--timings`. `host_timings` reports
per-stage milliseconds and call counts grouped by actual `projected`, `reused`,
`fixed` or `throttled` outcome. Each profile shares one host across five browser
contexts; a browser's first metadata body may come from an already-warm host.
The header parser checks fixed stage names, finite nonnegative durations, safe
integer counts, and disjoint-stage totals within rounding tolerance. Budgets
require all eligible watches to run guards. Each healthy watch must either replay
and bind or report a `journal_reuses` hit under its live record leases. Cold hosts
require a replay per watch; post-throttle unchanged reads require zero replay/
binding and one reuse per watch. The recovery mutation must stop exactly one
watch at its guard while the others reuse validated snapshots. Repair restores
the original exact entry set and permits reuse again. Both changed protocol
series require zero replays because their mutations append no valid records.
Native tests separately qualify real append replay and binding, guard/replay
append races, immutable file leases, malformed tails and live byte budgets.
Reused observations must perform zero projection,
encoding and commit work; changed fixtures must perform one of each. Fixed and
throttled reads perform neither journal nor projection work.
Cold observations must report zero `projection_reuses`. Recovery/repair updates
must report one: their successful leased prefixes and candidate resources are
unchanged, so they encode tasks into cached public fields. The projection stage
still runs its prefix comparison, and full-body assembly/basis/ETag hashes still
run. Native tests compare this path's exact bytes, basis, ETag, revision and
resources against a forced full rebuild, including rebuild after valid appends.
Windows basis and ETag hashes share their unfinished common-prefix state, so the
commit stage finalizes only the stamped branch instead of scanning the body
again. Every changed protocol response is still checked against an independent
SHA-256 of its full final bytes. Native tests also qualify empty objects, SHA
block boundaries, maximum-width stamps, final bounds and reserved stamp space.

These are deterministic work-count gates; stage milliseconds remain diagnostics.
`journal` includes upstream file reading, parsing and replay validation, while
`record_bytes` counts admitted record sizes rather than actual I/O traffic.
`observation` excludes request parsing, socket writes and browser work. Source
paths/IDs are absent from timing headers, and no timing sample is retained by
the host. Normal/default-host interaction tests still run without the flag.
Unix snapshots have no live observation timings; their reports contain an empty
`host_timings` object and still exercise the existing browser/transport budgets.

After rebuilding the binary and synthetic example, run `npm run test:performance`
from this directory. `REEL_BROWSER_PATH`, `REEL_BOARD_BINARY` and
`REEL_QA_ARTIFACTS` have the same meanings as above. `REEL_BENCHMARK_RUNS` chooses
3–20 fresh browser contexts per profile (default 5). No Git history is required.
Saved output is `native-board-performance.json`; it contains numeric summaries,
profile labels, browser version and platform, without capability URLs or paths.

All profiles pass the native `check` command and use real metadata and preview
routes: 64 scenes and 2,048 units, with either four shared bilingual cues or
2,048 monolingual cues. They reuse explicitly declared synthetic picture/tone
assets, with artificial one-sample unit spans and marker words. This probes viewer
costs, not creative timing, complete film assembly or native custody. Fixtures
and hosts are removed at exit. No providers, uploads or existing projects run.

The harness decorates public APIs of the actual embedded index/cue modules in
the test browser, without rewriting their implementation. A fetch decorator uses
`response.text()` and `JSON.parse()` to separate body-read and parse costs.
These are instrumented diagnostic timings, not unmodified `response.json()`
measurements. Initial navigation runs through two animation frames; refresh
latencies include browser automation and observation completion. Browser contexts
are fresh but the host and OS caches can warm. Automatic polling remains enabled
in the three fixed-board profiles. The Windows-only `watched-shared-cues` profile
adds a real returned-result journal and retargets its declared output to an
admitted unit. A test-only timer wrapper suppresses the board's known 2-second
poll interval, leaving deadlines and other timers intact. Its six manual refreshes
each wait 800ms before measurement, beyond the host's 750ms throttle. Reports
record watch count, post-throttle isolation and automatic polling explicitly.
The waits are excluded from measured refresh latency. This fixture measures one
small journal, not the 128-watch or 16 MiB observation limits.

After the watched profile's UI checks, six separate protocol requests alternate
unexpected journal entries and repair inside the disposable fixture. Each waits
800ms before a request and requires a full 200 response, a newer revision, the
exact response digest ETag, the expected recovery/publishing state and the
retained candidate beside its unchanged selected asset. The final state is
repaired before the next context starts. `changed_observation_ms` includes the
native journal check, metadata encoding and loopback body transfer through
Playwright's request client; it excludes the wait, assertions, JSON parsing and
browser rendering. `changed_observation_bytes` reports those full response sizes.
These are separate from the six unchanged manual UI refreshes and their
one-full-body/six-304 budgets. Nonwatched profiles have zero changed samples.

Windows also runs `1024-candidates`: 32 real synthetic journals, each containing
32 returned picture outputs, targeting the last 32 of the 2,048 units. The
example's test-only `candidate-load` preparation command populates an explicitly
provided synthetic board directory. Existing picture bytes are reused under
distinct declared logical identities and paths; no provider or native retention
is involved. This profile retains the ordinary shared-cue DOM/preview budgets
and reports watch/output counts. Its changed-response series toggles the first
journal and checks all 1,024 candidates survive recovery/repair while selected
assets remain exact. The native regression separately reverses the unit array
and reuses display IDs to ensure candidate placement follows exact unit IDs.
This checks 32 watches, not the 128-watch/16 MiB observation maxima.

Every performance context requires zero overview review buttons before first
opening. After mounting the cue sheet it opens the overview: the candidate-load
profile must show exactly 60 review buttons, the single-watch profile one, and
the fixed-board profiles none.
`opened_overview_buttons` and `opened_overview_nodes` record this separately from
initial and cue-mounted DOM counts. Unchanged refreshes retain the same first
review button and still issue no repeat preview requests. These bounds cover
list DOM; counts and full queue construction continue using all current metadata.

The host-served review module is decorated only in the benchmark browser to
record `review_projection_ms` and `review_projection_builds`. Each context must
build exactly one review projection across six unchanged manual refreshes,
overview/cue mounting, search and cycling all four review filters. These timings
are included in cold index construction, not an additional render-time stage.
Model checks cover filter overlap/order, film/comic/spoken presentations,
language-specific versions, header/overview scope, task states and invalidation.
The interaction suite opens a retained review button after a new observation
changes its candidate label, verifying navigation resolves current metadata.

An intercepted 130-item overview fixture checks closed-list deferral alongside
full queue startup, 60-button pages, clock preservation while paging, queue
crossings that reveal off-page items, current candidate navigation, language/
filter resets, stable node/focus updates, focused-key reordering, page clamping
and removal focus, disabled controls and the 360px pager layout. Its synthetic
candidate copies test browser behavior; native returned-result projection remains
qualified separately by the real-journal candidate-load profile and Rust tests.

`shared-long-text` adds a native-admitted 11,500-byte synthetic transcript to
each of the four shared cues. It checks a query spanning transcript and item
identity (`CAFE unit-2047`), and bounds the distinct normalized source character
count by this fixture's manifest byte count. `search_characters` counts distinct
normalized strings reachable from item/cue search documents; this is a structural
diagnostic, not a browser heap or retained-byte measurement. Index timing ends
before the test-only character count. Source sharing is checked separately from
DOM, transport and preview budgets. These artificial transcripts do not qualify
real film alignment or multilingual production search quality.

Reports separate first usable view, initial and revealed DOM, metadata decoded
body bytes, headers/body/parse costs, cold/cached index access, first cue reveal,
subsequent cue renders, hidden/mounted refresh and filtered search. Each profile
samples three manual refreshes before first opening and three after. Median,
nearest-rank p95 and maximum include sample counts; five-run p95 is the maximum,
not an estimate of production tail latency. Wall-clock values are reported rather
than used as noisy CI limits.

`metadata_bytes` includes zero-byte 304 responses; `full_metadata_bytes` reports
the initial full JSON size separately, and `not_modified_responses` counts each
context's conditional responses. Header timings still include actual native
observation work when its existing throttle expires. A 304 is recorded without
calling `json()` or consuming a payload. Initial loading and changed metadata
remain full transfers.

Structural budgets are enforced: exactly 60 initial cards, no cue-group DOM
before opening (including after manual refresh), at most two initial preview
requests (one shared image and selected audio), zero repeat preview requests on
unchanged refresh before or after mounting, and one language-index build.
Each context must receive exactly one full JSON observation and at least six
body-free 304s for its unchanged manual refreshes.
First reveal must expose at most 60 matching cue groups (exactly 60 in the
2,048-cue profile and two in the shared-cue profile). The regular
browser suite separately checks filtered first reveal and an opposite-language
recording import before first opening, alongside persistent audition playback.

An additional 130-cue intercepted sanitized view uses real host recording routes
to check page bounds, ordinary row disposal, retained off-page auditions,
Show audition page reveal without loads, paused position retention, exact
recording import and overview target reveal, search/language/scene reset, tab
page preservation, selected playback continuity, off-page audition retirement,
page clamping/focus after removal and the 360px pager layout. Retained audition
groups are an explicit exception to the 60-visible-cue bound. This intercepted
navigation fixture does not establish native journal-to-cue binding for its
retargeted copies; the performance fixtures above still use admitted metadata.

A separate intercepted 130-marker view checks 60-button pages, retained node and
focus identity on refresh, playback continuity while paging, current-marker
reveal without seeking, exact selected-sample seeks, updated word/sample/rate handlers,
disabled seeks without a preview, page clamping/focus recovery, language reset
and the 360px marker controls. Its artificial marker words do not qualify native
film alignment. The domain suite checks binary lookup at boundaries and duplicate
sample positions against frozen input. Hosts serve the marker module through the
same explicit scoped JavaScript routes as other board components.

Native performance profiles enforce 60 marker buttons for the shared cue's
1,024 markers, or one for the many-cue fixture's selected single-marker cue.
They assert unchanged marker elements stay connected across refreshes and report
`marker_buttons` separately from total nodes. The three fixed-board profiles have
no journal watches; the Windows watched profiles additionally measure validated
input reuse with a retained candidate. Native Rust tests check unchanged
post-throttle output, live recovery transitions, retained exact candidates during
errors and restoration after the journal is repaired. Changed/watched playback
checks remain part of the regular browser suite.
