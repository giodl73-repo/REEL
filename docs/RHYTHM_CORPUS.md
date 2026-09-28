# Rhythm corpus analysis

`cargo run --locked -- analyze-rhythm-corpus JOB CACHE OUTPUT` reads a
[versioned job](../schemas/rhythm-corpus-job-v1.schema.json), verifies every
referenced score and selection receipt against the local SHA-256 cache, and
writes a read-only report. The command refuses to overwrite an output and
ingests its report into the cache. The owning project keeps its private job,
score, receipt, and output; PERFORM stores only product code.

One source is the **target** and at least one is a **reference**. A reference
must be declared `owner-selected` with a pinned selection receipt. This is a
project claim backed by exact bytes, not PERFORM's independent approval of the
selection. A target can remain an `unselected-draft`. The report keeps the
selection state and exact score/receipt locators visible.

The first parser accepts one monophonic MusicXML vocal part with fixed meter,
divisions, and tempo, or a timed PERFORM performance-score JSON. It rejects
meter or tempo changes and unsupported meter/pulse pairs instead of guessing.
MusicXML tempo and meter are checked against the job. JSON score tempo and
meter are declared by the project because that format lacks those fields.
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
