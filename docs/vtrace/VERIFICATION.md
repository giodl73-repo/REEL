# Foundation verification plan

## Current document gate

Run commands in `CONTEXT.md`. They verify ROLES/PITFALL/VTRACE structure and
whitespace only. Record command outcomes in `REVIEW.md`.

## Product proof still required

| Requirement | Planned proof | Current result |
|---|---|---|
| REQ-001 | Import/edit fixture proves source hash and ID do not change | pending |
| REQ-002 | Deliberately wrong note, short syllable, repeat, and role switch are all found without invented certainty | pending |
| REQ-003 | Uncovered real-voice job fails before inference; covered synthetic job succeeds | pending |
| REQ-004 | Exact input/output hashes round-trip; changed backing produces distinct receipt | pending |
| REQ-005 | Musician edits both languages and auditions dry/mixed takes | pending |

L0 is local schema/fixture validation once present. L1 adds all repo checks and
editor/audio smoke before push. L2 adds a project-owned pilot, listening review,
consent review, and exact-asset hydration before any real-song claim.
