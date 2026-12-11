# PERFORM invariants

## PERF-I-01: Source and candidate score stay distinct

**Claim:** An edit to a performance score never overwrites the imported source
score or its identity.

**Why it matters:** Otherwise a guessed correction can masquerade as original
composer notation.

**Enforcement:** V1 workbench writes event edits only to a separate candidate
file and validates the source score hash before loading it.

**Evidence:** `tests/test_workbench.py` source-byte and reopened-candidate test;
VTRACE `REQ-001`. Other future edit surfaces still require this gate.

**Status:** PARTIAL

## PERF-I-02: Real-voice jobs require scoped permission

**Claim:** A job using a real person's voice model cannot start without a
recorded, speaker-specific permission scope that covers that use.

**Why it matters:** Composition and manuscript rights do not grant voice-model
rights.

**Enforcement:** Imported-take mix jobs require a cache-verified project
permission record bound to speaker, model, language, private-audition use, and
synthesis mode. The first OpenUtau synthesis adapter accepts synthetic singers
only; a human-singer adapter still needs the permission gate before use.

**Evidence:** VTRACE `REQ-003`; negative and positive synthetic mix fixtures.

**Status:** PARTIAL

## PERF-I-03: A render identifies exact inputs

**Claim:** Every retained render receipt names the score version, lyric underlay,
backing, model, settings, and input/output hashes used to create it.

**Why it matters:** An audition cannot be reproduced or compared if any input
can silently change.

**Enforcement:** The imported-take mix receipt pins the song session, source
score, candidate, dry vocal, exact backing, model, gain, and output cache hash.
The first OpenUtau dry-render receipt pins USTX, singer and vocoder bundles,
runtime core, host implementation, and output bytes. Full settings capture,
song-score linkage, and combined dry/mix receipts remain pending.

**Evidence:** VTRACE `REQ-004`; synthetic mix/hash fixture.

**Status:** PARTIAL

## PERF-I-04: Performance notes retain source-event identity

**Claim:** A split, merge, or omitted source event is visible in the
performance score and never silently disappears during USTX export.

**Why it matters:** English words may need different note groupings while the
Spanish recording and score remain immutable evidence.

**Enforcement:** The separate performance-score ledger stores stable note IDs
and source-event links. Export rejects unmatched source events.

**Evidence:** Synthetic split/merge tests and the Guajiro 61-note/62-event
transfer; VTRACE `REQ-001` and `REQ-002`.

**Status:** PARTIAL
