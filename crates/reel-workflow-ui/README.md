# Visual production board

A private, read-only board for film cels, drawing versions, selected recordings,
language-local semantic markers and observations from existing workflow journals.
The same unit model can label comic pages. Film is the primary qualification case.
It uses a pinned board manifest and existing local preview files. The film
projector builds that manifest through REEL's existing exact-commit inspector;
it does not discover a project or choose preview locations.

```powershell
cargo build --manifest-path crates/reel-workflow-ui/Cargo.toml --locked
reel-workflow-ui capabilities
reel-workflow-ui project-film REQUEST.json RAW_SHA256 REPOSITORY NEW_BOARD.json
reel-workflow-ui project-native-film REQUEST.json RAW_SHA256 PACKET.json NATIVE_PROFILE.json NEW_BOARD.json
reel-workflow-ui check BOARD.json RAW_SHA256
reel-workflow-ui inspect BOARD.json RAW_SHA256
reel-workflow-ui serve BOARD.json RAW_SHA256 --open
reel-workflow-ui serve-snapshot BOARD.json RAW_SHA256 --open
```

The guarded `serve` host is Windows-only; declaration validation and the `check` command
are portable. `check` reads bounded pinned metadata, not media; macOS/Linux use
an in-memory snapshot and Windows preserves its guarded loader. The check grants
no ongoing namespace or byte-custody protection. `serve` starts an explicit loopback listener with a random
capability URL. Opening the browser requires `--open`. Defaults are a 15-minute
idle timeout and six-hour maximum; `--idle-seconds` and `--max-seconds` are explicit
bounded settings. Closing the viewer does not cancel work, release protection or
retire scratch. Keep its URL and source manifest private.

`inspect` uses the same pinned metadata loader as `check`, then prints a local
JSON overview: project identity, format, languages, scene/unit/cue counts,
unselected versions, missing preview declarations, declared media/journal
counts, and the platform's hosting command. It never opens previews or journals,
and succeeds even when those files are absent. It does not discover projects,
verify media availability, or verify approval authority. Its project identities
are private workspace information; it is not a shareable receipt.

On macOS/Linux, `serve-snapshot` starts a separate explicit loopback host using
the same board UI and declared previews. It loads pinned metadata once, then
verifies each requested preview into a private immutable buffer before serving
any bytes. It never opens workflow journals. The UI labels these sessions
**Snapshot view. Reopen to load changes.** Declared journal watches display as
not observed; declared selected/historical/candidate versions remain intact.
See the [snapshot host contract](../../docs/board-snapshot-host.md) for commands,
resource bounds, failure behavior and qualification limits. Windows `serve`
continues to use its original guarded file provider and live observations.

## Browser architecture

Exact reference rules (`board-references.mjs`) and language query projections
(`board-index.mjs`) are DOM-free modules with explicit board context. The UI
owns navigation and selected playback; `board-cues.mjs` owns bounded cue
rows, and `board-auditions.mjs` owns one resident audition player and recent
exact positions. Language indexes are reused within the
current board pin/observation basis and discarded together on invalidation.
Search shares normalized cue/item text within each language index, avoiding a
transcript copy per linked item while preserving multiword and accent-folded
matching across fields.
Both hosts embed and serve the modules within their existing capability scope.
`board-observer.mjs` serializes metadata reads: polls join an in-flight read and
manual bursts request a trailing refresh. A 15-second request deadline preserves
the last view on failure without cancelling jobs. Lower revisions and changed
board pins cannot replace the accepted view. Header controls retain their nodes.
Both hosts return exact metadata validators. Unchanged refreshes use body-free
304 responses and the last accepted in-memory view; Windows still checks live
journals on its existing schedule. Explicit Refresh still retries failed
previews. An invalid or unsolicited 304 triggers a full read on the next attempt.
Responses remain private and `no-store`; no persistent cache is introduced.
Pinned Windows boards without journal watches reuse their first serialized
metadata body; watched boards continue checking their declared journals.
Each watch retains its last successfully replayed and ticket-bound observation
under Windows handles that deny record writes, rename and deletion. Eligible
refreshes still check the exact contiguous entry names and the shared byte
budget before reusing that snapshot. New records trigger replay and binding;
replays that include records not pinned by that guard pass are retried. Errors
never install a successful snapshot or replace the last exact returned result.
After those guarded checks, unchanged task observations and successful leased
prefix identities reuse the previous projection. Each bound prefix owns its
retained result/language, including during errors. Exact structural comparison
avoids encoding/hashing artifact metadata for this key, as well as full-board
serialization and hashing on reuse. Recovery transitions still change the
observation; a failed projection never advances the reuse key.
If task observations change while successful leased prefixes remain the same,
the viewer reuses one encoded public projection and serializes just the task map.
Newly bound prefixes rebuild the full candidate projection. This keeps at most
one extra public encoding below 8 MiB, plus temporary rebuild buffers, and never
reuses raw private control JSON. Full body hashing, final size checks and exact
response ETags still run for every changed response.
Windows `serve ... --timings` optionally adds per-request `Server-Timing` headers
to admitted metadata responses, including 304s. Stages cover lock wait, guards,
journal replay/read/validation, ticket binding, reuse-key construction, projection,
encoding/basis hashing and response commit. Headers contain fixed stage names,
durations, call counts, successful guarded `journal_reuses`, public-template
`projection_reuses` and aggregate
watch/record-byte counts. They contain no
source identifiers, are never included in board JSON/ETags, and retain no samples.
The normal host path leaves these measurements disabled. Snapshot hosts do not
claim live-journal timings. The performance command enables this option on Windows
and checks actual stage-call budgets alongside browser/transport measurements.
Changed observations assemble the full public encoding, hash it for the basis,
then add bounded revision metadata to those same bytes. ETags still hash the
exact final response. The snapshot host shares this hashing/stamping path.
Windows derives the basis and ETag from one unfinished SHA-256 state before the
closing brace, avoiding a second full-body hash scan. Both hashes still cover
their exact original byte representations. Cached encodings reserve bounded
stamp space to avoid growing/copying the body at commit. Snapshot transport
continues hashing its fixed final byte buffer for its ETag.
Windows candidate pictures resolve through an exact unit-ID lookup built once
from pinned unit order, avoiding a full unit scan for every returned output.
The overview defers review-item buttons until first opened and shows at most
60 per page. Counts and queue navigation cover all matching items. Paging
preserves playback; current queue actions reveal their corresponding list page.
Review summaries, filters and counts reuse the current language index instead of
rescanning every version on unchanged renders. Entries carry target IDs; the UI
resolves current board objects when opening or comparing an item.
See [architecture and next increments](../../docs/production-board-architecture.md)
for ownership boundaries, qualification limits and the follow-up sequence.

The storyboard shows at most 60 cards per page across all matching scenes.
Search and counts cover the full metadata; exact references and review targets
automatically reveal their page. Scene/language/search changes reset paging,
and page changes preserve selected playback. This bounds storyboard DOM only;
metadata and cue-sheet processing still cover the declared board.

The cue sheet creates its DOM on first opening, using the current language and
filters. Recording references and overview navigation can open it directly.
Once opened, it continues reconciling while hidden so auditions retain playback
and changed or removed exact recordings are retired promptly.
It shows 60 matching cues per page. Search covers all cues; recording references,
overview actions and Show audition reveal the right page. Changing language,
scene or search resets paging. Ordinary off-page rows are released. Only the
resident audition's group stays connected, for at most 60 visible groups plus
one off-page group. Visible candidate controls still cover each cue's candidates.

Auditions keep their exact player and playback position through unrelated
observations, search, scene filters and tab switches. A persistent banner can
show, pause or resume a hidden audition. Changed/missing/ambiguous recordings and
language changes pause and unload the old player with an explanation. Listen to
audition creates the sole player on demand. Switching auditions unloads the old
player and remembers up to 128 recent exact recording/preview positions in memory;
Resume audition restores a saved position. Changed/absent/ambiguous recordings
lose their saved position. Replacement media requires a fresh Listen action.
Selected-take clock changes do not seek an audition.

The selected recording's marker strip shows 60 markers per page and keeps
unchanged controls/focus across observations. Show current marker reveals the
playhead's marker without seeking or playing. A marker click seeks its current
sample on the selected recording's clock; absent previews disable those seeks.
Page browsing preserves playback, and cue/language changes reset the marker page.

Storyboard cards and scene groups now update in place. Unchanged exact picture
previews survive version additions and task observations. Inspector controls stay
intact on unrelated changes; relevant detail updates preserve an unchanged
preview and expanded source disclosure. Activity and overview rows retain stable
identity, and their actions resolve current metadata. Explicit Refresh retries
failed board/inspector images without replacing the image elements.

## What the board shows

- **Folio handoffs** open an exact review target and retain its portable return
  context through the same reference resolver. The
  [reader boundary](docs/folio-handoff.md) documents pinned Folio fixtures,
  capabilities, trusted-launch fragments and data-only return fallback. Actual
  Folio installation/mapping/return integration is a separate companion change.

- **Open reference** accepts a pasted picture, comparison or recording reference,
  bounded to 32,768 characters. It checks project/work/source, board pin when
  supplied (required for comparisons), unit identity, language, exact version
  artifacts and designations, and declared clock/target context. Invalid,
  missing, ambiguous or changed references produce an explanation without
  navigating or substituting another version. References supply metadata only;
  their URLs/paths are not accepted or fetched. Older single-version copies
  without a unit ID/board pin require a unique match of all remaining context.
  New copies include both fields.
  A single-version reference reveals its item/language and any declared panel
  target. A comparison opens in its reference language while leaving background
  filters, language and playback intact. Older observation bases are not treated
  as verified history: the exact assets must still match current observations,
  a notice explains an earlier basis, and any new copy uses the current basis.

- The cue sheet copies exact selected-take and returned-audition references
  (`reel.workflow-cue-reference.v1`). Each includes the pinned board, cue identity
  and language, selected take/sample clock, and recording asset; an audition also
  identifies its observed task. Opening reveals the exact cue or audition, clears
  conflicting filters, pauses playback and focuses its copy control. It never
  seeks using audition timing, autoplays, or selects a returned recording.
  Missing, changed or ambiguous recordings and changed selected clock context
  are refused. Preview URLs, paths and transcript text are excluded. Recording
  references are private review context, not approval or custody evidence.

- A language-scoped review queue built from the overview's existing references.
  Filter unselected candidates, absent preview/version declarations, or journal
  observations; move Previous/Next and open picture comparison directly from
  the sticky queue controls. New observations preserve the current item's key
  rather than its list position. Removed or filtered-out items stay explicit
  until the user chooses another item or restarts the queue. Changing language
  leaves the queue. Navigation records no review decision or completion and
  does not alter source selection. Scene/search filters do not hide queue targets.

- Side-by-side comparison for picture versions of the same cel/page. From the
  inspector, **Compare versions** defaults to a selected reference and the viewed
  candidate (or another available version). Each side keeps its designation,
  full uncropped preview, exact asset identity and copyable review reference.
  The dialog captures the current language and observation snapshot; later
  observations display a notice without replacing either reference. Reopen to
  include those updates. Comparison changes neither the inspected version nor
  selected cue playback, and does not approve or select assets. Narrow screens
  stack the references, with a persistent close control and Escape support.
  **Copy comparison reference** packages both displayed asset identities, their
  designations, the shared story/language/clock context, and the original board
  and observation pins in a versioned JSON reference. It excludes preview URLs
  and filesystem/journal locations. This is a private review reference, not a
  decision or a public receipt. Changing a comparison side updates the reference;
  background observations leave its original snapshot intact. If clipboard access
  fails, a selectable text fallback is provided.

- Search the current language by scene, story/display/semantic/asset ID, title,
  version label or linked cue text. Multiple words must all match; matching is
  case- and accent-insensitive. Scene scope applies to the cue sheet through
  declared unit spans. Counts explain the visible subset and empty results offer
  a way back. Search changes only the view and leaves selected cue playback running.
- Compact, comfortable and large cards, with per-scene and bulk expand/collapse.
  Collapsed scenes do not build card previews. Search temporarily reveals matching
  scenes; clearing it restores the prior collapsed state. Overview links clear
  conflicting filters and expand their target. These controls last for the current
  browser session and are not written into the pinned project.
  Scene, shot, and inspector version controls retain keyboard focus across live
  observation refreshes; a removed target falls back to a visible board control.

- A collapsible project overview, scoped to the current language across all
  scenes. Missing preview declarations, empty units, unselected versions and
  recordings, and journal observations needing attention link to the existing
  inspector, cue playback, or production activity. Opening a reference never
  selects an asset or starts playback. Preview declarations are not availability
  checks; snapshot mode does not imply live journal observations.

- Scene navigation, stable story/C IDs, selected/historical versions and visibly
  unselected candidates. Choosing a version in the viewer changes only the view.
- Language-specific cue text, the exact declared selected recording, playback,
  semantic marker seeking and cel highlighting on that recording's sample clock.
  Language switches use the new language's clock. No automatic playback.
- An inspector with exact asset identity/hash and recorded approval references.
  Approval authority is explicitly unverified.
- Live observations for specifically declared `(task, attempt, ticket)` journals.
  Returned image candidates appear on their declared unit without replacing its
  selected version. Incomplete/unavailable observations preserve the last view.

Journal state is observation, not proof of native custody. Even a journal's
`retained` state is displayed as **Retention recorded**, with
`native_custody_verified: false`. Native verification remains an explicit command
of the existing managed workflow. The board has no execution, retry, approval,
selection, issue-submission or publication endpoint.

## Manifest and preview boundaries

`model.rs` defines the strict `reel.workflow-board.v1` declaration. Each version
contains its artifact, designation, optional language and preview key. Each span
names a language-local cue and sample interval whose start matches the unit's
semantic marker. Media entries bind explicit absolute paths to exact artifacts;
an image derivative may declare its subject, without claiming verified derivation.
Cue previews must equal the selected take so a different proxy cannot silently
borrow its clock. Watch entries pin the canonical ticket digest and exact task and
attempt; each output binds an explicit path and target unit.

## Existing-film projection

`project-film` reads a private pinned `reel.workflow-film-board.v1` request and
passes its existing W2 inspection request through `film_inspect::inspect` against
the exact Git commit. It reads only admitted committed controls, including exact
source text and measured language-local alignment evidence. It does not inspect
the working tree's replacements or open referenced media. Partial clones and
missing historical metadata retain the inspector's refusal behavior.

On Windows, `project-native-film` reads the same pinned request through the
native film inspector. Its packet must declare each control artifact and match
the inspection's project and source commit. The native profile resolves the
exact bound records and streams. Media previews still use the board's explicit
preview bindings.

| Request field | Meaning |
| --- | --- |
| `schema` | `reel.workflow-film-board.v1` |
| `inspection` | The existing [film inspection request](../../docs/workflow-film-inspection.md), including exact control artifacts, identities, cue evidence, direction and approvals |
| `title`, `scene_title` | Display labels; no source text replacement |
| `language_labels` | Optional language ID → display name map |
| `language_order` | Optional complete list of inspected languages; the first is the viewer default. Duplicates or missing lanes refuse. |
| `assets` | List of `{asset, preview}` bindings for every inspected selected picture/take. `asset` is an exact artifact; `preview` is an optional key into `media`. Matching bytes under a different logical ID do not qualify. |
| `media` | Explicit preview bindings in the board format above; files need not be available during metadata projection |
| `tasks` | Optional existing watches; each output's `unit_id` is the source shared event's semantic ID |

A watched output can specify `cue: {id, language}` in place of `unit_id`.
The cue must exist in that language, and the journal packet must name the same
language. Returned WAV or MP3 files appear as unselected recordings under the
cue in the Cue sheet. Audition uses a separate player and leaves the selected
take, timing, and semantic markers intact.

Unit order comes from shared scene events; story and C IDs come from the existing
inspection identities. Versions retain each language's exact selected subject.
Intervals end at the next cel in the same cue or that cue's end, preserving the
inspector's opening-breath rule. Source marker words and selected-take clocks are
never translated, regenerated or copied between languages. Ambiguous simultaneous
picture cuts refuse instead of choosing a cel arbitrarily.

All recorded approval subjects/evidence artifacts are preserved in `approvals`,
including multiple references and historical subjects. The inspector shows exact
and different-subject references separately; neither is verified creative authority.
The generated board also records the raw projection-request artifact pin.

Export validates everything before exclusively creating `NEW_BOARD.json`, prints
its hash/length and never overwrites an existing file. On an interrupted write,
the partial new file remains evidence; do not adopt it without checking its pin.
The export is an ordinary private control file, not native retained publication.
Each request projects one existing inspection scene slice; this does not qualify
complete episode assembly, project adoption or native previews.

Preview files open lazily, verify SHA-256/length in bounded chunks and support
GET/HEAD and byte ranges through shared `reel-assets::loopback` transport. Windows
ordinary-file/directory guards and retained read handles prevent namespace swaps.
The macOS/Linux snapshot route instead serves only the verified buffer; changes
to the source afterward cannot change those response bytes. It provides no
ongoing namespace protection or native retained custody.
No directory listing, native acquisition, hydration, upload or cache engine runs.
This local file provider does not establish native record-to-leaf custody.

Bounds: 8 MiB manifest, 32 languages, 256 scenes, 2,048 units/cues, 4,096 declared
media entries, 128 journal watches, 16 MiB journal observations per refresh,
16 concurrent requests and eight cached preview readers. Individual previews are
limited to 128 MiB and declared preview bytes to 64 GiB. These are **viewer** limits;
they do not redefine film/master limits or qualify episode-scale assembly.
PNG/JPEG/WebP, WAV/MP3 and MP4 routes are permitted; this board renders image
versions and audio cues. SVG/HTML payloads are not executed as media.
Snapshot hosting additionally limits total preview payload to 256 MiB across
loading, cached and actively served buffers. It refuses temporary pressure with
503 instead of duplicating full buffers or evicting an active snapshot.

## Synthetic walkthrough

Choose a new absolute directory outside the repository. The example creates
synthetic PNG artwork, Spanish/English test tones with different clocks, a board,
and a fake workflow lifecycle. It makes no provider calls and proves no native
retention. Its printed SHA pins the raw board bytes.

```powershell
cargo run --manifest-path crates/reel-workflow-ui/Cargo.toml --example synthetic --locked -- create F:/YOUR-OWN-NEW-SAMPLE
# Use the printed board path and SHA with serve above.
cargo run --manifest-path crates/reel-workflow-ui/Cargo.toml --example synthetic --locked -- advance F:/YOUR-OWN-NEW-SAMPLE
cargo run --manifest-path crates/reel-workflow-ui/Cargo.toml --example synthetic --locked -- retain F:/YOUR-OWN-NEW-SAMPLE
```

`advance` introduces an unselected drawing candidate; `retain` records synthetic
retention. Neither changes the pinned source board or selected artwork. The sample
also writes `comic-board.json` for the alternate page label; pin it separately.

## Qualification and remaining acceptance

```text
cargo fmt --manifest-path crates/reel-workflow-ui/Cargo.toml -- --check
cargo clippy --manifest-path crates/reel-workflow-ui/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path crates/reel-workflow-ui/Cargo.toml --all-targets --locked
cargo test -p reel-assets --bin reel-editor-host --locked
node --check crates/reel-workflow-ui/src/board.js
```

Windows tests exercise the actual host, hostile routes, lazy bytes, range/HEAD,
tampering refusal and live candidate observations without selection changes.
Portable film tests inspect actual synthetic Git commits and exercise the CLI:
exact Spanish text despite dirty replacements, independent bilingual clocks,
stable C IDs across drawings, preserved historical/multiple approvals, missing
history, wrong logical binding, borrowed take previews, pins and no-overwrite.
The existing editor-host regression tests cover the extracted shared transport.
Desktop/narrow visual and browser playback acceptance remain required: the
available browser host was unavailable during author qualification. This slice
is not ready for production adoption based only on these protocol tests.

macOS/Linux snapshot tests use the same synthetic artwork and independent ES/EN
tones. They check actual HTTP bodies, stable in-flight responses during source
replacement, alias/nonregular-file refusal, budget reservations, duplicate
requests, overload recovery, deadlines and metadata privacy. The existing
three-platform UI CI matrix discovers these Unix tests through `--all-targets`;
Windows continues to run its guarded-host tests. Local protocol evidence does
not establish browser layout/audio acceptance or hosted qualification of a new
unpublished head.

Native preview-provider integration, complete multi-scene project projection, additional
music/effects/review-film shelves and W4 issue/fix/rebuild actions remain separate
work. Generic git-asset registration/guarded preview requirements are tracked in
[git-asset #75](https://github.com/giodl73-repo/git-asset/issues/75).

### Comic reading board

Use the prepared book control and the pinned receipt from its completed local
reading copy. Supply the source commit associated with that book selection.

```powershell
reel-workflow-ui project-comic PREPARED_BOOK REVIEW_DIRECTORY RECEIPT_SHA256 SOURCE_COMMIT NEW_BOARD
```

The projection checks the ordered page identities and reading-image and SVG pins
against both controls. The board shows page previews and lets you copy a page,
panel, or lettering review reference. It checks preview bytes when opened. The
source commit is a caller-supplied label. Approval and Git-asset custody are
separate from this board projection.
