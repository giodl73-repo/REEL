# Evidence-led note reconstruction

## Implemented Rust review pass

`cargo run -- review-notes SESSION SCORE PITCH_AUDIT CACHE OUTPUT` verifies the
three exact cached inputs and isolated vocal, requires matching session IDs,
hashes, note IDs, source-event links, pitches, and clocks, then writes a new
`perform.note-review-queue.v1` file. It never edits a score. Phrase groups use
the imported line and occurrence; an unmapped line remains an explicit null
group. Each note retains the written pitch, YIN observation, written/acoustic/
octave/unknown hypotheses, and the source listening clock. Short or unstable
measurements expose only written and unknown hypotheses. A median/MAD phrase
offset is a listening prompt, never an automatic transposition. Spacing above
30 ms is listed as an unresolved gap, with possible interpretations but no
inferred note or silence classification. Ten-millisecond RMS bins from the
cache-verified isolated vocal show gap energy relative to adjacent windows;
that measurement cannot establish whether a gap is a breath, rest, unpitched
sound, stem artifact, or score timing error.

This is the first classical triage layer. The frame-level pYIN/Viterbi tracker,
audio-to-score alignment, measured note boundaries, gap classification using
original-mix and phone evidence, and a local CREPE comparison are still to be
implemented. The current YIN report has no voiced probabilities, so a model
agreement or correction confidence must not be inferred from this queue.

PERFORM should use the selected recording, draft score, performed lyric form,
and existing stems to propose a performance score. A guessed note must remain
a candidate with a reason and a listening window. Repeated syllables, breaths,
vibrato, consonant closures, and stem leakage must not become fabricated notes.

## Classical baseline before a model

1. **Fix the form before pitch.** Unfold human-reviewed repeats and partial
   restarts. Preserve stable source event IDs and exact recording clock. Align
   draft score and audio inside each occurrence using constrained dynamic time
   warping (DTW), with strong phrase anchors and a path that may leave a source
   event unresolved. Do not stretch one fixed event count over a missed repeat.
2. **Measure continuous F0.** Extract frame-level pitch candidates, voiced
   probability, and energy from the isolated vocal. Run pYIN as the primary
   classical baseline: its multiple candidates and HMM/Viterbi track avoid
   committing to one frame-wise YIN estimate too early. Compare the original
   mix around low-energy or suspicious stem intervals.
3. **Segment notes, then fit pitch.** Use vocal onset/offset evidence, syllable
   nuclei, and score-boundary priors to find note transitions. Estimate each
   note's stable center with a robust weighted median, excluding consonants and
   unvoiced frames. Preserve vibrato, ornaments, slides, and melismas as contour
   detail; do not turn every oscillation into a separate note.
4. **Solve the phrase jointly.** A dynamic program may choose among the written
   pitch, acoustic pitch, octave alternatives, and `unknown`. Costs include F0
   likelihood, duration, source-aligned onset, written interval, and continuity.
   The transition penalty must be weak enough to allow real melodic leaps.
   Score spelling and key are separate notation decisions; a note's acoustic
   frequency does not select an enharmonic name.
5. **Classify gaps.** Compare vocal energy, original mix, phone/character
   alignment, note continuation, and neighboring anchors. Label a gap `rest`,
   `breath`, `consonant closure`, `stem dropout`, `unpitched vocal`, or
   `unresolved`. A missing measurement stays unresolved; never fill silence by
   drawing a smooth line between two notes. Timing edits require a newly
   measured boundary and explicit rebuild of dependent score and render maps.

For Guajiro, the present YIN screen reports 126 register prompts but no
voicing confidence. A quick diagnostic found only 40 within one semitone of
`score - source = 12`; 20 round near 10 and 20 near 14. A blanket octave shift
would therefore be unjustified. The first useful solver output is a grouped
phrase review queue with competing note and octave hypotheses, not an amended
score.

## Local AI as a second evidence stream

- Run a separately implemented pitch model such as CREPE on the same
  cache-verified vocal. Compare its contour with pYIN by frame and note. Model
  agreement is useful triage, but correlated errors and stem artifacts remain.
- Use local known-text word/phone alignment for onset and coda questions.
  Unconstrained transcription can look for omitted or repeated words; it does
  not override the canonical poem or a human-reviewed performed form.
- For role defaults, use project role records and owner descriptions first.
  A local speaker-embedding or chorus/polyphony model may rank ambiguous
  phrases, but pitch range alone must not decide male/female identity. The
  output is a suggested role with source evidence and confidence, not a
  selected singer or permission grant.
- A language model can explain conflicts or propose review questions from
  measured evidence. It must not directly rewrite a note ledger from a prose
  description or call an uncertainty gap a corrected melody.

Rust owns the document, solver, job and receipt contracts. Native DSP/model
runtimes can run locally behind versioned adapters. All project audio stays in
the owning cache. Each proposal records input hashes, method/version, event
IDs, alternatives, confidence limits, and the exact source excerpt to hear.
Composer and poet decisions remain separate from machine outputs.

## First acceptance test

Use Guajiro's first 27-second passage and the later nine-note register case.
The solver must (a) preserve all source/repeat links, (b) distinguish the
existing wrong-octave hypothesis from uncertain notes, (c) leave a synthetic
stem dropout unresolved, (d) produce a candidate diff without changing the
source, and (e) let Giovanni hear A/B against the Golden. Then test Pregón's
lead/chorus handoff before applying defaults across 32 songs.

## Primary methods

- Mauch and Dixon, [pYIN: A Fundamental Frequency Estimator Using
  Probabilistic Threshold Distributions](https://webspace.eecs.qmul.ac.uk/s.e.dixon/pub/2014/MauchDixon-PYIN-ICASSP2014.pdf).
- Kim et al., [CREPE: A Convolutional Representation for Pitch
  Estimation](https://arxiv.org/abs/1802.06182).
- Meron and Hirose, [Automatic Alignment of a Musical Score to Performed
  Music](https://www.jstage.jst.go.jp/article/ast/22/3/22_3_189/_article/-char/ja).
- Krige, Herbst and Niesler, [Explicit Transition Modelling for Automatic Singing
  Transcription](https://www.tandfonline.com/doi/full/10.1080/09298210902890299).

# Frame pitch evidence for score reconstruction

The Rust CLI supplies three bounded operations:

1. `track-pyin SESSION SCORE CACHE START END OUTPUT` records frame-level probabilistic YIN pitch, voiced probability, and exact input hashes.
2. `track-crepe SESSION SCORE MODEL_RECORD RUNTIME_RECORD RUNTIME_DLL CACHE START END OUTPUT` runs a pinned ONNX pitch model locally and records frame pitch and periodicity. Model provenance, runtime provenance, and both cached binaries must agree by SHA-256 and byte count.
3. `compare-phrase SESSION SCORE PYIN_TRACK CREPE_TRACK PHONE_LEDGER HUMAN_FORM CACHE FFMPEG OUTPUT` compares the two tracks with draft notes, phone candidates and independently recorded occurrence clock. It also measures isolated-vocal and original-mix energy across note gaps and conflicting phrase endings.

All inputs must be present in the content-addressed cache; output is a new JSON report and existing outputs cannot be overwritten. The comparison is deliberately a review aid. The two methods share the same stem; agreement can still reflect a separation artifact or octave error. The note clock is derived from the phone ledger, so agreement in note boundaries is not an independent alignment test. The original mix contains accompaniment, so its RMS is context rather than singer pitch. The human-reviewed form may have candidate timing even when its performed wording is reviewed.

No operation changes a source score or selects a take. A composer can use the report to audition, edit a separate candidate, and review a new render. Tests cover bounded windows, mismatched source hashes, frame normalization, and robust pitch statistics.

Phrase-tail statistics require the complete human-form occurrence inside the bounded analysis window. The comparison now rejects a window that ends before the form candidate ends; a partial voiced fraction cannot stand for the full phrase tail. The Guajiro lines-three/four rerun covers the complete 36.002-second form ending.
