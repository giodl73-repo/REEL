# Word clock comparison

`cargo run --locked -- compare-word-clocks JOB CACHE OUTPUT` compares a target's two- and three-syllable word durations with cache-pinned evidence from distinct reference songs. The owning project supplies one `perform.word-clock-set.v1` per song and a `perform.word-clock-comparison-job.v1`. The command refuses to overwrite a report, verifies every source audio and timing-evidence hash, checks each syllable duration against its exact event clock, and caches the report.

Words join only when lowercase accented spelling, syllable count and stress index match. Each reference song contributes its median stressed-syllable share once, even if a word repeats. The result includes the timing method of every reference, a mixed-method flag, all qualifying differences, and prompts above the job's threshold. Its stress index is an input claim, not a model judgment of performed stress. The command does not compare pitch, determine natural phrasing, or edit a score.

Each row also recomputes a baseline from reference songs whose declared timing method matches the target. `same_method_reference_song_count`, its median and signed difference remain null or below threshold when there are too few comparable references. `review_support` distinguishes `same-method-corroborated`, `pooled-only`, `mixed-context-only`, `same-method-only`, `same-method-direction-conflict`, and `below-threshold`. The existing pooled `review_prompt` and count remain unchanged for compatibility. A same-method label does not prove independent measurements or musical correctness; it only makes a pooled-method threshold flip visible.

Each comparison row retains `target_event_ids` and `reference_occurrences` by
song. A reference occurrence carries its word ID, event IDs and stressed-slot
share. These exact links let a reviewer find the source phrase behind a median
and inspect disputed joins or repeated words; the median still gives one vote
per reference song.

`cargo run --locked -- compare-word-clock-methods JOB CACHE OUTPUT` checks a
single target word under two cached comparison jobs. It recomputes both Rust
reports from their cache-verified song sets, requires the same selected source
recordings, target events, exact reference word occurrences, spelling, syllable
count and stress index, and requires each paired word span to overlap by at least
25% of the shorter span. This prevents a repeated word several seconds later
from masquerading as an alternative boundary for the same occurrence. It then
reports both signed differences and whether their
direction and threshold status survive the method change. A direction reversal
or threshold change is `boundary-method-review`; a stable direction is still a
listening cue. The job uses
[`perform.word-clock-method-comparison-job.v1`](../schemas/word-clock-method-comparison-job-v1.schema.json)
and produces a cached report without editing either score or recording.

Accepted timing methods are `candidate-score-clock`, `vocal-phone-clock`, `recording-alignment-clock`, `selected-notation-clock`, and `research-notation-beat-clock`. Project song sets require source audio and timing evidence; a licensed external score may omit source audio because it has no linked recording. Product code verifies hashes and clocks, not creative selection, consent, the truth of a source's lyrics, or whether two methods measure the same physical event. Private song sets and recordings remain in their owning project.

`selected-notation-clock` uses an owner-selected MusicXML singer sheet. It requires a pinned Rust rhythm-corpus report and source ID. The word-clock command verifies that source's selected score and receipt match the timing evidence, then checks complete derived lyric-event coverage in source order, exact event identity and lyric text, and each span duration against the selected score analysis. Syllables in one compared word must be consecutive lyric events. Its event clock is score-relative; it does not assert that those seconds align with the selected recording. Word boundaries still require their own documented join.

`research-notation-beat-clock` uses a pinned `research-reference` from the Rust rhythm corpus. It verifies the exact score, external source record, CC0 rights evidence, lyric-event sequence, and each quarter-beat duration. Each word carries `syllable_quarter_beats`; its timing evidence declares `clock_unit: quarter-beats`. The method requires no numeric tempo or audio. The comparison divides each stressed syllable by its own word total, making the share dimensionless; the report still flags it as a different timing method from recording or selected-score seconds. Engraved word boundaries and spelling-based stress remain candidates, and this calculation does not supply a missing BPM or sung timing.

For a multi-verse MusicXML reference, `notation_binding.lyric_verse` must match the selected layer in the pinned rhythm report. A missing or different verse selector fails validation; this prevents a word set from silently borrowing timings from another lyric layer.

A word set may declare `word_identity_status` as `reviewed`, `candidate`, or `unspecified` and list `excluded_event_ids`. The command verifies exclusions exist in the timing ledger and are not reused by compared words. The report carries these labels and counts so a candidate text join or disputed repeat cannot look like reviewed wording. Older sets without a label report `unspecified`.

## Score-to-recording calibration

`cargo run --locked -- calibrate-word-clocks JOB CACHE OUTPUT` compares one
score word set to a recording word/phone ledger for the same cached audio.
The project supplies a
[`perform.recording-word-ledger.v1`](../schemas/recording-word-ledger-v1.schema.json)
and a [calibration job](../schemas/score-recording-calibration-job-v1.schema.json).
The command reuses the strict word-set validator, verifies job and ledger
cache objects, requires identical source-audio identity, and matches words
monotonically by exact accented lexical key. Repeated words remain separate
occurrences. It rejects missing or overlapping phones, changed audio,
unmatched score words, and output overwrite.

For each matched word, the report records score and recording durations,
their ratio, the dominant phone, an unresolved-phone flag, and a terminal
consonant boundary flag. `spn`, `SPN`, and `<unk>` words remain visible but
do not enter the median or threshold queue. A long consonant is a boundary
review cue, never an automatic correction. The recording ledger's word and
phone boundaries are project evidence with their own review status; this
command cannot make an alignment or musical decision authoritative.

The job must declare `comparison_basis`. `independent-notation` is accepted
only with a verified `selected-notation-clock` set and may emit duration
prompts. `shared-recording-derived` retains the word join and ratios but emits
no correction prompts, because a score clock copied from the same alignment
cannot independently confirm recording timing. The owning project remains
responsible for documenting whether its candidate score shares that clock.
Here `independent-notation` means a separately verified notation clock; it
does not prove the composition or transcription was created independently of
the recording.
