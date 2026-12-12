# Public git-asset workflow adapter (experimental)

An isolated Rust integration for REEL's exact input preparation and
`handoff::Lifecycle` / `ProtectedJob` traits. It pins
the candidate public git-asset at `0ccb137cf5a78416e780f8a3372017f642a5cb71`, with its own
Cargo.lock. It preserves the existing private vendor and native workflow route.
No existing job is upgraded or rebound by adding this package. The upstream pin passed hosted44995031081; the previous bridge passed
hosted44995403521. Lifecycle implementation5e52253 passed hosted45000757264
on Windows/Linux. Native recovery qualification below does not activate a
production route.

1. Create `git_asset::source::Repository` with an explicit Git executable,
   repository and metadata listing/command limits.
2. Call `Snapshot::capture` with a full immutable commit ID and explicit
   record/definition scopes. References such as HEAD/main are rejected.
3. Call `Snapshot::preview` with exact REEL Artifact descriptors, a selector
   for every declared ID, and a logical-byte budget. `None` means the selection
   in that captured commit; `Some(slot)` means exactly that stream.
4. Retain the captured Snapshot. `Preview::decode` accepts at most 128 KiB;
   `Snapshot::verify_preview` rebinds all decoded fields to captured Git bytes.
5. `GuardedInputs::new(profile, &snapshot, &preview, budget)` revalidates the
   preview, then creates a pure managed reader. Only `InputReader::read` opens
   a named payload. Each opened byte/namespace guard stays held until the reader
   is dropped. Bytes are checked against both declared hash and length.

A preview lists metadata pins and deduplicates neither logical IDs nor logical
byte totals. Duplicate IDs are refused. Equal payload hashes may serve separate
logical inputs. This is the closure explicitly declared by REEL, not a graph
inference of semantic dependencies. Metadata listing is bounded across the Git
snapshot; payloads outside declared inputs are never opened or hydrated.

Limits: 1..128 inputs; 1..128 explicit scope paths per category; native metadata
512 documents, 8 MiB and 30 seconds, plus the Repository limits; each in-memory
read at most 256 MiB. Read attempts consume the caller's remaining byte budget
before native I/O, including failed attempts. Repeated reads also consume budget.
There is no automatic alternate-store, latest-version or stream fallback.

Diagnostics contain stable bounded codes/kinds, not paths, prompts or returned
bytes. Missing, Integrity, Conflict, Stale, Denied, Busy, Unsupported, Budget,
Invalid and NeedsRecovery remain separate. Only Busy is a transient-contention
retry candidate for the same request within the remaining caller budgets.
Missing needs explicit byte recovery; Integrity needs investigation; Invalid,
Denied and Unsupported need corrected configuration or input; Conflict/Stale
require a fresh explicit source decision. NeedsRecovery does not claim absence
or safe replay. This read-only adapter has no publication outcome to reconcile.
Previews contain private IDs and hashes: they are local control data, not
privacy-safe public receipts. Store expanding control/evidence asset-side.

**This is not complete production adoption.** Shared byte guards end at process
exit. The claims and candidate adapters below add durable declared obligations
and retained publication. Owned preparation is covered by the component below. Complete original task
control retention and the generation-fenced handoff Lifecycle are still open. This
package does not acknowledge task completion or retire scratch.

## Durable declared job claims

`claims::Handle` composes the existing public guarded Namespace; it creates no
new storage engine, journal, lease timer or automatic enrollment.

- The caller freezes the complete declared flat resource Selection, finishes its
  metadata provider and independently opens a `MetadataReader`. Include inputs,
  request/packet/tool/runtime bindings and other required resources explicitly;
  the adapter does not infer task closure or asset availability.
- Pre-enroll an independent attempt as Kind::Job using the existing trusted owner
  enrollment procedure. `Handle::prepare` observes that empty source and fixes
  original Select operation IDs, expected revision, owner, root, context and
  namespace minimum. It writes nothing. A namespace policy decides placement.
- Retain `Handle::encode()` bytes asset-side before admission, pin their exact
  Object in the caller's original operation control, and keep that pin outside
  the submitted bytes. `Handle::decode(bytes, expected_object)` refuses changed
  bytes and wire data over 16 KiB. An owner key is not authentication: the caller
  still owns authorization. A hash supplied by the same untrusted payload is
  not an independent expectation.
- `admit(namespace, metadata_reader, limits)` adopts the exact desired claim.
  Keep managed byte guards alive across this call when bridging existing bytes
  into persistent protection. No bytes are opened, transferred or acknowledged
  by this operation. The job namespace must be in the actual pool's full pinned
  roster before participating native pruners can honor its obligations.
- `status` observes the original outcome plus current source state. Unapplied,
  Active, Historical and Advanced are observations, never execution guards or
  proof of custody. Exact replay recovers the old receipt without making it
  current. Reopen the original namespace at its minimum after uncertain errors;
  never allocate replacement operation IDs to bypass uncertainty.
- `cancel` uses the original adopted revision and an explicit cancel operation.
  Persist that operation before calling; retry with the same ID. Cancellation
  retains the old selection as a predecessor under fixed history placement.
  No predecessor retirement, deletion or scratch cleanup follows. Stale writers
  cannot cancel a newer source revision.

### Bridge held native inputs to the original claim

Use `GuardedInputs::admit_claim` after all named inputs have been opened and
verified through `InputReader::read`. Set the original Select's context to
`Object::from_bytes(&preview.encode()?).sha256`; its flat resource tree must
include every declared input Object. The root also binds any additional controls
explicitly declared by the caller. Retain the exact preview and original handle
asset-side; a context hash alone does not retain their bytes.

The bridge checks complete live input guards, exact preview context, full roster
membership, and Job current-placement policy requiring this physical pool. It
opens the namespace at the location already admitted by the held pool profile,
not an arbitrary caller namespace handle with the same copied identity. Read
and configuration guards remain held throughout coverage verification/adoption.
Dropping the reader afterward releases live guards while durable current claims
continue to suppress participating removal. Check the returned current state;
a historical receipt is not current protection or an execution lease.

Coverage reads only the frozen flat metadata tree, at most 512 entries, 4,096
reads and 4 MiB, also capped by caller Limits. Its reads, bytes and elapsed time
are subtracted before Namespace admission; it does not scan other catalogues or
open more payloads. Missing-input/preview mismatch, wrong roster/pool policy,
missing/corrupt metadata and budget refusal prevent this admission. Extra caller
resources are not silently materialized or given byte-custody acknowledgements.
Roster locations remain trusted owner enrollment. Replacing a namespace/epoch
or its writer/pruner boundary needs the separately qualified handoff; these
fixtures do not establish a safe migration for unknown legacy actors. This
bridge protects the declared inputs, not a complete task/attempt Lifecycle.

No clock expires these claims. Days-long handoffs require no renewal writes;
status checks can observe their continued protection. Process exit and worktree
closure do not withdraw them. Source limits remain 1,024 sources, 64 predecessors,
16,384 commands and 16 MiB journal bodies per namespace. Exhaustion refuses;
continuation/real workload qualification remains a P5 gate. Metadata closure
failures are NeedsRecovery (unknown), never a false claim of missing payload or
zero demand. Missing/corrupt bytes remain separate managed-read diagnoses.

Qualification uses synthetic temporary Git repositories without media,
providers, renders, cache enrollment or native removal. Run:

```sh
cargo fmt --manifest-path crates/reel-workflow-git-asset/Cargo.toml -- --check
cargo clippy --manifest-path crates/reel-workflow-git-asset/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path crates/reel-workflow-git-asset/Cargo.toml --all-targets --locked
```

Linux checks qualify metadata contracts only; native managed byte access still
has the pinned SDK's Windows/runtime/binding/roster obligations. Full P4 exit
requires the complete generation-fenced handoff, owned preparation and joined
crash/uncertainty acceptance, beyond the component fixtures below.

Native bridge qualification is opt-in on Windows with explicitly admitted
`GIT_ASSET_TEST_GIT_EXE`, `GIT_ASSET_TEST_ANNEX_EXE` and
`GIT_ASSET_TEST_ANNEX_PATH` (runtime search directories). These are test-only
inputs; ordinary construction never discovers or initializes caches.

```sh
cargo test --manifest-path crates/reel-workflow-git-asset/Cargo.toml --test native --locked -- --ignored --test-threads=1
```

The native fixtures create only owned temporary synthetic pools and metadata.
They qualify ordinary/bare annex, bare Git metadata, guard-to-claim continuity,
enforcing roster locations, exact historical selection, missing bytes, wrong
policy/context, incomplete closure and budgets. The normal CI workflow does not
install a native runtime and does not claim this opt-in qualification.

### Explicit Windows runtime lane

The separate [native qualification workflow](../../.github/workflows/public-native-qualification.yml)
admits an HTTPS Windows git-annex ZIP or NSIS archive by an independently verified
SHA-256. Supply its executable path and semicolon-separated runtime directories
relative to the archive root (`.` means root). The lane also explicitly admits
the hosted Git executable; its directory joins the runtime search directories.
It does not discover, enroll or prune existing production caches. Archive content
is bounded and preflighted before extraction into an owned temporary directory.
NSIS extraction uses an explicitly selected 7-Zip executable, never the installer.
Each ordinary member is streamed from extractor stdout to its validated owned path;
the expanded cohort is limited to 512 MiB and 300 seconds (60 seconds per member).
NSIS does not report expanded sizes, so the byte budget is enforced before writing
each chunk. Duplicate paths and symbolic/hard links are refused.

Changes to this workflow or its harness opt into a hosted Windows native fixture
run on pull requests; unrelated changes do not. Manual dispatch remains available.
Both use the explicitly admitted official `10.20261114` NSIS runtime by default:

- URL: `https://downloads.kitenet.net/git-annex/windows/current/git-annex-installer.exe`
- SHA-256: `4ea5c9844d10dc717e0edc0dfc0058639e36ce7f6ae9f8bf59170047c0985adb`
- Executable: `usr/bin/git-annex.exe`; runtime directories: `usr/bin`.

This hash was matched against the official `.info` metadata and the independent
[Scoop manifest at ce66a60](https://github.com/ScoopInstaller/Main/blob/ce66a60c4394f082c89db85c6b3559394dfde440/bucket/git-annex.json),
then verified against the downloaded 39,547,793-byte installer. The moving `current`
URL is accepted only while those exact bytes match; replacement bytes fail closed.
Local macOS archive inspection extracted 22 files totaling 191,867,549 bytes without
executing Windows programs. This verifies extraction, not native fixture execution.

The [harness](../../tools/qualify_public_native.py) runs every discovered ignored
native parent fixture serially, including the 257 MiB streaming input. It excludes
the private child worker from standalone execution: that worker returns success
without its recipe and is exercised by the lifecycle parents. Empty discovery,
missing required ordinary/bare lifecycle cases, ignored tests, duplicate results,
or incomplete execution cannot produce a successful qualification record.

The workflow preserves tool/archive/extractor hashes, versions, source commit, public SDK
pin, exact test roster and command logs as a 14-day artifact. Only a complete
successful run writes `qualification.json`; `admission.json` alone is not success.
Builds, downloaded runtime and evidence remain outside the source worktree.
The harness requires a clean committed checkout and an explicit external build
target; manifest and lock hashes accompany the exact source commit.
Normal adapter CI tests the harness's admission/evidence checks without downloading
or executing git-annex. A Windows runtime run is still required before claiming
this qualification; the workflow's existence does not establish a passed run.

Local Windows use requires Python 3.11+ and the same explicit inputs in
`REEL_NATIVE_RUNTIME_URL`, `REEL_NATIVE_RUNTIME_SHA256`,
`REEL_NATIVE_ANNEX_RELATIVE_PATH`, `REEL_NATIVE_TOOL_DIRS`,
`GIT_ASSET_TEST_GIT_EXE` and `REEL_NATIVE_EVIDENCE` (a new directory outside this
worktree). For NSIS also set `REEL_NATIVE_7Z_EXE` to an explicitly selected absolute
7-Zip executable. Set `CARGO_TARGET_DIR` outside the worktree, then run
`python tools/qualify_public_native.py` from the repository root.

This lane qualifies native metadata/guard/control/import/recovery fixtures.
With the separate `media-fixtures` test feature, it also exercises the existing
bilingual cel/PCM rehearsal through the original retained lifecycle. The hosted
lane explicitly installs FFmpeg/FFprobe 8.1, enables that feature and requires
both ordinary/bare media cases in its discovered roster. The manifest's renderer
dependencies are test-only; the adapter's production dependency graph is unchanged.

The media cases admit an owned fixture envelope as the exact native input, retain
original task/request controls, and render all three lanes while real Lifecycle
input/control guards hold. The original request fixes FFmpeg/FFprobe hashes before
rendering. Existing REEL scene rendering and independent decoded-pixel/exact-PCM
checks are reused; no execution adapter or new renderer is introduced. All 84
decoded frames and both dialogue/mix PCM outputs are checked across the independent
Spanish/English clocks and the control scene. Recordings are deterministic tones,
not accepted speech performances.

SDK Publisher/Ready retains the media envelope using the original result/plans
and operation IDs. The ordinary fixture recovers a lost acknowledgement; existing
child exits span waiting, pending import and retained readback. After input-job
settlement, Git, producer files, the authored workspace and staging are made
unavailable at their original paths. RetainedOnly recovery verifies the original
cohort; historical playback materializes only the retained output under a verified
native reader, repeats decoded frame/PCM checks, and leaves namespace/capacity
checkpoints unchanged. Synthetic reference recordings are independently recreated
from the fixed fixture and matched to its retained input manifest.

The harness records `retained_media_fixture_qualification` only when those two
cases are required and executed. A local `--test media` run remains a portable
rehearsal and provides no native custody claim. `joined_media_acceptance` and
`production_adoption` remain false. Supported Mac release qualification, actual
speech acceptance, provider adoption and Blender integration remain separate gates.

### Selective authored revision and running-renderer recovery

The additional ordinary/bare revision fixtures use the same public SDK lifecycle
and cel/PCM fixtures. Both the baseline and alternate cel bytes are explicitly
admitted in the original native input closure. The fixture authors a revision
inside that original manual task; its native binding and original operation IDs
stay fixed. Existing historical jobs are never rebound.

REEL's existing changed-only planner verifies that only logical input `shared:red`
changed, requests rebuilds for Spanish/English shots and reuses the control scene.
The English rebuild completes first. Its receipt and the original baseline/control
receipts are pinned before interrupting the pending Spanish action. A separate
native worker reopens actual Lifecycle input/control guards, verifies the original
runtime pins and pending action, and runs a real FFmpeg picture encoder fed paced
authored exposure frames. A progress record is published atomically only after
FFmpeg has encoded frames and remains running.

The parent requires the native input fence to be Busy at that boundary, then
force-terminates only its owned worker/renderer process tree. Rust guard destructors
do not run. The original task remains Waiting; native/capacity checkpoints and
completed shot receipts are unchanged. Recovery reopens the same native task and
uses the same pending action and owner result ID, rebuilding only Spanish through
the existing scene renderer. English/control remain exact-byte reuse. The partial
picture and original plan/receipts are preserved.

SDK Publisher/Ready retains the complete synthetic result and original raw reply/
plans. Historical replay with Git, producer, authored workspace and staging offline
checks all 144 baseline/revision frames and exact dialogue/mix PCM. Frames outside
the revised exposure remain identical. The harness requires both recovery cases
and their bounded summaries, including original/recovered action keys, real frame
progress, control reuse, receipt preservation, runtime pins and raw-reply/plan
hashes, before setting `native_revision_recovery_fixture_qualification` true.

For the local Windows harness set `REEL_NATIVE_MEDIA_FIXTURES=1` and
`REEL_NATIVE_REVISION_FIXTURES=1`, plus explicit `REEL_TEST_FFMPEG` and
`REEL_TEST_FFPROBE`. The hosted workflow supplies these settings. Portable
`--test media` checks remain rehearsals; only the explicit Windows native run
qualifies the custody/recovery fixtures. Full `joined_media_acceptance` and
production adoption remain false.

## Returned candidates and retained handoff

`candidates::Candidates::bind(ticket, original_json, packet_id)` validates the
original task/attempt and declared outputs. It keeps the original returned bytes
(including whitespace), not a reserialized approximation. It exposes expected
roles `output/<name>`, optional `worker-receipt`, and `return-packet`, plus compact
private provenance pinning the ticket, exact raw reply and supplied provenance.
These are declarations, not authenticated provider identity or creative approval.
Bodies remain opaque bytes; media interpretation belongs to REEL's adapters.

1. Use the existing SDK to freeze one native candidate Plan per expected role,
   with the exact Artifact identity and `Object::from_bytes(set.provenance())`.
   Admit distinct Retention sources/owners and the existing witness/capacity/
   staging resources explicitly. Finish/reopen metadata before publication.
2. `Candidates::prepare(plans)` seals the complete original plan cohort. Persist
   `Prepared::control()` asset-side with an independent immutable hash BEFORE any
   effect. It fixes all original operations, roots and baselines. Recovery uses
   `Candidates::restore(control, original_object)`; it cannot rewrite a reply or
   replace an operation in that record. Store resource profiles, recovery minima
   and provider metadata durably as well; a returned packet hash alone cannot
   reconstruct all admission state.
3. Call `Prepared::apply(role, publisher, resources, byte_source)`. Its plans are
   internal; retries cannot accept substitute plans. `Candidates::packet_source`
   serves only the original JSON body. Other bodies use existing guarded sources.
   The SDK verifies bytes, accounts staging/native effects and records immutable
   unselected retention. No Git selected pointer or creative source is changed.
4. `resume` uses the original SDK recovery protocol. `reopen` freshly verifies
   retained bytes without producer input or staging. Uncertain effects remain
   NeedsRecovery with code `uncertain`; acknowledged missing bytes keep code
   `missing_acknowledged`. Do not allocate new operations or reupload implicitly.
5. Keep each returned `Retained` guard. `Prepared::gather` requires exactly the
   complete cohort, rejecting omissions, duplicate roles and mixed controls.
   The resulting `RetainedBatch` holds all byte/protection guards while exposing
   the original return-packet Artifact as `acknowledgement()`. Serialized receipts
   alone cannot construct this type. Inspect/read named candidates through it.

Bounds: original JSON and serialized plan control each 1 MiB; at most 128 output
artifacts plus worker receipt and packet; compact provenance 4 KiB. Existing
SDK/profile body, transfer, metadata, command and stage limits still apply.
Registration can precede bytes; completion and accounting can have separate crash
boundaries. Persist the original controls, preserve scratch on uncertain outcomes,
and reopen retained bytes before semantic completion or cleanup. Any required
independent downstream-owner adoption remains explicit. This component performs
no task completion, scratch deletion, claim withdrawal or creative selection and
does not yet implement `handoff::Lifecycle`'s original actor-generation guard.

The native returned-candidate fixtures publish a synthetic output and its exact
raw reply in ordinary/bare pools, then reopen both with the old producer and
project locations offline. Completed apply/recovery must avoid reopening producer
input or appending another registration. These are local opt-in component checks;
normal hosted CI runs their bounded parser/control counterparts.

## Owned named input preparation

`workspace::Preparation::capture(snapshot, preview, bindings, budget)` checks the
exact original input set, portable destination mapping, logical bytes and worst
case file-data allowance before filesystem or source I/O. Bindings map every
logical ID once to an ASCII relative filename beneath `inputs/`. Traversal,
reserved names, case aliases and file/directory prefix collisions are refused.
Limits: 128 inputs, 512 named directories, 200-byte relative names, 64 GiB per
file and 1 TiB aggregate. The preparation control is at most 256 KiB.

`Workspace::create(existing_parent, new_name, preparation)` explicitly creates
only new caller-owned scratch. It reuses REEL's existing guarded directory
identity API; it does not create a cache or capacity service. Persist the returned
`Ticket::encode()` bytes and preparation control asset-side with independent
original Object pins BEFORE materializing. Tickets are private locators and
ownership controls, at most 16 KiB; copying owner.json into a replacement
directory does not reproduce its physical identity.

`Workspace::materialize(byte_source)` streams each missing named input with a
64 KiB buffer using the existing SDK ByteSource port. For native pools use
`annex::managed::Reader` with the admitted full roster. Copies are checked by
hash and length before a no-overwrite hard link publishes the destination, then
checked again under held read guards. Existing matching files are verified and
reused without opening the source. Differing bytes are preserved and refused.
Only declared paths and four deterministic partial slots per input are inspected;
no directory inventory or unrelated asset hydration occurs.

An interrupted prefix is preserved; retry uses another unused slot. A complete
verified partial can publish without producer input. Four incomplete slots or a
corrupt complete partial require explicit recovery. No error, timeout or Drop
sweeps partials, overwrites files, deletes scratch, releases claims or marks task
completion. One workspace gate excludes competing preparation while other owned
workspaces remain usable. Named directory and file guards block replacement and
mutation during use. Keep the Workspace alive while consumers use its paths.

Recover with `Preparation::restore(control, original_object)`,
`Ticket::decode(ticket_bytes, original_ticket_object)` and `Workspace::reopen`.
`verify` reopens the exact staged inputs without Git metadata or cache access.
Control pins must come from the original admitted operation, not self-hashed
submitted JSON. Namespace/ownership guards require Windows; other platforms refuse
filesystem operations before I/O, while pure planning remains portable.

`Budget` fixes `logical_bytes`, `peak_file_data` and cooperative `millis` (1..300000)
for one materialize/verify pass. The conservative file-data bound counts four
partial slots plus final copies and bounded control bytes; hard-link sharing can
reduce actual allocation. This is not a total filesystem quota or capacity
reservation: directory/FS overhead and other writers need separately admitted
headroom. Native source verification and command budgets also still apply.
Time checks cannot interrupt a blocked kernel I/O. Exceeding a budget preserves
all data and never expires persistent job claims.

Windows fixtures cover actual child exit during copying, exact-ticket retry,
foreign bytes, stale directory identity, junction refusal, scoped exclusion,
source corruption, exhausted slots and cooperative time refusal. The native
ordinary/bare input fixtures compose exact historical resolution, managed reads,
durable claims and owned streaming preparation/reopen. No renderer runs.


## Exact original source-generation use

`Handle::hold(namespace)` requires the original admitted Select receipt, owner,
source revision and full selected Version, then returns the actual SDK source-use
guard. Equal bytes/revision from another operation do not satisfy the original
handle. Keep the guard alive for active work; new source mutations return Busy.
It performs no admission or publication. Drop/process exit releases only live
use; durable claims remain, and cancellation stays explicit. Old namespaces
return Unsupported and are not upgraded. This API does not authenticate an owner,
bind a native pool's actual roster root, or verify/retain payload bytes. Complete
ProtectedJob/Lifecycle still requires those separate joined protections and
original task/control retention. Retained-result verification after settlement
must not revive an old active generation.


`GuardedInputs::protect_claim(handle, metadata, limits)` consumes the already
verified input reader, repeats actual roster/policy/coverage checks, and acquires
the exact original claim's source use at that configured root. ProtectedInputs
owns both source-generation and actual managed byte/config/namespace guards until
Drop; it still implements InputReader with the original byte budget. It accepts
no caller substitute namespace path and performs no claim admission or payload
acquisition. All named inputs must already be held. This is a protection bridge,
not complete task/request/control retention or retained-result Lifecycle.


## Retained task controls and lifecycle

`retention::Seed::prepare` fixes an explicitly pre-enrolled empty Retention
source, owner, minimum, original operation IDs and expected revision. It writes
nothing. `selection` explicitly builds metadata; `admit` verifies/holds actual
native bytes before adopting it. `hold` requires a separately expected selection;
`original` permits only that seed's fixed first adopted revision/context and exact
recorded operation IDs, never a newer/current substitute. Copies of namespace
identity cannot supply a replacement path: resolution uses the actual pool roster.
Small controls are limited to 64 entries, 1 MiB each, 64 MiB logical total and
300000 cooperative milliseconds, further constrained by caller/SDK limits.

`binding::resources` builds fixed role/index paths for the exact task input and
control closure. Original packet JSON bytes (including whitespace), request,
preview, tool, native/upstream declarations and all dependency artifacts must be
explicit. Build/admit the job tree through existing metadata/claim APIs. Capture
`Binding` with three distinct retention seeds and the original handle; it fixes
its own logical ID, task/attempt/tool/preview and resource root, but contains no
self hash. Its separate control selection is built AFTER its bytes are fixed.
Retain the binding and original controls through the existing native publisher,
then `control_seed.admit` while actual native byte guards hold them. Do not store
runtime packets, plans or expanding evidence in Git.

After a response, `Candidates::bind/prepare` preserves raw JSON and freezes ALL
original SDK plans. Explicitly retain raw packet and plan-control bytes and adopt
the result seed with exactly `packet` and `plans`, context `binding.pin().sha256`.
Build/finish `handoff::final_selection` metadata BEFORE task output effects. Its
separate final seed will retain the complete output/receipt/raw-response/plan/
binding cohort, so output retention is independent of input-job settlement.
Control ingress uses the existing native publication API; lifecycle reopen does
not publish, initialize caches, enroll sources or replace protection.

`handoff::Lifecycle::new(Configuration, Publisher, Resources, source)` implements
REEL's existing Lifecycle/ProtectedJob traits. Configuration supplies the trusted
original Ticket and independently known tool, actual pool profile and limits.
Active mode holds retained controls plus streamed actual inputs and the original
job generation. Register/reconcile use only the retained original raw result and
frozen plans; the SDK's one-shot protocol refuses uncertain effects. Final
protection is admitted under actual verified native readers BEFORE returning an
acknowledgement. All guards survive REEL's final journal write. No creative
selection, approval, provider invocation or scratch cleanup occurs here.

RetainedOnly mode reopens original controls, verifies the original job-admission
receipt, all original candidate Ready guards and the exact final cohort. It does
not require input bytes/Git/staging or reactivate a settled job. Acknowledgement
must equal the original retained return-packet Artifact. Lost task acknowledgement
leaves ImportPending; recovery uses original retained state. An uncertain native
effect remains ImportPending, with no replacement operation or effect replay.

Media protection uses `ProtectionBudget`: <=256 objects, <=64 GiB/object,
<=1 TiB logical total, <=300000 cooperative milliseconds plus actual profile
limits. `ProtectedSet` and `GuardedInputs::hold_all` retain verified native readers
without payload Vecs; the small InputReader Vec API remains <=256 MiB. Kernel IO
cannot be preempted and these are not filesystem quotas/capacity reservations.

Error boundaries: pre-admission Budget/Invalid/Denied imply no new control
selection; errors after a possible namespace commit require original-operation
reconciliation. A post-commit deadline returns NeedsRecovery with
`public-control-time-after-admission` or `public-retained-time-after-admission`.
Stale original generations never retry against latest. Native uncertainty preserves
code `uncertain`; completed acknowledgement is never synthesized from file presence.
Full joined child-exit/fault acceptance, production enrollment and activation remain
separate from implementation and the synthetic fixtures below.


The implementation checkpoint5e52253 passed 35 default tests, 10 explicit
native cases and hosted45000757264 (Windows/Linux). Strict Clippy/fmt/diff pass.
The subsequent test-only recovery qualification adds actual child exit83 without
Rust destructors under the real Lifecycle guards:

| Exit boundary | Fixture | Required recovery |
| --- | --- | --- |
| Manual waiting with original input/control guards held | Ordinary and bare | Waiting and durable claims survive; original work can reopen. |
| ImportPending persisted, before candidate registration | Ordinary | Original result/plans complete through reconcile; no replacement operation. |
| Original SDK native import completed, before acknowledgement, then another child observes uncertainty and exits | Ordinary | Real Lifecycle guards span the effect; ImportPending and original uncertainty survive, with no effect replay or producer reads. |
| Results retained, input job settled, before workflow acknowledgement | Ordinary | Original retained cohort reopens with Git/producer/staging offline and no producer reads. |
| Previously acknowledged retained result | Bare | Read-only verification survives exit with unchanged storage state. |

The parent reopens namespace/ledger disk state before and after each child,
requires unchanged checkpoints and then exercises original recovery. The child
recipe is bounded private fixture data, not a new enrollment or product schema.
The client setup extension below also exits after the actual native import and
before acknowledgement while real REEL input/control guards hold. It is a
post-command Imported hook, not a kill during a running native subprocess.
Exact consumer hosted checks and project acceptance remain separate gates.

The joined client lifecycle now uses SDK Publisher for every handoff control;
lower-level fixture initialization remains explicit synthetic setup. Individual
ingress sources remain distinct from the three composite seeds; never consume
a reserved seed's first revision with an individual blob plan.


The explicit SDK [client setup](CLIENT-SETUP.md) shows source enrollment,
original metadata/plan persistence, control ingress, composite admission and
restart reconciliation. `ingress::Control` owns <=1 MiB exact original bytes,
prepares the existing SDK Plan against a separate empty actual-roster Retention
source, and encodes/restores that same wire at <=64 KiB. It never enrolls or
publishes implicitly. Publisher/Ready remain the only native publication and
readback mechanism; the original three seeds retain composite task/control state.
