# Wave: BERTICA-driven production hardening

## Goal

Turn repeated BERTICA animatic production costs into portable REEL v0.2
contracts and deterministic CLI transformations without copying private assets
or creating a consumer runtime dependency on REEL internals.

## Pulses

| Pulse | Title | Status | Outcome |
|---:|---|---|---|
| 01 | Production contract and conform | complete | Add untimed planning, speaker cues, protected pauses, atomic conform, source coverage, privacy egress, lineage, quality checks, migration, and sanitized acceptance fixtures. |
| 02 | Asset-backed animatic adapter | complete | Add deterministic FFmpeg still-animatic rendering and provenance-rich artifact reports. |
| 03 | Hardening and adoption | complete | Added CI/release/install guidance, completed 12/12 read-only BERTICA migration validation, rendered a 7.500-second Windows/WSL FFmpeg proof with A/B variants, and documented the consumer handoff. |
| 04 | Executable voice performance | complete | Added exact-span performance direction, Chatterbox/generic compilation, executed-versus-advisory disclosure, atomic path-free receipts, re-verification, sanitized fixtures and v0.2.15 CLI tests. |
| 05 | Scoped cadence evidence | complete | Separated emotion scope, register, contour, terminal boundary, relative pitch and joins; added explicit IndexTTS 2.5 capability disclosure plus path-free, hash-bound prosody evidence that detects a requested fall rendered as a rise. |
| 06 | Music reconstruction foundation | complete | Added the provider-neutral `reel-music` crate, immutable raw-PCM and exact timebase contracts, neutral identity proof, typed repair plans with complete changed/locked coverage, specialist roles, synthetic fixtures, and Windows/Linux validation. |

## Invariants

### 2026-10-20 bounded version controls and read-only legacy protections

Pulse 09 adds explicit version-control base/patch compaction and compatible
legacy protection exports. See docs/asset-version-index-v2.md. No consumer
checkout is modified by reading its protections; actual apply keeps its gates.

### 2026-10-20 verified redundant-copy removal

Pulse 08 adds an explicit guarded Windows hot-copy removal command, immutable
journals and recovery. See docs/asset-demotion-v1.md. Active admissions and
unsupported consumer metadata hold maintenance; no archive/last-copy retirement
is introduced. Private production pilot evidence stays upstream.

### 2026-10-20 advisory configurable tier planning

Pulse 07 adds read-only baseline/delta tier proposals and metadata freshness
checks in reel-assets. See docs/asset-tiering-v1.md. There is no apply or deletion
API in this slice; private consumer inventory remains upstream.

### 2026-10-20 project-configured asset custody and accounting

Extracted the shared local custody/version/LFS/job implementation into the
`reel-assets` crate, with synthetic compatibility fixtures and project-configured
read-only accounting. Private consumer data remains upstream. See
`docs/asset-project-v1.md` and the matching dated handoff for scope and validation.
The report never authorizes deletion, archive probing or creative selection.

### 2026-09-09 episode consumption and comparative review

Added exact decoded scene-to-episode picture/audio verification, D/M/E
recombination, continuous timestamp checks, explicit external-layer dispositions
and cut-boundary review findings. Intentional boundaries bind exact scene receipts.
Added native scene A/B review with identical dialogue and three sound variants,
reusing the existing audio-quality gate. See `docs/episode-delivery-v0.1.md` and
the matching review/handoff for measured scope and remaining creative checks.

### 2026-09-09 compiled scene delivery

Added the scene-delivery plan/render/check bridge from the cue-relative compiler
to exact sample-addressed D/M/E and globally partitioned picture frames. The
contract enforces composition limits and explicit missing/silent bus choices,
retains FFV1/PCM masters, and separately encodes review media. The existing VFX,
caption and changed-only tools retain ownership of their specialized operations.
See `docs/scene-delivery-v0.1.md`, `docs/reviews/2026-09-09-scene-delivery.md`, and
`docs/handoff/2026-09-09-scene-delivery.md` for adoption limits and evidence.

- REEL never uploads or copies BERTICA private photographs, voice, manuscript
  text, or binary renders.
- Transformations create derivatives and do not overwrite planning sources.
- Human approval is referenced, never inferred.
- Child implementation commits precede TRACKER pointer updates.

## Validation

### 2026-10-21 native alignment metadata inspection

Scene contexts can opt into exact selected alignment JSON checks and native
semantic-event spans through shared alignment validation/compiler functions.
Per-language clocks, checked totals and holds stay distinct from actual audio
measurement, presentation timing and approvals. No media/registry mutation is
introduced. See `docs/handoff/2026-10-21-native-alignment-inspection.md`.


### 2026-10-21 selected presentation source-text checks

Scene contexts can explicitly verify native selected source-text metadata using
the shared renderer projection and existing wording/stanza/display/cue checks.
Per-language source holds, draft states, exact authority-document identity and
all metadata bounds/freshness remain explicit. Original manuscript content,
audio, render timing and human approval remain separate gates. See
`docs/handoff/2026-10-21-presentation-source-checks.md`.


### 2026-10-21 source-authority and delivery reference contracts

Strict generic records now expose source revisions, declared scope coverage,
exact delivery subject locks, retained outputs and opaque evidence relationships.
Source scope/identity and delivery payload membership are checked. Unverified
semantics stay findings, including for public-audience declarations. No service
access, release inference, render or cache mutation is introduced. See
`docs/handoff/2026-10-21-authority-delivery-references.md`.


### 2026-10-21 native scene selected-binding reference contexts

Explicit scene contexts now reuse the existing native authoring resolver over
seven declared metadata documents, including registered cache-backed sources.
Only its selected inputs become required-asset edges. Presence holds, document
hashes and native fingerprints remain explicit; no render or approval is
implied. See `docs/handoff/2026-10-21-native-scene-reference-bindings.md`.

### 2026-10-21 bounded asset schema and reference inspection

Added a Rust schema catalogue, root-scoped reference inspector, strict check,
direct-reference query and private offline graph view. Native authoring parsers
are reused. Inventory membership, version custody and exact dependencies retain
different meanings; unsupported contracts and uninspected fields are findings.
See `docs/asset-references-v1.md` and the dated handoff/review. No cache mutation,
archive crawl, daemon or inferred creative/build approval is introduced.

### 2026-10-21 generic asset-manager review workflow

Added explicit inventory refresh with immutable private review inputs, generic
project templates and configured local root policy. The offline UI supports tier
filters, size sorting, chosen-block inspection, hold reasons and bounded hash
previews. Native dry-run/application retains ownership of cache changes. See
`docs/handoff/2026-10-21-generic-asset-manager-ui.md` for validation and adoption
limits. Private assets and reports remain in the producing repository/cache.

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo run --quiet -- validate manifests/fixtures/two-speaker-untimed/planning.yaml --output json
git diff --check
```

### 2026-10-21 selected presentation template inspection

Explicit scene-context template descriptors now opt into shared renderer/native
content and clock compilation, following selected source and alignment checks.
Reports retain hash/bytes and scene/overlay clocks without text or ASS. Failed
languages hold their context; metadata and compilation work remain bounded.
Real private authoring coverage failures are retained upstream without changing
historical selections. See [handoff](../../../docs/handoff/2026-10-21-presentation-clock-inspection.md).

## BICK publication contract boundary

On REEL 2f9f764, workflow used publication for artifact checks, output
contracts, and film-review records. The new reel-publication-contract crate
owns those deterministic rules and wire types. Workflow uses the contract
directly. Publication retains the existing import paths through re-exports.

The focused contract, workflow, and publication suite passed 83 tests with
comic features enabled. Cargo regenerated the UI, HTTP, and native adapter
locks. The git-asset adapter lock was updated for the same local dependency
change, preserving all external pins, but the existing git-asset revision
could not be fetched locally. Hosted checks are pending.

## BICK print renderer boundary

At REEL 2f9f764, comic publication called reel-print for in-memory rendering.
The new reel-print-render kit owns the existing SVG, raster, and PDF
primitives. Both reel-print and reel-publication consume the kit directly.
The former reel-print Page and vector import paths remain available. File
admission, output-directory handling and the print collection receipt remain
with reel-print.

BICK reports eight disallowed dependencies, down from nine, with a longest
normal chain of three packages. The offline print, rendering, and publication
suite passed 29 tests with one ignored, including the comic feature. Hosted
validation remains pending.

### Windows qualification runtime source

The upstream current URL advanced from git-annex 10.20261114 to 10.20261215.
The publisher's historical metadata at a1e99097e3 identifies the admitted
SHA-256, and its git-annex web log points to the content-addressed archive.
The archived HTTPS download was 39,547,793 bytes and matched the existing
SHA-256 exactly. Qualification now uses that archive with the same admission
hash and retains the explicit manual inputs.

The git-asset adapter's locked graph resolved from the exact existing
0ccb137c pin using a local Git object, and its library suite passed nine
tests with one ignored. All 20 qualification helper tests passed.

## BICK canonical music receipt hashing

On REEL base 520d3c7, the hash kit owns canonical JSON and SHA-256
operations used by the score and arrangement receipt paths. The
reel-music hash exports still refer to the same implementation.
BICK classifies the kit correctly with zero internal dependencies.
The runtime edges to reel-assets and reel-music still need separate work.

The kit and reel-music library suites passed six tests on Windows,
including nested object ordering and stable array ordering. The native
adapter resolved the updated lock offline. The git-asset adapter lock
records the same path package using its existing registry versions. Full
resolution is pending because git-asset revision 0ccb137c is missing
from the local Cargo cache.

## BICK music repair records

On base 70a75572, the music contract owns source PCM identities,
repair edit lists, and repair evidence records. Existing reel-music
imports re-export the same types and schema constants. The REEL
renderer consumes the contract types and calls the existing
validation and evidence functions.

The locked offline music and music-contract suites passed 68 tests.
The wire field order and schema names are retained. BICK still
reports the two root implementation dependencies.

## BICK quiet process contract

The Windows quiet runner and its callers now share process limits and
observations through `reel-job-contract::quiet`. The asset runner owns
validation, process creation, and process cleanup. Existing imports through
`reel_assets::jobs` remain available.

## BICK music editor request records

The note-edit and lyric-underlay records are defined in
`reel-music-contract`. Their existing paths under `reel-music` re-export
the same types. The editor implementations retain input capture,
validation, and output responsibilities. The focused music suites
passed 17 tests and the workspace format check passed from REEL
f850f994 with the contract split applied.

### Shared workspace and storage records

The job contract owns workspace snapshots and storage configuration,
including pure capacity and snapshot comparisons. Native directory
capture, capacity reservations, and filesystem lifecycle operations stay
in reel-assets. Existing asset imports continue to expose the same types.

### Shared filesystem volume probes

The volume kit owns filesystem volume identity and allocation geometry.
Native episode and job preparation use the same read-only probes directly.
The asset implementation still owns capacity reservations and exposes the
original probe imports. Only the Tig publication feature family needs the
new dependency on the REEL side.

### Native music editor composition

The Tig music editor binary selects the existing offline note and
underlay operations through the music contract. The host still owns
capture, source locks, and proposal envelopes. Existing Rust callers
can use the same default through Editor::open.

### FFmpeg music repair composition

The CLI supplies the music repair operations that validate and load an edit
decision list, write candidate evidence, and check retained evidence. The
renderer still owns FFmpeg execution and publication of rendered PCM.
Existing Rust entry points use the same filesystem adapter.

### Music arrangement and review records

The music contract owns the arrangement plan schema, the model draft
binding, and the review, listening, and selection records shared by
repair and arrangement candidates. Existing paths under reel-music
re-export the same types. Arrangement candidate validation reads these
records through the contract and still calls reel-music to validate files
and their evidence bindings.

### Arrangement candidate validation composition

The CLI supplies arrangement, model, and export-plan validation operations
from reel-music. The candidate validator still checks exact file bindings,
model inheritance, score round trips, and human review. The existing Rust
entry point supplies the same filesystem operations.

### Score export receipt contract

The music contract defines score export receipts and their round-trip reports.
Arrangement candidate validation consumes those records directly. The score
renderer retains responsibility for publishing and independently checking
the score artifacts, and its original public record paths remain available.

### Score validation input and operations

The music contract defines the input provider and the model and export-plan
operations required by score rendering and verification. The REEL CLI wires
the filesystem provider at the command boundary. Existing Rust calls retain
their signatures, including the admitted-input entry point used for spoken
lessons. Path admission, read budgets, and fallback behavior stay in the
existing provider. The spoken lesson still uses the concrete music adapter.

### Spoken lesson score input composition

Lesson preparation accepts the score-validation operations and an admitted
input provider. The existing Rust entry point still constructs the bounded
provider from reel-music. The lesson records successful capture names and
checks that they match the declared namespace. Music-side validation and
score round trips share the same operation-local input snapshots.

### Bounded child process ownership

The process kit owns the existing Windows Job Object runner and its deadline,
limit, and observation types. REEL's installation, song-provider, and browser
paths use the kit directly. Asset execution still owns admission, custody, and
its workspace lifecycle. The job contract and asset runner preserve their
original public process imports. BICK reports 15 possible non-root production
files for the REEL asset dependency, down from 19. Cargo trees confirm that
installation-native and song-provider no longer activate reel-assets directly.
The TIG publication feature retains the dependency.

### Job resource authority contract

The job contract owns the resource authorization trait and role vocabulary.
The TIG job runner implements the same policy and reads storage and workspace
data directly from their contracts. Asset execution retains custody and the
authority to construct verified retention batches. The original resource
trait and role imports still work through the asset crate. BICK reports 13
possible non-root asset references after the process kit and this change.

### Metadata transaction lock kit

The kit owns the bounded exclusive lock for an explicitly named metadata
directory. Asset custody still chooses its coordination paths and retains
its existing public lock imports. TIG scene, review, and retirement callers
use the kit directly. The lock filename, contention handling, wait budgets,
and explicit unlock are preserved. BICK reports nine possible non-root
production references to reel-assets after this change, down from 13.

### Managed job execution inputs and spoken dispatch

The job contract owns the managed execution context and salvage request.
The context is generic over the retention provider. The asset runner keeps
its existing context and salvage imports and exclusively constructs its
verified retention batches.

The spoken rebuild command supplies the existing registry runner at the CLI
boundary. Dispatch still validates the approved recipe before invoking it
and keeps the exact recipe when execution requires reconciliation. The
original library entry point supplies the registry runner through a
compatibility module. BICK identifies that module and the CLI entry point.
Both root manifest findings remain.
