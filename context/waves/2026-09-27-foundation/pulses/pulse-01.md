# Pulse 01: Repository and contract foundation

## Product outcome

Define the song-session, review-event, engine-job, and render-receipt contracts
for a synthetic passage, including score/audio clocks and singer lanes.

## Current checkpoint

The versioned song-session, candidate-edit, and review-event contracts now
have JSON Schemas and standard-library validation. A synthetic HTTP fixture
exercises immutable source, edits, hash rejection, byte-range audio, and
cross-origin edit denial. The first private Guajiro passage opens in the
workbench with 62 source-linked events and exact cache-verified media.
A generic imported-dry-vocal mix job and hash-bound output receipt now exist,
with a project-owned permission record gate for human-voice model inputs.
An USTX import/export contract now preserves source-event links across
performance-note merges and splits. Guajiro's first English passage proves
two merges, one split, and complete 62-event mapping in a 61-note draft;
the singer-free export loads in the installed OpenUtau parser.
The browser now opens this performance score beside the source events and
writes note-level pitch, clock, lyric, and lane proposals to a separate
candidate; an explicit export option applies them to singer-free USTX.
Engine inference, a corrected engraved performance score, and a full synthetic
song fixture remain open. VTRACE product requirements remain proposed or partial.

## Next implementation

Define the synthesis engine job contract and host. Add a generated synthetic song
fixture with wrong note, short syllable, repeat, and two singer lanes. Then
move from pitch-proposal view to an engraved, editable performance score.

## Validation

Run all commands in `CONTEXT.md`, `py -m unittest discover -s tests -v`, and
`node --check perform/static/app.js`. Validate the private project session and
review report against the JSON Schemas in CAIMITOS, then hydrate its manifest.
The eleven synthetic tests and first project validation pass; product readiness
and human musical review remain open.
