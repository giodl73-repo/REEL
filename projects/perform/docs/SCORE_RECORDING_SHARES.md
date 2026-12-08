# Score and recording word shares

`cargo run --locked -- compare-score-recording-shares JOB CACHE OUTPUT` compares
one song's verified notation rhythm with its source-aligned recording clock.
The [job](../schemas/score-recording-share-job-v1.schema.json) names a cached
Rust rhythm-corpus report, its source ID (an unselected target or owner-selected
reference), a cached
[score/source binding](../schemas/score-source-binding-v1.schema.json), and a
recording word-clock set. The binding ties the exact score to the exact source
audio and the owning project's source package. The recording set must say
`recording-alignment-clock` or `vocal-phone-clock`.

An owner-selected reference can be compared directly; its cached selection
receipt remains required. The report names `score_role` and
`score_selection_state`. A research reference cannot be used as the project's
score, and a selected sheet is still compared against a separately bound
recording clock rather than accepted as proof of its own timing.

PERFORM verifies every cached input, the score and audio binding, the full
ordered lyric-event sequence, and each compared word's consecutive event IDs,
text, stress position, score beat duration and recording second duration. It
then compares the stressed syllable's fraction of its word. A threshold emits
listening prompts; the report carries exact note locations and recording
event IDs. The output is cached and cannot overwrite an existing report.

Shares are dimensionless, so a score without a written BPM can be compared
with a recording without inventing a tempo. A candidate score may itself have
been informed by the recording. A matching label or different share cannot
prove independent score accuracy or justify an automatic edit. Review the
source phrase and alignment confidence before changing notes.

An optional `alternate_recording_set` in the same job compares a second
cache-pinned acoustic word clock against the same score and source audio.
PERFORM recomputes both reports, requires matching song, source, score, word
IDs, event IDs, stress and score locations, and requires word spans to overlap
by at least a quarter of the shorter span in recording time. Every word then reports whether its prompt
survives, disappears, appears, or has an incompatible occurrence span. The
summary counts these cases. A surviving prompt is an arithmetic result, not an
alignment-confidence verdict. When the alternate timing evidence includes
per-event `join_status` and `review_required`, the report carries those exact
statuses and groups surviving prompts as `supported-candidate`,
`review-required`, or `unassessed`. A supported candidate is still a machine
alignment; source listening and composer review remain necessary.
The report also exposes the largest per-event start/end shift between the two
clocks and marks whether every boundary stays within 2 ms. A separate summary
count identifies supported-join survivors whose event clocks are unchanged by
that tolerance; this is a stricter listening priority, not an accuracy claim.

A synthetic two-syllable fixture checks a large difference and rejects changed
lyric order and source audio. The private CAIMITOS pilot compares 33 words in
the current *Palabras y más palabras* singer score; a five-song continuation
examines 168 words from uniform-note candidate scores. Those private assets
remain in the owning project and shared cache.
