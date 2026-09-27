# PERFORM

**A local-first singing performance studio.** PERFORM connects a recorded song,
its score, its words, and a singer engine so a musician can correct the score,
shape a performance, render dry vocals, and compare takes against the source.

PERFORM is a separate Design Labs product alongside SCORE and REEL. SCORE
studies and reviews musical works. PERFORM makes and checks sung performances.
REEL assembles selected audiovisual works. These products exchange versioned
artifacts rather than private runtime internals.

## Product promise

Open a song and see its original recording, isolated vocal, accompaniment,
engraved score, lyrics, and performance evidence on one timeline. Correct
notes, rests, repeats, voices, syllables, pronunciation, breaths, and phrase
timing. Render the same reviewed musical form in different languages and
voices. Hear the dry vocal and a mix with the original accompaniment, compare
the take with the source, and export a reproducible receipt of every input,
model, edit, and output.

The initial proving project is CAIMITOS: 32 selected Spanish songs, working
English adaptations, original backing tracks, and machine-draft scores. Its
private recordings, poems, model weights, and human decisions stay in CAIMITOS
or its approved cache. PERFORM contains product code and synthetic/public
fixtures only.

## What the product owns

- A local editor for score, lyrics, audio evidence, singer lanes, and review.
- A score validator that marks uncertainty and compares notation with the
  performed recording without silently changing either.
- An engine host and model registry for local singing synthesis, including
  evaluation and later training/adaptation of consented or licensed voices.
- A render and mix pipeline for dry vocals, accompaniment mixes, and A/B
  listening, with stable hashes and provenance.
- Portable manifests and CLI contracts so CAIMITOS and other projects can use
  the studio without placing their private data here.

## First vertical slice

The first result is a reviewable 20–30-second passage: import a recorded song
and draft score; show note/lyric mismatches; correct a versioned performance
score; render Spanish and English dry vocals locally; mix each over the same
backing; and compare the three performances on one clock. The CAIMITOS pilot
will use *El guajiro pintor*, but the product test fixture must be unrelated
synthetic music. A second pilot must exercise changing singer roles.

This first slice is a quality test of the score, underlay, engine, and editor.
It is not a promise that existing singing models will pass. A new or adapted
engine is inside PERFORM's scope if they do not.

See [the architecture](docs/ARCHITECTURE.md) and [milestones](docs/MILESTONES.md).
The [product plan](PRODUCT_PLAN.md), [operating context](CONTEXT.md), and
[first wave](context/waves/PHASES.md) describe the build sequence and gates.

## Current state

Product charter established. Editor, engine host, validator, and renderer are
planned, not yet implemented or auditioned. No CAIMITOS audio has been copied
into this repository.

## License

This private incubation repository is [all rights reserved](LICENSE.md) until
the owner approves a public licensing scope. No private project asset is
licensed by this repository.
