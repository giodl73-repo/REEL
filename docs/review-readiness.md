# Synthetic bilingual revision review baseline

Checkpoint: 2026-11-29. This is a source-backed evaluation plan and acceptance
checklist. The integrated demonstration below has not been executed by this
documentation pass. Existing component qualification keeps its original scope.

## Source and hosted state

| Source | Exact input | Observed state on 2026-11-29 |
| --- | --- | --- |
| REEL main | `9689fb0e5c98fda0b4946c564d425958d19f7ada` | Required Rust Windows/Linux and FFmpeg checks succeeded. Pages build succeeded; Pages deploy failed. This does not establish a working hosted demo. |
| git-asset main | `31659aa1dc6dddaea40bfefb7149015a169b9430` | Foundation, verification, secret-scan and Windows bundle build/exercise checks succeeded. |
| [REEL PR401](https://github.com/giodl73-repo/REEL/pull/401) | `d9fb1d137fbe3001ee6728693f675e45134a813d` | Open public git-asset adapter; observed adapter Windows/Linux and required repository checks succeeded. Not part of the REEL main input above. |

Sources: [REEL baseline checks](https://github.com/giodl73-repo/REEL/commit/9689fb0e5c98fda0b4946c564d425958d19f7ada/checks),
[git-asset baseline checks](https://github.com/giodl73-repo/git-asset/commit/31659aa1dc6dddaea40bfefb7149015a169b9430/checks).
These are dated observations, not clearance for a later documentation or code
head. Recheck exact heads and required reviews before integration.

Open adjacent work includes spoken-edition PR463–468 and draft station PR442.
They retain their own owners, bases and acceptance. The git-asset adoption lane
is PR401; a new demo must reuse or coordinate that work rather than create a
second SDK adapter. No merge, installation or production adoption follows here.

## SDK and runtime compatibility matrix

The following combinations describe checked-in dependencies. They are not a
promise that current git-asset main can replace any vendored tree. Source pins,
lockfiles, executable hashes and runtime receipts must all accompany a demo run.

| Consumer / route | Exact SDK identity | Compatibility boundary |
| --- | --- | --- |
| Existing `tig` producer features | [vendor/tig/source-pin.json](../vendor/tig/source-pin.json): Tig `0ceade2a16de1c1ed6cc27e48675e7945d7b61df` | Existing producer workspace; preserve its original inputs and runtime. |
| `reel-workflow-native` lifecycle | [vendor/tig-workflow/source-pin.json](../vendor/tig-workflow/source-pin.json): ancestry `c62c58c63bd96543b105d9ac13a524da9a941893`; exact source-manifest SHA-256 `f89d836d82b1a6240fbe77f4fd53b488ed57ceb303111642be53fd668ffe2cfe` | `working_tree: true`: the ancestry commit alone does not identify this SDK. The 247 pinned file entries define the imported source. |
| Workflow slot module | [vendor/reel-workflow-lifecycle/source-pin.json](../vendor/reel-workflow-lifecycle/source-pin.json): EVID-151 combined digest `1c3d0b7db734bc946c3fd482134cabaac1c023f67ea7d2f19a0bf4c3f63d88e3` | Exact imported module and tests; adapter/shim qualification remains separate. |
| Workflow capacity SDK | [vendor/git-asset-capacity/source-pin.json](../vendor/git-asset-capacity/source-pin.json): git-asset `fa6697cf62eb61bf9477fd62b6493a024ead4e49`; qualified-manifest SHA-256 `25e4a2173488842fe61201a48149ac4eb5f91f736f832a1a82e9e3e0401fddb4` | Separate 379-file import, not the current main SDK. |
| Proposed public git-asset workflow route | [PR401 Cargo manifest](https://github.com/giodl73-repo/REEL/blob/d9fb1d137fbe3001ee6728693f675e45134a813d/crates/reel-workflow-git-asset/Cargo.toml) pins git-asset `0ccb137cf5a78416e780f8a3372017f642a5cb71` | Open PR route only; Rust minimum 1.98 and `assets,annex-publish` SDK features. Consumer qualification must be rechecked before choosing it. |

Lockfile SHA-256 at the REEL input:

| Workspace | Lockfile SHA-256 |
| --- | --- |
| Root | `b343df487e20ddedf439ddef89d7288a204afe3e489f8356b3eb57923b16b2d9` |
| `crates/reel-workflow-native` | `7f06b362d9c1503bbb613029e95a494769880ea1836ff2d4292aca4bdc031bdb` |
| `crates/reel-workflow-http` | `a3e8f2f855f10b88d0758572d2a235118719aa364a0456e865da65d5bd22755d` |
| `crates/reel-workflow-ui` | `4abe5f687f9fb5c785b71b5a7d3af794458627efb454dfea919f4e14b4f3a80d` |

| Tool / host | Required route and evidence |
| --- | --- |
| Rust / Cargo | Locked builds for each listed workspace; record `rustc -vV`, Cargo version, target and features. CI uses stable; this pass establishes no new minimum Rust version. |
| Native film execution | Windows with mandatory native path protection; separate native workspace with `--features film`. Linux or macOS metadata checks do not qualify these guards. |
| Media runtime | Explicit FFmpeg/FFprobe executable hashes, versions and required codecs/filters; CI references FFmpeg 8.1. Retain the actual admitted producer/checker identities. A matching version string alone is insufficient. |
| Workflow board | Separate UI workspace; owned host is Windows-only, declaration checks portable. Exact declared preview objects; 128 MiB per preview and 64 GiB declared preview total are viewer bounds. |
| git-asset annex route | Explicitly enrolled Windows format-10 ordinary/bare repositories and trusted Git/git-annex paths; use only the selected adapter's qualified contract. |
| External services | First acceptance uses generated artwork and tones with a manual deterministic return; it needs no provider account or new voice performance. |

The tag [release workflow](../.github/workflows/release.yml) packages only `reel`
and `reel-tig-scene`. It does not deliver the complete workflow tool set. A
separate workflow bundle and clean-machine demonstration remain acceptance work.
No exact runtime binary hashes are supplied here: no Windows runtime was built
or selected during this pass. Record them before claiming a reproducible run.

## Existing evidence and remaining integration

| Capability | Available source / evidence | Remaining demonstration obligation |
| --- | --- | --- |
| Image finding and repair | [Portable repair example](workflow-film-image-repair.md), [rebuild planner](workflow-film-rebuild.md) | Bind the complete declared bilingual consumer baseline to original retained invocation evidence. |
| Protected repair | [Protected qualification](reviews/workflow-protected-film-repair-review.md) retained a corrected synthetic Spanish scene with unchanged D/M/E/mix WAVs | Repeat within the selected demo route with two independent language clocks and downstream consumers. |
| Explicit image selection | [Image adapter review](reviews/workflow-image-selection-review.md) and [owned-ref primitive](reviews/workflow-owned-selection-review.md) | Supply the exact synthetic decision/authority fixture, stale-base refusal and recovery in the same demo. No general film-selection CLI is claimed. |
| Affected renders | [Native binder and dispatcher](workflow-native-film-rebuild.md) | Prepare exact per-language requests/tickets, reconnect retained parents and bind checked results into downstream assembly. Dispatcher existence does not prove complete episode integration. |
| Visual review | [Board](../crates/reel-workflow-ui/README.md) and [film projection](reviews/workflow-board-film-review.md) | Reconcile conflicting browser-acceptance statements against exact browser evidence; rerun desktop/narrow playback on the final demo head. |
| Public asset adapter | Open PR401 | Resolve its integration/review gates separately; preserve existing routes and pins until deliberately qualified. |

## Bounded demo acceptance

Fixture: one short scene, two independently timed ES/EN cue tracks, two shared
cels, one unrelated control scene, and small downstream episode assemblies.
Use generated PNGs and tones; synthetic text/markers exercise language identity
without claiming speech intelligibility or listening acceptance. All stores,
profiles, outputs and evidence are explicitly allocated outside source and
production storage. Declare capacity before effects. The initial corrected
still changes no cue wording, take, duration, camera or semantic identity.

| ID / owner | Check and required evidence | Current integrated status |
| --- | --- | --- |
| D01 / REEL + git-asset | Freeze source/SDK/lock/runtime pins and original requests; resolve exact records and verify bytes. Wrong hash/length, alias and missing history refuse. | Open |
| D02 / REEL | Produce/check baseline ES/EN scenes and assemblies. Record each cue's independent sample clock, cel intervals, captions and actual consumed inputs; retain originals. | Open |
| D03 / REEL | Attach a finding to an exact movie/map/frame/subject; prepare only the declared original-image repair and reference subset. Stale findings and cross-attempt returns refuse. | Open |
| D04 / git-asset + REEL | Capture deterministic replacement as an unselected immutable candidate; retain and reopen it before task completion. Restart/lost acknowledgement reconciles the original operation without duplicate publication. | Open |
| D05 / REEL selection adapter | Denied authority leaves the owned selection ref unchanged. Explicit synthetic authorization applies an exact-base record/leaf/decision proposal; stale base refuses. HEAD/index/working records and old approval subjects stay unchanged. | Open |
| D06 / REEL | Recompile affected controls from the accepted exact candidate. Execute both affected language requests with live retained-parent claims; bind each observed result to downstream assemblies. Unrelated tasks are excluded. | Open |
| D07 / REEL checks | Verify intended decoded pixels, unchanged unaffected frame regions/intervals and exact D/M/E/mix WAV bytes. Verify each language's clocks/captions and that assemblies consume the new checked outputs. Hash equality or declared impact alone is insufficient. | Open |
| D08 / both recovery layers | Interrupt publication/render completion and resume the same requests, attempts and tickets. Completed work is rechecked without rerender; uncertain work remains explicit. Missing required retained bytes hold completion. | Open |
| D09 / both | Advance the synthetic source, then reopen original source/outputs using exact historical pins with the source checkout unavailable. Recover the old review without selecting it over the new edition. | Open |
| D10 / REEL UI | Show old/selected/candidate subjects and ES/EN cue playback; verify desktop/narrow views, reconnect, unavailable previews and stale events on the final head. Viewing creates no selection or job. | Open |

For every D-row, retain exact input/output hashes and lengths, named check
results, original operation references, failures/recovery and platform/tool
identity in the owned evidence directory. Summarize only synthetic, bounded
results in source. Record technical checks, browser review, creative selection
and release decisions separately. No D-row is closed by this document or by a
component's historical test count.

## Next implementation boundaries

Recommended first rehearsal: use the existing main `reel-workflow-native`
route and its unchanged vendored SDKs. It already has the protected single-scene
repair evidence needed to establish a controlled bilingual baseline. This
rehearsal qualifies that route only; it cannot establish adoption of current
public git-asset or close P4. A combined-product SDK claim still requires the
separate PR401 integration and consumer qualification.

1. Freeze the existing native-route source/SDK matrix and explicitly chosen
   Windows runtime identities. Keep PR401 and its owner separate; changing the
   rehearsal route requires a new compatibility/evidence review.
2. Connect existing selection, protected parents and dispatcher to checked
   bilingual downstream assembly. Preserve the existing producer and frozen jobs.
3. Qualify D01–D10 with isolated fixtures and package those exact tested tools.

The first implementation slice is D01/D02: a reusable synthetic
ES/EN baseline fixture with unequal cue clocks, exact original retained packets,
two shared cels and an unaffected control scene. Reuse
`crates/reel-workflow-native/tests/support/protected_film_repair.rs` and the
portable film inspection/rebuild fixtures. Record actual parent-closure limits
before extending dispatch or rebinding downstream outputs. D03–D10 stay open
until separately exercised; baseline success must not be reported as a complete
repair loop. Its implementation is separate from the original documentation pass.

The separately authorized [baseline fixture](synthetic-bilingual-baseline.md)
now implements generated ES/EN/control inputs, portable planning checks and an
explicit Windows retained-scene test over that existing harness. This is source
availability; D01/D02 acceptance remains open pending Windows/native evidence,
captions and downstream baseline assembly. Original SDK imports are unchanged.

This pass changes documentation only. SDK updates, runtime adoption, private
media, storage removal, provider calls, releases and external messages remain
outside it. Generic asset guarantees belong to
[git-asset's adoption contract](https://github.com/giodl73-repo/git-asset/blob/31659aa1dc6dddaea40bfefb7149015a169b9430/docs/CONSUMER-ADOPTION.md).
The companion change set adds `docs/REVIEW-READINESS.md` in git-asset; it is a
working document until separately reviewed and merged.

## First-pass verification record

At the inputs above, local changed-document checks passed for 123 relative
links/anchors. All 743 declared vendored SDK/module files matched their recorded
lengths and hashes; documented source identities and four lockfile digests
matched checked-in bytes. The existing CI classifier identified this change set
as documentation-only. Whitespace checks passed. These checks do not build or
execute a media workflow; no Windows/native, browser or D01–D10 run occurred.

Author-applied Editor, Sound Designer and Rights/Provenance review found three
material documentation issues: branch-only workflow wording (corrected), SDK
ancestry being insufficient to identify working-tree source (exact manifest now
required), and conflicting browser-acceptance claims (final demo evidence remains
required). No independent reviewer or creative approval is claimed. New-head
hosted checks and normal review remain separate from the observed baseline CI.
