# Folio review receiver (CONSTELLATION CS-02)

REEL consumes Folio's `folio.review-handoff.v1` data envelope. The vendored
validator, schema and fixtures are byte-for-byte copies of Folio commit
`0b313cd97cd5037ee1eacfea450262b16bbfb1d8`; the
[provenance manifest](contracts/folio-review-handoff.provenance.json) records
each source path, byte count and SHA-256. Consumer tests verify those pins and
run the owner acceptance/refusal fixtures. This is a local companion dependency;
its availability from a remote release has not been established here.

## Reader boundary

`reel-workflow-ui capabilities` retains its existing fields and adds
`reader_capabilities`. Its exact data is also served as
`reader-capabilities.json` under the private host capability. The descriptor
declares the envelope/return versions, 65,536-byte input bound, supported
picture/comparison/recording actions per format and the absence of production
effects. Film supports all three reference kinds, comic supports pictures and
comparisons, and spoken supports recordings. Collection IDs do not choose
behavior at this boundary.

Open reference accepts either an existing REEL reference or a Folio envelope.
A trusted launching application can append
`#folio-handoff=<base64url-of-UTF8-envelope>` to a newly started host's private
URL. The fragment is consumed and removed from the address bar. Same-tab
fragment changes are processed too. Input never supplies executable commands,
host media paths, fetch destinations or a return URL for REEL to open.

The Folio envelope validator checks bounds and return identities. REEL then
checks its reader/format capability and requires exact project, work, source,
board and picture-unit identities before using the existing `matchReference`
resolver. Resolution uses the **current sanitized board observation**, including
currently admitted candidates. Board declarations and a successful metadata CLI
`check` are insufficient to establish that a live candidate is still admitted.
Missing, changed, foreign, ambiguous and unsupported targets refuse before
navigation. Existing manual legacy references retain their previous unique-match
compatibility; new handoffs must carry exact board/unit fields.

A rejected first launch leaves the inspector unselected, including through later
polls. A rejected link in an already open viewer preserves its current selection.
The reference dialog permits a corrected paste and keyboard retry. A comparison
already open must be closed before accepting another launch handoff. Opening
never starts playback, changes clocks, selects assets or performs production.
Comparison-origin basis remains context, not a substitute for checking current
exact assets and the pinned board.

## Return and remaining integration

After successful resolution, Copy return to Folio exports the original normalized
envelope, retaining the reviewed edition, entity v2/group and optional browse
context. Clipboard refusal exposes selectable compact JSON. Compact encoding
keeps a valid maximum-sized envelope within the original byte bound. This is
data-only; copying it records no creative review decision or acceptance.

CS-03 supplies Folio's trusted local application/board bindings, launch UI and
return importer. Folio must verify the producer mapping digest and its exact
registered edition/target before launching. The receiver's syntactic acceptance
of `mapping_sha256` does not verify an Octavo registration. Local shelf/focus
restoration stays with Folio. CS-04/05 supply the actual producer mapping and
registration; CS-06 qualifies the complete cross-application journey. The
receiver tests alone do not close those requirements or prove media access.

## Checks

`npm run test:model` in `tests/browser` includes the owner fixture/digest and
receiver checks. `node board.mjs` also runs `checkFolioHandoff` against the real
host with synthetic inputs: exact target/clock identity, v2 return-copy fallback,
same-document navigation, stale first-launch refusal without later substitution,
keyboard correction and 360px layout. Native tests verify private module routing
and CLI capabilities. Unix snapshot-host routes have corresponding platform-gated
tests; a Windows run does not qualify those Unix runtime paths.
