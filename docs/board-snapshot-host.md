# macOS/Linux board snapshot previews

`reel-workflow-ui serve-snapshot` makes the existing board's declared image and
audio previews available through an explicit local host on macOS and Linux.
It uses cooperative files and immutable verified buffers. Windows `serve` and
its native file/directory guards remain a separate route.

## Run a generated example

Build the UI and existing synthetic fixture example with an external Cargo
target directory, as described in [installation](setup/install.md). Choose a
new absolute sample directory outside source, with an existing physical parent
directory. A macOS `/tmp` or `/var` alias should be resolved for this synthetic
fixture's journal guard; do not weaken that guard.

```text
cargo build --manifest-path crates/reel-workflow-ui/Cargo.toml --bin reel-workflow-ui --example synthetic --locked
cargo run --manifest-path crates/reel-workflow-ui/Cargo.toml --example synthetic --locked -- create NEW_ABSOLUTE_SAMPLE
reel-workflow-ui check NEW_ABSOLUTE_SAMPLE/board.json PRINTED_RAW_SHA256
reel-workflow-ui serve-snapshot NEW_ABSOLUTE_SAMPLE/board.json PRINTED_RAW_SHA256 --idle-seconds 300 --max-seconds 600
```

The host prints its private random-capability loopback URL. Open that URL to
review the generated artwork and Spanish/English test tones on their independent
6/8-second clocks. Browser opening requires `--open`; audio playback requires
the user to press Play. Tones do not qualify spoken translation or performance.
The host uses existing previews; it invokes no renderer, provider or AI account.

## Snapshot behavior

The board must pass exact raw-byte pin and metadata validation. Startup opens
no previews or journals. Public state removes local media paths and journal
bindings, preserves exact declared versions/cues/approval references and labels
the session **Snapshot view. Reopen to load changes.** Journal watches are
explicitly not observed. Returned journal candidates are not discovered; an
explicitly declared candidate remains visibly unselected.

`state.json` exposes a strong ETag for its fixed serialized representation.
Matching `If-None-Match` requests receive a body-free 304 after the usual session,
Host and Origin checks. The browser reuses only its last accepted in-memory body;
this does not load new metadata or begin journal observation. Responses remain
`no-store`. Preview validation and immutable-buffer behavior are unchanged.

Only a requested, declared preview opens. The host uses Unix no-follow and
nonblocking flags, checks the held object is an ordinary file of the declared
length, and reads/verifies its full length and SHA-256 into a private buffer.
It sends no preview response body until verification succeeds. GET/HEAD and
byte ranges then use that immutable buffer. In-place writes, replacement or
deletion of the original path cannot alter the active/cached snapshot.

Inactive cache entries can be evicted. A later request reopens and verifies
content if no snapshot remains cached. Wrong bytes/lengths and nonregular or
symlink leaves refuse. This proves the content of a snapshot; it acquires no
ongoing namespace guard or native retained-custody claim. Metadata stays pinned
for the session, even if its source file changes. Reopen explicitly to load a
different pinned board or changed journal observations through a supported route.

## Bounds and transport

| Resource | Bound |
| --- | --- |
| Input metadata / serialized public state | 8 MiB each |
| Individual preview | 128 MiB |
| Aggregate preview payload | 256 MiB, including loading, cached and active buffers |
| Cached previews | Eight; active entries cannot be evicted to start duplicate loads |
| Concurrent request workers | 16 |
| Preview loads | Serialized; duplicate requests share the verified buffer, waiting is deadline-bounded |
| HTTP header | Existing shared 8 KiB / 64-header parser limits |
| Request budget | 10 seconds, also bounded by remaining idle/session life |
| Defaults | 900-second idle timeout; 21,600-second maximum session |
| Permitted lifetime options | Idle 1..3600 seconds; maximum 1..86400 seconds |

Budget is reserved before allocating/reading a preview and remains charged until
the last buffer owner drops. Range responses borrow slices rather than making
full-preview copies. The payload budget is not a total process-RSS promise:
metadata, allocator overhead, socket buffers and bounded transport work are
separate. Filesystem reads are cooperative local I/O, not contained workers.
Deadline checks occur between I/O calls; socket timeouts and the operating
system bound individual waits rather than providing a real-time shutdown guarantee.

The host reuses the existing loopback parser and response policy: exact
Host/Origin checks, private random token, GET/HEAD only, strict route handling,
MIME allowlist, no directory listing, and no arbitrary-file, upload, job or
selection endpoint. Missing preview files return 404, content conflicts 409,
invalid ranges 416 and temporary budget/concurrency pressure 503. Saturation
uses a bounded header and 100-millisecond rejection budget; it does not
create extra preview workers. Shutdown stops the viewer without cancelling jobs,
releasing native claims or retiring project scratch.

## Qualification

Run the UI workspace's all-target tests, strict Clippy and formatting, and the
board JavaScript syntax check. Real HTTP tests require permission to bind a
loopback listener; a sandbox refusal is not a passing transport check.

Tests cover exact PNG and bilingual WAV responses, public-state privacy,
selected/historical/declared-candidate preservation, HEAD/ranges and hostile
routes, concurrency recovery, deadlines, symlink/FIFO/directory refusal,
changed inputs, shared loads and aggregate budget lifetime. A paused-response
test changes/replaces the source after verified loading and checks all returned
bytes remain the original snapshot. The existing UI CI matrix includes these
tests on macOS/Linux without changing Windows native-host qualification.

Record local HTTP, browser and hosted results separately. Desktop/narrow browser
layout, user-initiated playback and language switching require an actual browser;
HTTP bytes and JavaScript syntax alone do not qualify those behaviors. This
local slice is based on the unmerged, separately qualified PR #479 head
`840cceb6`; publication, hosted results, native managed storage and live Unix
journal watching are separate steps. See [cross-platform status](cross-platform.md).

Local verification on macOS arm64 with Rust/Cargo 1.99.1 passed all 21 UI tests,
strict Clippy, formatting and JavaScript syntax checks. `TMPDIR=/tmp` exercised
the macOS temporary-directory alias, with owned test roots resolved before
journal creation. No installed Playwright browser executable was available;
desktop/narrow layout and user-initiated browser playback remain unqualified.
Linux execution and Windows regression checks for this unpublished slice remain
hosted follow-up work; earlier PR #479 results cover only its tested head.
