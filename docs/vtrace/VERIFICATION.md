# Foundation verification plan

## Current document gate

Run commands in `CONTEXT.md`. Synthetic tests exercise the session, candidate,
analysis, HTTP, imported-vocal mix, and USTX split/merge boundaries. The CAIMITOS pilot
separately checks ten cache objects.

## Product proof still required

| Requirement | Planned proof | Current result |
|---|---|---|
| REQ-001 | Import/edit fixture proves source hash and ID do not change | partial: synthetic immutable-edit and hash tests pass |
| REQ-002 | Deliberately wrong note, short syllable, repeat, and role switch are all found without invented certainty | partial: Guajiro short-slot, gap, English-fit, and cross-proposal pitch screens; wrong-note adjudication and role proof pending |
| REQ-003 | Uncovered real-voice job fails before inference; covered synthetic job succeeds | partial: mix import rejects missing/wrong-scope human permission; synthesis host remains open |
| REQ-004 | Exact input/output hashes round-trip; changed backing produces distinct receipt | partial: synthetic dry/backing/output and cached receipt hashes pass; distinct-backing and real-song proof pending |
| REQ-005 | Musician edits both languages and auditions dry/mixed takes | partial: source playback and candidate edits; no new dry vocal or musician audition |

Two synthetic USTX tests prove merge/split identity and reject a modified
source or incomplete coverage. The Guajiro import maps all 62 source events
through 61 English performance notes; the singer-free export loads in the
installed OpenUtau 0.1.569 beta parser. This verifies interchange structure,
not melody, lyric fit, voice quality, or singer-engine output.
An additional candidate test proves a note pitch can change and export while
the imported USTX, performance score, and source-event links remain byte-for-byte
intact. The browser loaded the 61-note Guajiro score and showed both note and
source relationships; no human edit or listening selection is recorded.

L0 is local schema/fixture validation once present. L1 adds all repo checks and
editor/audio smoke before push. L2 adds a project-owned pilot, listening review,
consent review, and exact-asset hydration before any real-song claim.
