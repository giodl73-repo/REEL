# PERFORM

**A local-first singing performance studio.** PERFORM connects a recorded song,
its score, its words, and a singer engine so a musician can correct the score,
shape a performance, render dry vocals, and compare takes against the source.

PERFORM is a separate Design Labs product alongside SCORE and REEL. SCORE
studies and reviews musical works. PERFORM makes and checks sung performances.
REEL assembles selected audiovisual works. These products exchange versioned
artifacts rather than private runtime internals.

## Product promise

Open a song and see its original recording, isolated vocal, accompaniment,
engraved score, lyrics, and performance evidence on one timeline. Correct
notes, rests, repeats, voices, syllables, pronunciation, breaths, and phrase
timing. Render the same reviewed musical form in different languages and
voices. Hear the dry vocal and a mix with the original accompaniment, compare
the take with the source, and export a reproducible receipt of every input,
model, edit, and output.

The initial proving project is CAIMITOS: 32 selected Spanish songs, working
English adaptations, original backing tracks, and machine-draft scores. Its
private recordings, poems, model weights, and human decisions stay in CAIMITOS
or its approved cache. PERFORM contains product code and synthetic/public
fixtures only.

## What the product owns

- A local editor for score, lyrics, audio evidence, singer lanes, and review.
- A score validator that marks uncertainty and compares notation with the
  performed recording without silently changing either.
- An engine host and model registry for local singing synthesis, including
  evaluation and later training/adaptation of consented or licensed voices.
- A render and mix pipeline for dry vocals, accompaniment mixes, and A/B
  listening, with stable hashes and provenance.
- Portable manifests and CLI contracts so CAIMITOS and other projects can use
  the studio without placing their private data here.

## First vertical slice

The first result is a reviewable 20â€“30-second passage: import a recorded song
and draft score; show note/lyric mismatches; correct a versioned performance
score; render Spanish and English dry vocals locally; mix each over the same
backing; and compare the three performances on one clock. The CAIMITOS pilot
will use *El guajiro pintor*, but the product test fixture must be unrelated
synthetic music. A second pilot must exercise changing singer roles.

This first slice is a quality test of the score, underlay, engine, and editor.
It is not a promise that existing singing models will pass. A new or adapted
engine is inside PERFORM's scope if they do not.

See [the architecture](docs/ARCHITECTURE.md) and [milestones](docs/MILESTONES.md).
The [product plan](PRODUCT_PLAN.md), [operating context](CONTEXT.md), and
[first wave](context/waves/PHASES.md) describe the build sequence and gates.

## Current state

The product runtime is moving to Rust. `cargo run -- render-openutau` is the
first Rust-owned engine boundary: it verifies the job, singer and vocoder
inventories, cached USTX, and installed OpenUtau core before invoking the local
OpenUtau adapter; it verifies and caches the dry WAV and writes a receipt.
Against the private Guajiro baseline it reproduced the prototype's exact
2,328,990-byte dry WAV (`8438ca8da3c7f940e6a0f82630902caeb4575837f6c6db2a46ec699a74a1c8bd`).
The score editor, preview planning, and browser server still run in the
earlier Python prototype and require Rust migration before PERFORM is all Rust.
The browser preview now delegates score preparation, singer binding, local
OpenUtau rendering, and exact-backing passage mixing to the Rust commands.
Rust [`audit-dry`](docs/DRY_RENDER_AUDIT.md) now verifies scored dry-vocal
render chains and produces source-linked signal prompts; it matched all 187
note prompts in the three private Guajiro English passages.
Rust [`mix-passage`](docs/RUST_MIXER.md) also renders an exact-backing PCM24
audition with a pinned receipt. Three private Guajiro passage mixes match the
Python prototype's clocks and peaks, with decoded samples within one 24-bit
step. Rust [`assemble-song`](docs/RUST_ASSEMBLY.md) now verifies and combines
source-linked passage vocals on one full-song backing clock. The 150-second
private Guajiro guide matched the Python assembly's clocks and decoded audio
within one 24-bit step. The V2 assembly contract also permits separately
scored male, female and chorus passages to overlap on that clock. This has a
synthetic mixing test; no private duet audition is selected. The browser editor
remains a Python prototype path.
See [the runtime decision](docs/RUST_RUNTIME.md).
The [four-role product review](docs/reviews/2026-09-27-product-role-review.md)
names the remaining first-song and Rust workflow acceptance gates.
Rust `suggest-roles` prepares source-bound candidate lane defaults from an
exact owner decision while preserving imported notes and existing lanes. The
Rust singer binder checks selected note lyrics, pitches, tick positions and
durations against the cached effective score before either a single singer or
a role-specific engine job is created. The private Guajiro pilot opens its
188 Spanish and 187 English male-lead defaults
in separate review workbenches; these are not accepted casting. The
[note reconstruction path](docs/NOTE_RECONSTRUCTION.md) now includes Rust
`review-notes`, which verifies cached source evidence and groups written,
acoustic, octave and unknown hypotheses by phrase. It measures isolated-vocal
energy in score-spaced gaps but does not classify their cause or amend a score.
Frame-level pYIN, alignment, and local AI comparison remain planned.
See [role defaults](docs/ROLE_DEFAULTS.md) for the Rust command and evidence
contract.
The [rhythm corpus command](docs/RHYTHM_CORPUS.md) inventories selected singer
sheets and an unselected draft by pulse, note duration, ties and multi-note
syllable spans. Its report is read-only review evidence, not a correction.
The [word clock comparison command](docs/WORD_CLOCK_COMPARISON.md) checks exact
event clocks and compares common two- and three-syllable words across songs.
It labels score and vocal timing methods separately and emits listening prompts.
It also reports whether a pooled prompt survives comparison with references
using the target's declared timing method.
The [short note slot comparison](docs/SHORT_SLOT_COMPARISON.md) connects a V2
dry-audit note to its full performed word and syllable position, then gives
each other source-current song one median slot without editing the score.
The same Rust module can now [screen every source-verified corpus slot](docs/SHORT_SLOT_COMPARISON.md),
including single-syllable words, for cross-song listening leads.
The [score-to-recording calibration](docs/WORD_CLOCK_COMPARISON.md#score-to-recording-calibration)
checks a score word set against a cache-bound recording word/phone ledger,
preserving repeated-word order and excluding unresolved phones from prompts.

The first local workbench is implemented: a cache-verified song-session import,
candidate edit ledger, conservative event screens, and a browser passage viewer
with synchronized original/vocal/backing playback and source MusicXML measures,
rests, and lyric notes linked to event IDs. The first private CAIMITOS
passage runs through it; project media and lyric bytes remain outside this repo.
An imported dry vocal can now be mixed over the exact cache-verified backing
passage through a versioned mix job. The WAV and receipt are stored by hash in
the supplied cache; the job remains an unselected audition. This path has passed
synthetic audio and permission-scope tests. A private Guajiro English passage
now runs through the score-bound OpenUtau mix path; its take is unselected.
The first complete Guajiro English technical guide now assembles three
source-linked passages on the selected 150-second backing clock. The assembler
checks source-event coverage, exact backing, passage mix receipts, dry vocals,
and OpenUtau score/render chains before writing an unselected WAV and receipt.
The private song package remains in CAIMITOS.
PERFORM also has a local `audit-source-pitch` command for a cache-verified
isolated vocal and a source-linked performance score. It reports stable
source-versus-draft register differences as listening prompts, including
uncertain and short windows. It never changes or selects a score note.
The local workbench can load that report with `--source-pitch-audit` and lets a
musician select each flagged note and hear its isolated or original vocal
context on the score clock.
It also groups source-linked notes by performed phrase for singer-role review.
A listener may hear the source and save a versioned male, female, chorus, duet,
or unknown lane candidate for that phrase; the imported score stays fixed.
The score transfer also imports an existing USTX underlay into a separate
source-linked performance score, preserving note merges and splits, and exports
a singer-free USTX for local engine selection. The Guajiro English guide maps
61 notes to 62 source events with two merges and one split. Its notes, wording,
roles, and pronunciation remain draft material. The browser can now edit those
performance notes into a separate candidate file while preserving their source
links and imported bytes.
Its 62 imported pitches and singer roles remain unapproved. A first local
OpenUtau adapter now verifies a registered synthetic singer, vocoder, pinned
runtime and cached USTX, then renders a dry WAV with a cache receipt. A private
six-note Spanish pilot rendered twice to the same output hash. A second,
English-recorded male DiffSinger model rendered Guajiro's full 61-note working
passage and two first-line pitch variants. Its lower Soil mode and each exact
output are pinned in private receipts; same-job Leif output can differ by one
PCM16 step. The English wording, score correction, singer choice, vocal
naturalness, and a selected full-song performance remain open.
The product-owned [synthetic two-lane fixture](fixtures/synthetic-two-lane-v1/README.md)
now supplies actual generated audio and MusicXML with a known wrong note,
70 ms syllable, repeat and singer handoff. Its analysis labels each for review
without modifying the source. In the private first song, the owning CAIMITOS
project has also opened all 188 Guajiro events and an unapproved 188-note
Spanish draft in the same workbench.

## Run a local session

Python 3.10 or later is required. The editor uses only the standard library.

```powershell
py -m perform validate <session.json> --cache-root <project-cache>
py -m perform analyze <session.json> --cache-root <project-cache> --out <review-events.json>
py -m perform serve <session.json> --cache-root <project-cache> --candidate <candidate.json> --port 8765
```

Open `http://127.0.0.1:8765/`. The server binds only to loopback, verifies all
source hashes before starting, and writes only the separate candidate path.
The imported session and cache objects remain unchanged. Run synthetic contract
checks with `py -m unittest discover -s tests -v`.
Add `--performance-score <score.json> --score-candidate <score-candidate.json>`
to open the separate sung-note editor. The performance score must already be
registered in the local cache. Edits are draft proposals; the source-event
links cannot be changed through this editor.
Add `--audition-receipt <cached-whole-song-assembly-receipt.json>` to play a
previously assembled dry-vocal guide over its exact backing in the same source
clock. The workbench verifies the receipt, job, source-event coverage, backing,
and cached WAV before exposing an **unselected** audition mode. Candidate edits
do not alter this pinned audio; render and assemble again to hear an edit.
Add one `--dry-audit <cached-audit.json>` per passage to show verified
source-linked listening prompts above the score. Each prompt selects the
performance note and plays a short context excerpt from the pinned audition.
The report, dry vocal, passage score and render assets must still match the
project cache and the pinned audition's exact passage chain; this queue does
not change the draft or pinned audio.

To mix a locally rendered dry WAV after it and its engine model are registered
in the owning project's cache, install `requirements-audio.txt` and create a
`perform.mix-job.v1` JSON file matching `schemas/mix-job-v1.schema.json`:

```powershell
py -m perform mix <session.json> <mix-job.json> --candidate <candidate.json> --cache-root <project-cache> --out-dir <private-output-directory>
```

The job pins the candidate, backing, dry WAV, engine/model, language, gain, and
unselected state. A human-voice job also requires a hash-verified, project-owned
permission record bound to that speaker, model, private-audition use, processing
mode, and language. PERFORM checks its declared scope; the owning project must
confirm the actual human decision.
For `engine_id: openutau-diffsinger`, include the cached `performance_score`,
`engine.render_job`, `engine.render_receipt`, `engine.singer_id`, and optional
`engine.voice_color`. PERFORM checks every note's pitch, lyric, and clock in the
render USTX against the performance score, then verifies the receipt and dry
WAV before mixing. The score and mix remain unselected drafts.

## Local synthetic singer engine

Register an installed singer and vocoder with `register-model`, using a
cache-registered source archive and a terms reference, then verify them with
`verify-model`. The bundles inventory every installed file by hash. Create a
`perform.openutau-job.v1` JSON file with cached USTX and runtime-core assets,
bundle hashes, singer ID, language, and `technical-audition-only` state. Run:

```powershell
py -m perform render-openutau <job.json> --singer-bundle <singer-bundle.json> --vocoder-bundle <vocoder-bundle.json> --runtime-root <OpenUtau-install> --singer-root <installed-singer> --vocoder-root <installed-vocoder> --cache-root <project-cache> --out-dir <private-empty-output-directory>
```

This Windows host requires PowerShell 7 and an installed OpenUtau binary. It
currently supports one track and one voice part with a synthetic singer. It
waits for phonemization, rejects empty or silent output, and records dry WAV
frames, sample rate, peak, model bundle hashes, host hash, runtime core, and
cached output. A job may pin a singer voice color; the receipt records it and
the host rejects a color the installed singer lacks. The verified singer root
must resolve to that singer ID inside the installed OpenUtau directory. The
owning project keeps model terms and selection decisions.

For a score transfer, install `requirements-score.txt`. The import reads only
the exact USTX asset named by the song session. The export leaves the singer
unset and does not imply that its pitches or words were approved:

```powershell
py -m perform import-ustx <session.json> --source-key english_underlay --language en --cache-root <project-cache> --out <performance-score.json>
py -m perform export-ustx <session.json> <performance-score.json> --out <unselected-score.ustx>
```

The JSON score keeps stable performance-note IDs and source-event links, so a
short source note can be absorbed or one event split across two sung notes.
Pass `--candidate <score-candidate.json>` to the export command to apply saved
pitch, clock, lyric, and lane edits. Phonetic ideas are kept in the candidate
but are not transferred to a singer until a phonemizer and voice are chosen.
The owning project must cache and register these private derivatives before
another producer uses them.

The Rust score-preparation path applies a saved candidate and writes a
cache-verified effective score, singer-free USTX, and receipt:

```powershell
cargo run --locked -- prepare-score <session.json> <performance-score.json> <score-candidate.json> <project-cache> <new-output-directory>
```

All three input files and every session source must already be present in the
cache. The command rejects stale score hashes, invalid source links, overlapping
notes in one singer lane, and phonetic hints that need a chosen singer. It never
edits the imported score. Its `technical-audition-only` receipt is an interchange
record, not a singer assignment or approval of a score or performance.

## Whole-song audition

After rendering and mixing each passage, create a
`perform.song-assembly-job.v1` document following
[`schemas/song-assembly-job-v1.schema.json`](schemas/song-assembly-job-v1.schema.json).
It names the full song session, exact backing hash, and each passage's
cache-registered session, candidate, mix job and mix receipt in clock order.
Run:

```powershell
py -m perform assemble-song <assembly-job.json> --cache-root <project-cache> --out-dir <private-empty-output-directory>
```

The assembler requires every full-song source event exactly once, checks each
passage against its song source and score-bound render chain, and writes one
full-clock mix with a global peak scale. A historical phrase-label difference
is named in the receipt; pitch, timing and source ID differences fail. It does
not approve the words, score, singer, mix or release.

## Dry-vocal review prompts

For a score-bound passage that already has a cached dry vocal, run:

```powershell
py -m perform audit-dry <session.json> <mix-job.json> --candidate <candidate.json> --cache-root <project-cache> --out <new-audit.json>
```

The versioned [V2 audit report](schemas/dry-render-audit-v2.schema.json) names
every performance note and its source events, measures note-level RMS and peak,
and flags lyric-bearing note slots under 120 ms or a quiet slot between adjacent louder
notes. The command verifies the score, model, render receipt and dry WAV chain
before measuring. A prompt asks for listening; it does not classify a phoneme
as defective or repair the score. The workbench also opens historical
[V1 audits](schemas/dry-render-audit-v1.schema.json), displaying their short
prompts as note slots because a note need not begin a word.

## Versioned score-candidate preview

Rust can now bind a cache-verified `prepare-score` receipt to one registered
local synthetic singer and emit a singer-specific USTX, OpenUtau engine job, and
[binding receipt](schemas/singer-binding-receipt-v1.schema.json):

```powershell
cargo run --locked -- bind-singer <score-preparation/receipt.json> <synthetic-profile.json> <project-cache> <new-output-directory>
```

The command requires one score lane and matching Spanish or English language.
Multiple roles need separate passage jobs and the existing role-aware assembly
contract. This command prepares an engine job; it does not render or select a
take. The browser preview planner calls this Rust command after `prepare-score`
and retains both Rust receipts in its versioned plan. Its rendered audition now
uses Rust `render-openutau` and `mix-passage`; the browser server remains Python.

For a prepared score with male and female lanes, bind each lane with a distinct
profile that declares the matching `role`:

```powershell
cargo run --locked -- bind-role <score-preparation/receipt.json> <role-profile.json> male <project-cache> <new-output-directory>
cargo run --locked -- bind-role <score-preparation/receipt.json> <role-profile.json> female <project-cache> <new-output-directory>
```

Each command exports only that lane's notes and records the requested role in
the binding receipt. It rejects a missing lane, mismatched profile role, or
reuse of the output directory. A role label is a technical assignment, not an
acoustic or casting judgment. Chorus requires an ensemble contract and remains
outside this solo-lane command.
Installed singer IDs may contain version dots, as in the registered Kasori
bank, but must remain a single safe path component.

A project can test a saved performance-note candidate through the local
synthetic OpenUtau engine without replacing the imported score or an earlier
audition. A project-owned
[`perform.openutau-preview-profile.v1`](schemas/openutau-preview-profile-v1.schema.json)
pins the synthetic singer and vocoder bundles, runtime core, terms, phonemizer,
voice color, language, private-use scope, and mix gain. Run:

```powershell
py -m perform preview-openutau <session.json> --candidate <event-candidate.json> --performance-score <imported-score.json> --score-candidate <note-candidate.json> --profile <private-profile.json> --cache-root <project-cache> --out-root <private-output-root> --prepare-only
py -m perform preview-openutau <session.json> --candidate <event-candidate.json> --performance-score <imported-score.json> --score-candidate <note-candidate.json> --profile <private-profile.json> --cache-root <project-cache> --out-root <private-output-root> --runtime-root <OpenUtau-install> --singer-root <installed-singer> --vocoder-root <installed-vocoder>
```

The first command creates a versioned [plan](schemas/openutau-preview-plan-v1.schema.json),
effective score, singer-free USTX, singer USTX and engine job. The second
renders the dry vocal and an exact-backing mix with a
[receipt](schemas/openutau-preview-receipt-v1.schema.json). Its directory ID
changes when an input, profile, or relevant implementation changes. It
refuses to overwrite a completed preview. This route supports one synthetic
singer lane; a saved phonetic hint fails explicitly because singer-specific
phoneme export is still open. The owning project retains private bytes and
human decisions.

Score candidate application and singer-free USTX export in this route now run
through Rust `prepare-score`. The plan retains its cache-verified preparation
receipt and binds its identity to the Rust executable hash. Set
`PERFORM_RUST_BIN` to an exact prebuilt binary, or let the local command build
the repository's debug binary with `cargo build --locked` before previewing.

The local workbench can render and play a saved candidate when `serve` is
given `--preview-profile`, `--preview-out-root`, `--preview-runtime-root`,
`--preview-singer-root`, and `--preview-vocoder-root` alongside its performance
score and score-candidate paths. **Render saved candidate** creates or reopens
the exact versioned take, then adds it to the source-clock player. A passage
mix beginning at audio time zero is aligned to its session start. Editing a
note marks the loaded take as older than the current candidate. The server
checks the cached engine, dry vocal, backing, mix receipt and output chain
before reusing an existing take. The owning project configures the profile.

## License

PERFORM-owned software uses MIT. Owned original non-software content uses
CC BY-NC 4.0. Recordings, lyrics, voice models, and other source material retain
their own terms. See the [scoped license notice](LICENSE.md).
