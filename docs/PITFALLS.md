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

**Evidence:** `docs/vtrace/TRACE.md` `REQ-001`; immutable candidate and
source-linked USTX merge/split fixtures pass. The synthetic two-lane fixture
shows a known wrong note as a disagreement prompt without auto-correcting it.
Composer selection remains open.
The private Guajiro Spanish pilot later found a possible register conflict in
nine source-linked draft notes and rendered a separate lower-pitch A/B. Its
energy improvement remains a review prompt; the imported score was not changed.

## PERF-PF-02: A usable voice is mistaken for an authorized voice

**Pattern:** A producer selects a technically compatible real-person model in
the engine host and renders a song without permission for that speaker and use.

**Domain:** Voice registry, local or remote synthesis, and project export.

**Why it is hard to catch:** Model files and existing recordings may be available
even when consent is absent or scoped to another purpose.

**Structural solution:** Bind speaker permission scope to the model/job and
reject jobs whose purpose, destination, or language is uncovered.

**Status:** OPEN

**Evidence:** `docs/vtrace/TRACE.md` `REQ-003`; imported-take mix jobs reject
missing or mismatched declared permission. Synthesis-host gate remains open.

## PERF-PF-03: A mix loses the exact backing it used

**Pattern:** A producer compares a new vocal over a similarly named backing
and concludes the score or engine improved, while the backing differs.

**Domain:** Render, mixing, A/B comparison, and delivery receipts.

**Why it is hard to catch:** Tracks may share a title and sound similar while
containing different timing or arrangement revisions.

**Structural solution:** Bind the full backing hash, score version, model,
settings, and output hash into every mix receipt and comparison view.

**Status:** OPEN

**Evidence:** `docs/vtrace/TRACE.md` `REQ-004`; synthetic mix/cache receipt and
score/render/dry substitution checks pass. The private Guajiro score-bound
English mix matches the earlier exact-backing WAV hash. Listening remains open.
Rust `mix-passage` now validates the cached source/score/render chain and
creates its own unselected output receipt. Three Guajiro English passage
mixes matched the Python clocks and peaks with decoded samples within one
PCM24 step. A substituted backing digest failed before output creation.

## PERF-PF-04: English note edits erase the source relationship

**Pattern:** A translation absorbs a short note or splits a word, and a
one-to-one note export silently loses which Spanish event was changed.

**Domain:** Bilingual performance scores and score-to-engine interchange.

**Why it is hard to catch:** The new USTX may sound and look plausible while
its note count differs from the source and a later correction cannot be traced.

**Structural solution:** Give performance notes stable IDs and explicit lists
of source-event IDs, record unmatched source events, and reject an export with
unresolved coverage.

**Status:** PARTIAL

**Evidence:** `tests/test_performance_score.py` split/merge fixture; private
Guajiro 61-note/62-event mapping. Human score review remains open.

## PERF-PF-05: A headless engine exports silence before phonemization

**Pattern:** An engine loads a valid score and singer but exports before its
asynchronous phonemizer produces notes, leaving a nominal WAV with no frames.

**Domain:** Local singer engine hosting and dry vocal receipts.

**Why it is hard to catch:** The export API completes without a process error
and can create a 46-byte WAV header.

**Structural solution:** Wait for phonemes before rendering, then inspect the
WAV for nonzero frames and signal before caching it.

**Status:** PARTIAL

**Evidence:** Private six-note OpenUtau pilot first produced a 46-byte WAV;
the corrected host rendered 186533 frames twice with identical hashes. Other
engine adapters still need the same output gate.

## PERF-PF-06: Identical jobs can produce different WAV bytes

**Pattern:** A producer repeats a model job, sees a changed WAV hash, and
silently treats the two outputs as interchangeable or claims deterministic
rendering from the receipt alone.

**Domain:** Singer-model execution and reproducibility claims.

**Why it is hard to catch:** A one-sample-step difference can change the whole
file hash while sounding the same. Other model or runtime changes can produce
much larger differences under the same song title.

**Structural solution:** Keep an exact receipt for each render; compare frame
count, sample differences, and correlation when repeatability matters. Record
the model, singer mode, job, host, and runtime hashes. Do not infer exact
determinism from a successful job.

**Status:** PARTIAL

**Evidence:** The native-English Leif Guajiro first-line job repeated at the
same 178956 frames with different WAV hashes, maximum PCM16 step difference
`3.0517578125e-05`, and correlation above `0.99999999`. The distinct Soil
voice color versus no-color control had correlation around `0.688`, so the
mode selection materially changed the audio. Other backends remain untested.

## PERF-PF-07: Passage mixes masquerade as a complete song

**Pattern:** Several convincing auditions are concatenated or laid over a
similarly named backing while a repeated line or source event disappears.

**Domain:** Full-song assembly and multilingual performance review.

**Why it is hard to catch:** Each passage may sound complete on its own while
the overall song has omitted or duplicated repetitions, or uses a different
backing revision between passages.

**Structural solution:** Bind each passage's source IDs and mix receipt to one
full-song session and exact backing, reject overlap or missing events, and
report any retained historical phrase-label differences.

**Status:** PARTIAL

**Evidence:** `tests/test_assembly.py` synthetic positive and negative cases;
the private Guajiro assembly covers 188 events in three passages. Listening,
score correction and singer approval remain open.

## PERF-PF-08: A quiet phoneme is called a missing sung note

**Pattern:** A short low-energy interval in a dry vocal is treated as proof
that a score note failed, or a short but audible word is rewritten to fix a
problem that has not been heard.

**Domain:** Render inspection, English phonemization and score repair.

**Why it is hard to catch:** Consonant closures can have little waveform energy;
note slot length and actual vocal energy are different measurements.

**Structural solution:** Report note-level RMS, neighboring energy, source
links and word-onset duration as separate review prompts. Keep musical and
lyric edits under human authority.

**Status:** PARTIAL

**Evidence:** `tests/test_render_audit.py` synthetic gap and changed-dry
rejection; private Guajiro audits distinguish the energetic 60 ms “to” from
its quieter following continuation and identify another quiet continuation
near “dog's bark.” Listening and phoneme attribution remain open.
Rust `audit-dry` now verifies the cached score/render chain and reproduces all
187 private Guajiro note prompts across three passages; substituted dry bytes
are rejected before a report is written. This is signal parity, not a heard
word or quality verdict.

## PERF-PF-09: Candidate edits silently reuse an old audition

**Pattern:** A musician changes one note or phonetic idea but the player keeps
an earlier take, or a preview silently drops an edit and presents the result
as the changed score.

**Domain:** Versioned score editing, synthetic preview and A/B comparison.

**Why it is hard to catch:** Imported notes, edit ledgers, USTX files, model
settings and mix receipts can each carry a different version while the page
still plays plausible music.

**Structural solution:** Derive the preview ID from exact input and
implementation hashes; materialize and cache an effective score, singer USTX,
engine job, dry render and mix receipts; reject unsupported phonetic hints and
refuse to overwrite a completed take.

**Status:** PARTIAL

**Evidence:** `tests/test_preview.py` verifies new IDs after pitch edits,
immutable imports, phonetic/human-model rejection, local HTTP preview playback,
exact reuse, and refusal of a substituted cached mix output. A private Guajiro
57-to-55 MIDI preview rendered and mixed through this path and reopened in the
browser on its source clock. Hands-on musician judgment remains open.

## PERF-PF-10: A project script becomes the renderer

**Pattern:** Each song acquires a custom Python script that creates engine jobs,
renders audio, and mixes takes outside the product contract.

**Domain:** Runtime ownership and multi-song reproducibility.

**Why it is hard to catch:** A successful audition can hide the fact that its
rendering rules cannot be reused safely for the next song or language.

**Structural solution:** PERFORM's Rust CLI owns validation, singer jobs,
rendering, mixing, cache writes, and receipts. The project supplies versioned
inputs and records its own creative reviews. Keep the native OpenUtau process
behind a verified adapter.

**Status:** OPEN

**Evidence:** A first Rust engine command reproduced one Guajiro dry WAV byte
for byte. Score/preview preparation, mixing, and the editor still use the
Python prototype, so the failure mode is not yet closed.

## PERF-PF-11: A smooth contour invents a note or singer

**Pattern:** A pitch smoother bridges an acoustic dropout as if a note were
sung, or a male/female/chorus stem label is treated as proof of who sang a
phrase even though the source audio was routed to a safety stem.

**Domain:** Score reconstruction and singer-role defaults.

**Why it is hard to catch:** The result looks clean in notation and plays
plausibly. A stem can lose consonants, a note can contain vibrato, and a role
split may reflect an old metadata decision rather than independent audio.

**Structural solution:** Keep `unknown` as a solver state. Require source
anchors, voiced probability, note-transition evidence and original-mix review
before filling a pitch gap. Role defaults name their exact decision and source
hash, remain candidate edits, and leave conflicting or existing lanes intact.

**Status:** OPEN

**Evidence:** Guajiro's 126 YIN register prompts lack voicing confidence; its
four-lane split routes all 150 seconds to safety. The selected Golden owner
description supports a male-lead candidate default, not accepted per-phrase
casting. Rust role-default tests cover linked notes and false decision text;
classical/AI note solver proof remains open.
