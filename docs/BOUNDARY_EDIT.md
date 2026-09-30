# Adjacent sung-note boundary candidate

`perform shift-boundary SESSION SCORE CANDIDATE LEFT_NOTE_ID DELTA_MS CACHE OUTPUT_DIR`
creates a new, unselected performance-score candidate. It is a local Rust
operation. All three input documents must already be in the verified cache;
the output directory must be new. The command writes `candidate.json` and a
`perform.boundary-candidate-receipt.v1` with exact input/output hashes, note
IDs, source-event IDs, phrase occurrence and old/new boundary.

The two notes must be adjacent on the same singer lane and within the same
performed phrase occurrence. Their current end/start must meet within 2 ms.
The requested shift is a nonzero integer from -500 to +500 ms. Each resulting
note must retain at least 80 ms, and the complete score must still export to
a nonoverlapping singer-free USTX. The left note's start, right note's end,
lyrics, pitches, source links and other notes do not change.

The workbench exposes this command through **Move shared boundary** on a
selected performance note. It saves the Rust-produced candidate and receipt,
then asks for another preview. The current browser retains only the current
candidate; a separate review player or saved take is needed for A/B listening.

This is a timing audition tool. It cannot determine that an onset, consonant,
stress or melody is correct, and it does not accept a score. A musician must
hear the original and both rendered takes on the same backing clock before
recording a decision. Phonetic hints still fail closed at singer-free export.
