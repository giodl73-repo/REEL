# Score-share campaign

`perform summarize-score-share-campaign JOB CACHE OUTPUT` checks a project-owned
song inventory against cached numerical share reports and unresolved review
evidence. The job declares `perform.score-share-campaign-job.v1`, a campaign ID,
an inventory asset, an expected count, and one entry per inventory song. Each
entry pins the selected source audio and either a share job/report pair with
`state: numerical` or an evidence asset and reason with
`state: needs-human-review`.

The command verifies exact hashes and bytes, selected-source identity, unique
song IDs, report/job binding, score-source binding, and numerical row counts.
It writes a source-bound coverage report, the strongest numerical listening
prompts, and common words grouped by spelling, syllable count, and stress
position. The common-word statistic is a median of each song's median, so
repeated words in one song do not dominate it.

`prompt_evidence_counts` distinguishes prompts with no retained second clock
from prompts that survive or disappear under a second clock, and carries the
alternate join-quality status. The ranked list includes score locations and
that evidence class for each prompt.

Timing methods and candidate word joins may differ across songs. These
statistics direct human listening; they do not infer a corrected score,
approve a source take, or establish natural singing.
