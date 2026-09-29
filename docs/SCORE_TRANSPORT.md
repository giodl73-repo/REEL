# Score transport audit

`perform audit-score-transport JOB CACHE OUTPUT` converts an unmarked score's
quarter-beat syllable durations to seconds only when a separate, cache-bound
composer transport binding names the exact score and selected source audio.
The binding pins the quarter-note pulse, meter, reviewer, and source decision
documents with excerpts. Historic alternatives can be retained as explicit
evidence. A numeric tempo already engraved in MusicXML must agree with the
binding; a conflicting transport fails.

The report preserves every lyric event's score location, first-note and total
syllable span in beats and seconds. Threshold counts below 80, 120, 150, and
200 milliseconds are technical screens for underlay review. They do not tell
whether a singer is natural or whether a short note is musically wrong.

An optional `recording_set` pins a source-matched candidate acoustic clock. The
audit checks event count and lyric order, then reports each event's measured
duration beside its score span, the candidate clock's review flags, and the
count of discrepancies over 150 milliseconds. A discrepancy alone does not
identify which clock is wrong.
The summary also counts discrepancies whose recording event has no review flag,
so candidate timing uncertainty can be separated from stronger listening leads.
The clock set must bind the exact source recording and song. A timing ledger
may omit a redundant source-audio field, but any source-audio field it does
carry must match that binding.
The report preserves the timing ledger's exact schema, status and cache hash.
A clock labeled `recording-alignment-clock` may still draw its event durations
from a score-derived ledger; callers must inspect provenance before treating
unflagged differences as acoustic evidence or preparing an edit proposal.

The source MusicXML and composer decision files remain unchanged. This
contract does not assert that a named reviewer actually approved a supplied
record: the owning project must verify the human decision and scope before
using the binding. It selects transport only, never key, pitch, underlay,
singer, source take, or release.
