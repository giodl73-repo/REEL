# PERFORM Product Plan

## Thesis

A musician needs one workbench to reconcile a performance with a draft score,
edit language-specific sung phrasing, render a chosen singer, and hear the result
against the exact accompaniment. The system must expose uncertainty and preserve
the source. See `docs/ARCHITECTURE.md` for component boundaries and
`docs/MILESTONES.md` for capability stages.

## First user workflow

Import a 20–30-second synthetic passage with recording, backing, two singer
lanes, lyrics, and a deliberately flawed draft score. Locate a wrong note,
short syllable, repeat, and singer switch; edit a versioned candidate; render
Spanish and English dry vocals; mix each with the same backing; compare on one
clock; export an input/output receipt.

## Sequence

1. Define stable song-session and job contracts, clocks, hashes, and error states.
2. Build the score/audio evidence editor and validator.
3. Host local synthesis backends and evaluate phrase quality by listening.
4. Add mix/comparison and full-song role, chorus, and bilingual stress tests.
5. Integrate project-owned packages only with source, consent, and review gates.

The read-only Rust rhythm corpus command is an early score-evidence slice:
it compares cache-pinned selected sheets and a draft by meter, pulse, note
length and multi-note syllable representation. See
`docs/RHYTHM_CORPUS.md`. Word-stress analysis and correction proposals require
reviewed annotations and held-out evaluation.
The Rust word clock command compares cache-bound event durations for matching
two- and three-syllable words across songs while retaining each timing method.
It emits review prompts, not correction proposals; performed stress and phrase
quality still need listening and held-out evaluation.
The Rust [score/recording share command](docs/SCORE_RECORDING_SHARES.md) also
compares verified notation beats with recording seconds within one song, after
checking the complete ordered lyric sequence and exact source-audio binding.
Its threshold is a listening queue, not a score edit.

## Non-goals for the first wave

- Claiming that a synthetic fixture validates CAIMITOS score accuracy or vocals.
- Training on real voices before speaker-specific consent and data review.
- Importing CAIMITOS private media into the PERFORM repository.
- Replacing a composer's score decision, lyric authority, or release decision.

## Dependencies and consumers

PERFORM may consume project-provided MusicXML, stems, lyrics, alignment evidence,
and local model packages through versioned manifests. CAIMITOS is the first
private proving project. REEL may consume selected audio exports. SCORE remains
an independent review rubric. No dependency is integrated yet.
