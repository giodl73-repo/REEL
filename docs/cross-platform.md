# Cross-platform local workflows

REEL's scene renderer and checker run through explicit local-file providers on
Windows, macOS and Linux. Managed annex storage, mandatory namespace protection
and contained production use separate platform adapters. A portable media check
does not establish native retained custody or production adoption.

## Current surface

`reel capabilities --output json` reports compiled platform surfaces without
opening tools, repositories or caches. `guarded_tig_input_paths` describes
compiled Windows support, not verified custody. External tools must still be
supplied; `native_custody_verified` is always false for this metadata report.

| Workflow | Windows | macOS / Linux | Evidence boundary |
| --- | --- | --- | --- |
| Manifest/scene planning and metadata contracts | Available | Available | Rust/source and contract checks |
| Bilingual fixture input generation | Available | Available | Exact generated input hashes and independent clocks |
| Local bilingual render/check | Available | Available | Explicit FFmpeg/FFprobe, decoded pictures and PCM; cooperative owned files |
| `reel-workflow-ui check` | Existing guarded file check | Bounded pinned metadata snapshot | No preview/journal reads or custody claim |
| Guarded board `serve` and live journal previews | Existing Windows host | Not available | Native guard requirements remain in effect |
| Board `serve-snapshot` previews | Use existing guarded route | Local snapshot implementation | Verified private buffers, no live journals or native custody |
| Managed annex jobs, retained close and contained workers | Existing qualified Windows routes | Native provider qualification remains open | No fallback from a refused native guard to cooperative files |

## Render the baseline on this host

Install or supply trusted FFmpeg and FFprobe executables for the current host.
They remain external tools; the example installs nothing and never falls back
to ambient executables when explicit tool paths fail. Choose a new absolute
output directory outside the source checkout, and configure external Cargo
build/temp roots as described in [installation](setup/install.md).

```text
cargo run --manifest-path crates/reel-workflow-native/Cargo.toml --features film --example bilingual-baseline --locked -- NEW_ABSOLUTE_DIRECTORY --apply --render --ffmpeg ABSOLUTE_FFMPEG --ffprobe ABSOLUTE_FFPROBE
```

The original generation-only invocation still works without `--render` or media
tools. Rendering uses the existing `scene_delivery::render_with_inputs` and
`check_with_inputs` operations, with the supplied executable paths. It produces
`es/delivery/review.mp4`, `en/delivery/review.mp4`, a control scene, masters and
D/M/E/mix stems. It checks each language's sample/frame count and semantic cut,
decodes both cel positions, and compares decoded D/mix PCM with the original
generated recording.

`baseline-inputs.json` remains an input-only record. A separate
`baseline-render.json` records actual output/receipt hashes, platform,
architecture, executable hashes and version strings. Executable pins are checked
before and after the rehearsal. They are observations of cooperative local
files, not mandatory runtime guards or a process sandbox. No native protection,
retained-owner, selection or publication claim is added.

Existing output roots and delivery directories refuse. All declared fixture
inputs are checked before media tools execute; a failed explicit program never
selects another program from PATH. On an error, preserve the original root and
its receipts for diagnosis. This command does not resume a native retained job.

## Check board metadata without a Windows host

```text
cargo build --manifest-path crates/reel-workflow-ui/Cargo.toml --locked
reel-workflow-ui capabilities
reel-workflow-ui check BOARD.json RAW_SHA256
```

The `metadata_check` capability is available on all hosts. The command checks
the exact bounded board bytes and validates the declared identities and language
clocks. macOS/Linux use an in-memory snapshot after hash verification; symbolic
link files, non-regular files, oversized inputs and invalid metadata refuse.
Unix opens additionally use no-follow/nonblocking flags before checking the
held file type. A Unix-only direct `libc` dependency reuses the already locked
crate version; no vendored SDK source or SDK revision changes.
Referenced previews and journals can be unavailable: checking metadata opens none
of them. This grants no ongoing namespace protection. Windows keeps its original
guarded loader. Hosting/preview capabilities report their actual platform
support. `serve` stays Windows-only; the separate [snapshot host](board-snapshot-host.md)
now provides macOS/Linux image/audio previews with a 256 MiB aggregate payload
bound. It freezes metadata, verifies previews before serving and explicitly
disables live journal observations without changing the Windows guards.

## Qualification and CI

The actual-media test is opt-in locally so ordinary builds need no FFmpeg install:

```text
cargo test --manifest-path crates/reel-workflow-native/Cargo.toml --features film --test bilingual_baseline --locked local_render_checks_actual_bilingual_pixels_pcm_and_independent_clocks -- --ignored --exact --nocapture
```

Set `REEL_TEST_FFMPEG` and `REEL_TEST_FFPROBE` to explicit absolute executable
paths before running it. The test uses generated temporary media and performs no
provider calls, native store enrollment, job selection or asset retirement.

CI now declares the portable baseline/media job on Ubuntu, Windows and macOS,
and runs board contract/CLI tests on all three platforms. The existing required
Rust gates aggregate the new media job; its failure, cancellation or unexpected
skip cannot yield success. Existing Windows-native checks remain present.
CI uses FFmpeg 8.1 on Linux/Windows and the verified Homebrew 9.1 series on
macOS. Both macOS executable versions must match before exposing their paths;
the unavailable OSXExperts download is not used or silently substituted.
The actual executable versions and hashes are
recorded by the rehearsal, rather than assuming different distributions match.
At baseline head `840cceb6`, [all 25 CI jobs passed](https://github.com/giodl73-repo/REEL/actions/runs/46440968051),
including portable media and board checks on all three platforms; [assembly qualification also
passed](https://github.com/giodl73-repo/REEL/actions/runs/46440968672).
The recorded media versions were n8.1.3-1018-g945159fc5b-20261130 on Linux/Windows
and 9.1 on macOS. Those results qualify that head, separately from the later
local-only snapshot-host implementation. Hosted snapshot-host qualification
remains pending publication and review.

Local verification on macOS arm64 used Rust/Cargo 1.99.1 and temporary native
FFmpeg/FFprobe executables reporting 6.0. All three scenes rendered; independent
pixel and exact PCM checks passed. This qualifies the generated rehearsal on
that host/runtime combination, not arbitrary tools, all media features or
managed native storage. See the [baseline contract](synthetic-bilingual-baseline.md)
and [architecture boundaries](architecture.md#execution-and-trust-boundaries).

The local native suite passed 30 ordinary tests plus the explicit actual-media
test; the UI suite passed 11 tests. Both affected workspaces passed strict
Clippy and formatting checks. The 12 CI-script tests, workflow actionlint and
documentation link/anchor checks passed. These local results do not replace
hosted results for a different source head.

Technical checklist review used the editor and sound-designer lenses: the
decoded cut pictures match each independent language clock, and decoded D/mix
samples match the generated source exactly. This fixture has no speech or
captions and establishes no translation, accessibility or creative approval.
The provenance/pitfall review confirmed synthetic-only inputs, separate input
and output records, false adoption/selection fields and no vendored SDK edits.

## Further platform work

The local macOS/Linux snapshot host implements the next preview layer with
immutable buffers and bounded serving memory. Its browser and hosted
qualification remain separate from local HTTP checks. Live Unix journal
observations and a qualified native Unix file-protection provider remain open.
Native managed storage requires a separately reviewed upstream provider and
consumer qualification. Keep those guarantees explicit; do not remove Windows
guards or patch vendored SDK source to make an unsupported native route run.

## Release packages

The tagged release workflow now declares macOS alongside Windows and Linux.
Each platform publishes a distinct ZIP containing `reel`, `reel-tig-scene`,
`capabilities.json`, license notices and a README linking to platform-boundary
documentation. macOS archive names
include the actual runner architecture (`ARM64` or `X64`), rather than assuming
the runner matches the local MacBook. This does not create a signed/notarized
app, bundle FFmpeg or Chromium, or qualify native Unix custody. Hosted release
qualification remains pending publication of these changes.

## Cooperative animation revision regression

With FFmpeg/FFprobe on PATH and an explicit Chromium-compatible executable:

```sh
REEL_TEST_BROWSER="/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge" \
  cargo test --locked --features tig --test tig_inputs \
  animation_revision::real_animation_revision_reuses_control_and_reopens_historical_tig_snapshot \
  -- --ignored --exact
```

This synthetic test reads a small exact selected input through TIG's existing
provider, captures moving browser actors on two independent frame clocks, and
records owner-executed results through the changed-only planner. A revision
rebuilds the affected lanes while preserving an unrelated control. A lost
completion acknowledgement leaves the prior state unchanged; replay requests
the same action identity and adopts the already rendered result without a
second render. Archived TIG metadata reopens the historical selection without
substituting the latest source. Browser receipts recheck each generated video.

Recovery recomputes the plan in a separate CLI process and reuses the original
result receipt. Historical metadata opens with the synthetic Git repository,
records and definitions offline; exact historical payloads remain explicitly
enrolled in the test-owned provider.

This is a cooperative test-owned workflow, not a new cache engine, retained-job
recovery service, bilingual speech/PCM acceptance, or a native custody claim.
The producer SDK pin and the separate public SDK-adoption lane remain unchanged.
