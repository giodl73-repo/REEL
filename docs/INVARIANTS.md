# PERFORM invariants

## PERF-I-01: Source and candidate score stay distinct

**Claim:** An edit to a performance score never overwrites the imported source
score or its identity.

**Why it matters:** Otherwise a guessed correction can masquerade as original
composer notation.

**Enforcement:** Planned versioned song-session contract and immutable import.

**Evidence:** No implementation test yet; VTRACE `REQ-001`.

**Status:** OPEN

## PERF-I-02: Real-voice jobs require scoped permission

**Claim:** A job using a real person's voice model cannot start without a
recorded, speaker-specific permission scope that covers that use.

**Why it matters:** Composition and manuscript rights do not grant voice-model
rights.

**Enforcement:** Planned engine-job validation; no engine host exists yet.

**Evidence:** VTRACE `REQ-003`; negative fixture pending.

**Status:** OPEN

## PERF-I-03: A render identifies exact inputs

**Claim:** Every retained render receipt names the score version, lyric underlay,
backing, model, settings, and input/output hashes used to create it.

**Why it matters:** An audition cannot be reproduced or compared if any input
can silently change.

**Enforcement:** Planned render-receipt schema and resolver checks.

**Evidence:** VTRACE `REQ-004`; fixture pending.

**Status:** OPEN
