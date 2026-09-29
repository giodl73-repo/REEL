# Rhythm corpus analysis

`cargo run --locked -- analyze-rhythm-corpus JOB CACHE OUTPUT` reads a
[versioned job](../schemas/rhythm-corpus-job-v1.schema.json), verifies every
referenced score and selection receipt against the local SHA-256 cache, and
writes a read-only report. The command refuses to overwrite an output and
ingests its report into the cache. The owning project keeps its private job,
score, receipt, and output; PERFORM stores only product code.

One source is the **target** and at least one is a **reference**. An
`owner-selected` reference needs a pinned selection receipt. An independently
published `research-reference` needs a pinned
[source and rights record](../schemas/external-score-source-v1.schema.json)
whose score hash matches the exact cached input; it
is not a project score selection. These are project claims backed by exact
bytes, not PERFORM's independent approval. A target can remain an
`unselected-draft`. The report keeps each state and score/record locator
visible. Research references do not count as selected songs for held-out
evaluation.
For a research reference, the declared title must also match the MusicXML
movement title or work title (case-insensitively). This catches mislabeled
exports but does not independently verify the language or lyric content.

The parser accepts a MusicXML vocal part with fixed meter and divisions, or a
timed PERFORM performance-score JSON. A multipart MusicXML job names its vocal
`part_id`; the accompaniment remains in the verified source but is excluded
from lyric statistics. A part with multiple voices can name an exact `voice_id`.
The parser follows that voice's note positions through backup/forward moves,
rejects overlap or backward movement, and refuses to omit lyric text from any
other voice. Without `voice_id`, displaced notes remain unsupported. Balanced
backup/forward moves used to position a direction remain allowed when they
return to the original note stream before another note. Meter or tempo changes
and unsupported meter/pulse pairs are rejected instead of guessed.
When a vocal part contains more than one lyric layer, even on separate notes,
the MusicXML source must name the exact `lyric_verse` number. The parser rejects duplicate text entries for
that verse on one note, resets word grouping across notes carrying only another
verse, and records the selected layer and gaps in the report. The 2/4 meter now
supports a quarter-note pulse. Each lyric layer is one reading of a score, not
an independent song for reference counting.
MusicXML tempo and meter are checked against the job. When a MusicXML score
has no numeric tempo, `quarter_qpm` is omitted and the report leaves BPM and
seconds unavailable while retaining note lengths in beats. JSON score tempo
and meter are declared by the project because that format lacks those fields.
The chosen pulse is a quarter or, for 6/8, a dotted quarter. For example, a
6/8 quarter tempo of 143.5546875 becomes 95.703125 dotted-quarter pulses per
minute. Note lengths are reported in both seconds and comparison pulses.

The report inventories first engraved note durations, following unlyriced
non-rest notes, ties, rests, and inferred multi-note lyric spans. Each lyric
row names its measure or note ID, text, first-note duration and inferred span
duration for direct review. An unlyriced note is grouped with the preceding
lyric until a rest or a new lyric; a reviewer must check that inference. It
orders reference comparisons
by pulse difference and marks missing word/stress annotation or missing
melisma representation as review prompts. It cannot infer word stress from
MusicXML lyric tags, prove felt groove similarity, or convert a note-length
distribution into a corrected phrase. A phone-derived draft duration is not
the same kind of observation as an engraved selected-score duration.

`word_timing_candidates` groups MusicXML `single/begin/middle/end` syllabic
tags into possible words and groups adjacent JSON notes with the same
`source_word_id`. It retains each first-note and full-span duration in pulses,
the total word span, locations, and repeated-word medians. These are
**unreviewed notation candidates**: lyric spelling, punctuation, elision,
verse choice, stress and sung timing need human review. A malformed or
incomplete syllabic sequence is omitted instead of guessed. Compare a common
word's instances within a source before comparing sources with different
styles, tempos or languages.

A project can attach a cache-pinned
[reviewed word/stress sidecar](../schemas/rhythm-word-annotations-v1.schema.json)
to each score. The command requires exact score-hash binding, a pinned review
record, and one annotation for every lyric row before it reports note-length
distributions by primary, secondary, and unstressed syllables. The
`owner-reviewed` flag is a project claim; PERFORM verifies bytes and coverage
but does not impersonate the reviewer. The CAIMITOS pilot has no such sidecars,
so it does not report a learned stress rule.

The first CAIMITOS pilot has only two selected reference songs, so the report
marks held-out evaluation unavailable. A later iteration needs reviewed word
and stress IDs, more owner-selected songs, and a held-out evaluation of whether
prompts identify known defects without damaging expressive phrasing. This
command makes no score, singer, lyric, or release decision.
