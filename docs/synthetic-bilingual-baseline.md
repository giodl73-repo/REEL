# Synthetic bilingual scene baseline

This D01/D02 fixture uses the existing `reel-workflow-native` route and unchanged
SDK dependencies. It supplies generated inputs, portable planning checks and an
explicit Windows retained-scene qualification. It does not complete the entire
[bilingual revision checklist](review-readiness.md#bounded-demo-acceptance).

| Lane | Language | Cue duration at 48 kHz | Shared `door-opens` marker | Cels |
| --- | --- | ---: | ---: | --- |
| es | Spanish | 48,000 samples / 24 frames | 16,000 samples / frame 8 | C100, C101 |
| en | English | 72,000 samples / 36 frames | 32,000 samples / frame 16 | C100, C101 |
| control | Spanish control scene | 48,000 samples / 24 frames | 24,000 samples / frame 12 | control-A, control-B |

All lanes use 24 fps. ES/EN reuse identical generated cel bytes and logical cel
identities while keeping distinct cue recordings, marker positions and control
pins. The control scene has different cel identities and artwork. Audio is
deterministic stereo PCM24 test tones, not speech, translated performance or
listening qualification. The language labels exercise edition separation.

## Generate inspectable inputs on any supported Rust host

Configure build and temporary roots outside the checkout, then choose a new
absolute output directory whose parent exists outside the source tree:

```text
cargo run --manifest-path crates/reel-workflow-native/Cargo.toml --features film --example bilingual-baseline --locked -- NEW_ABSOLUTE_DIRECTORY --apply
```

Each lane contains the existing production, cue-relative and scene-delivery
contracts, two PPM cels, one WAV and `baseline.json`. That manifest pins all six
inputs by relative name, hash and length. `baseline-inputs.json` joins the lane
manifests and actual compiled plans; stdout reports its raw hash and length.
Without `--render`, the example calls only the existing scene planner, with no
pool, provider, hydration, admission or selection. An optional
[cross-platform local render/check](cross-platform.md) accepts explicit media
executables without adopting a native store. Existing output directories refuse; failures
preserve the partial new directory for inspection.

The same generated fixture is used by
`crates/reel-workflow-native/tests/bilingual_baseline.rs`. Portable checks cover
independent clocks, shared bytes, control-scene isolation, corrupt input pins,
borrowed-language manifests and preservation of an existing output directory.

```text
cargo test --manifest-path crates/reel-workflow-native/Cargo.toml --features film --test bilingual_baseline --locked
```

## Explicit Windows retained-scene qualification

Run from clean committed source so the captured Git revision identifies the
fixture. This opt-in test reuses the existing native snapshot/film harness and the same
generated inputs. It requires a separately enrolled **synthetic** native pool;
the test does not initialize a pool or discover machine/project stores. Configure
the following in an isolated Windows shell with external build/temp roots:

- `REEL_NATIVE_INPUT_FIXTURE`: an existing synthetic native fixture JSON accepted
  by the existing snapshot harness (`source` and exact `annex` tool bindings).
- `REEL_TEST_FFMPEG` and `REEL_TEST_FFPROBE`: explicit admitted Windows executables.
- `REEL_BILINGUAL_BASELINE_EVIDENCE`: a new absolute directory outside source,
  with an existing parent. All evidence and original lane operations are retained.

```text
cargo test --manifest-path crates/reel-workflow-native/Cargo.toml --features film --test snapshot bilingual_native::synthetic_bilingual_baseline_retains_original_inputs_and_outputs --locked -- --ignored --exact --nocapture
```

The wrapper records `started.json` before native lane execution. Each lane uses
the existing exact snapshot, guarded input publication/readback, native producer,
independent output checks, original-operation recovery, retained publication and
slot close. It verifies sample/frame counts against the generated lane and binds
the actual delivery receipt to the retained result's hash and length. After close,
it checks retained protection for every original input and reopens those exact
bytes while holding the retained session. Old outputs also reopen after source
advancement through the existing harness.

Evidence includes the original packet/source/runtime bindings, admission,
`verified-inputs.json`, `retained-inputs.json`, candidate, retained acknowledgement,
close and completion. `baseline-complete.json` is written only after all three
lanes succeed; it joins their exact output artifacts, original packets, retained
acknowledgements and evidence-file hashes/lengths, including `started.json`.
The test prints the completed report's raw hash and length. The generation-only manifests
keep their custody/render flags false; native observations are separate records.
No input/output custody claim follows merely from deserializing those records.

On failure, preserve the root, original source, requests, attempts and receipts.
The wrapper refuses an existing root. It is not a recovery command: reconcile
each original native operation using the existing harness/runtime contracts;
do not use a new root to hide an uncertain job or repeat a provider effect.

## Qualification boundary

The implementation adds fixtures and examples, not a production command or SDK
adapter. Windows compilation and the explicit native run must be recorded on an
appropriate Windows host. Portable checks cannot establish native custody.
The subsequent cross-platform slice renders/checks this generated media on
macOS through cooperative local files. That independent pixel/PCM evidence is
separate from Windows native custody. The unchanged byte-retention contracts
remain responsible for the explicit Windows retained qualification above.

D01/D02 remain open for final Windows evidence, captions and downstream baseline
episode assembly. D03–D10 remain open for findings, repairs, selection, affected
assembly rebuilding and visual acceptance. This slice activates no provider,
changes no production binding, and does not qualify public git-asset adoption/P4.

Producer-applied Editor/Sound/Provenance review: preserve C/story identity across
editions; keep the two sample clocks independent; distinguish generated tones,
planned inputs, guarded reads and retained-byte verification. These are author
checklists, not independent review or creative approval.

## Local implementation checks

At original baseline commit `05a10d88`, on macOS arm64 with Rust/Cargo 1.99.1,
the isolated native workspace passed all
29 ordinary tests with `--features film` (including four baseline tests) and
25 without that feature. Strict Clippy passed for both all-target configurations;
formatting and whitespace checks passed. SDK source-pin tests remain unchanged.
The example generated the same controls/report in separate fresh roots, and
explicit missing-apply, source-tree and existing-directory invocations refused.
These are portable checks; the Windows-only module was not compiled or executed
on this host, and no new rendered or retained-media result is claimed.
