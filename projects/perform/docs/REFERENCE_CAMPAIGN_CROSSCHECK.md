# Reference campaign crosscheck

`perform crosscheck-reference-campaign JOB CACHE OUTPUT` joins a cache-bound
source campaign with project-owned external word-clock comparison reports.
The job uses `perform.reference-campaign-crosscheck-job.v1`, with a pinned
`campaign_job` and one `external_entries` item per numerical song. Each item
has a song ID, external comparison job and report assets.

The command verifies the entire score-share campaign, every external report's
job hash, all referenced word sets, the exact selected target audio, target
timing method, and each word's ID, spelling, syllable count and stress index.
It compares the external report's target share with the current source-bound
score report's recording share. A difference over 0.002 is labeled
`different-target-clock`; those words are excluded from the joint listening
lead list. The 0.002 tolerance accounts for numerical representation and is
not a musical equivalence threshold.

The retained public scores have no matched recordings. Their beat shares and
project recording shares use different timing methods. A same-share word only
shows that two project analyses used the same target clock; it does not
independently confirm the singer's phrasing or prescribe a score edit.
The output identifies which references are public notation and flags any
reference song whose performed form remains unresolved in the campaign.
