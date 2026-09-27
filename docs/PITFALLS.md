# PERFORM pitfalls

## PERF-PF-01: A matched waveform becomes a score correction

**Pattern:** A musician importing a draft score sees a strong pitch or lyric
match in the editor and accepts an automatic correction as the composer's intent.

**Domain:** Score reconstruction and performed-occurrence alignment.

**Why it is hard to catch:** The aligned sound is persuasive even when a repeat,
ornament, or singer switch makes the written form ambiguous.

**Structural solution:** Keep imported and candidate versions separate, show
uncertainty and evidence by event, and require a named human decision.

**Status:** OPEN

**Evidence:** `docs/vtrace/TRACE.md` `REQ-001`; no editor proof yet.

## PERF-PF-02: A usable voice is mistaken for an authorized voice

**Pattern:** A producer selects a technically compatible real-person model in
the engine host and renders a song without permission for that speaker and use.

**Domain:** Voice registry, local or remote synthesis, and project export.

**Why it is hard to catch:** Model files and existing recordings may be available
even when consent is absent or scoped to another purpose.

**Structural solution:** Bind speaker permission scope to the model/job and
reject jobs whose purpose, destination, or language is uncovered.

**Status:** OPEN

**Evidence:** `docs/vtrace/TRACE.md` `REQ-003`; no job validator yet.

## PERF-PF-03: A mix loses the exact backing it used

**Pattern:** A producer compares a new vocal over a similarly named backing
and concludes the score or engine improved, while the backing differs.

**Domain:** Render, mixing, A/B comparison, and delivery receipts.

**Why it is hard to catch:** Tracks may share a title and sound similar while
containing different timing or arrangement revisions.

**Structural solution:** Bind the full backing hash, score version, model,
settings, and output hash into every mix receipt and comparison view.

**Status:** OPEN

**Evidence:** `docs/vtrace/TRACE.md` `REQ-004`; no render proof yet.
