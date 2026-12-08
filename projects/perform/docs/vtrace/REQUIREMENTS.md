# PERFORM requirements — foundation scope

Requirements remain proposed until specification review. The code partially
implements REQ-001 through REQ-005; no real-song corrected score or new
singing-performance validation has occurred.
`PRODUCT_PLAN.md` is the product plan; this file tracks testable obligations.

| ID | Requirement | Parent need | Priority | Owner | Verification | Status |
|---|---|---|---|---|---|---|
| REQ-001 | Import keeps source audio and notation immutable while edits create a distinct performance-score version with stable event and occurrence IDs. | Composer | must | Document core | Synthetic edit/immutability test | proposed |
| REQ-002 | The passage view identifies wrong note, short syllable, repeated text, and singer-lane change with evidence and uncertainty on one clock. | Composer | must | Validator/editor | Seeded fixture and UI inspection | proposed |
| REQ-003 | A real-voice synthesis job is rejected unless the exact model, speaker, use, and processing mode have recorded permission. | Project owner | must | Engine host | Positive/negative job validation | proposed |
| REQ-004 | Dry and mixed outputs identify source, score, underlay, backing, model, settings, and output bytes by stable IDs and hashes. | Project owner | must | Render pipeline | Receipt fixture and re-resolve check | proposed |
| REQ-005 | A musician can edit Spanish and English syllable timing and listen to dry and same-backing mixed takes before selecting either. | Vocal producer | must | Editor/render | Hands-on passage scenario | proposed |
| REQ-006 | A common-word timing prompt preserves exact source-event clocks, one vote per reference song, and the distinct timing method of each source. | Composer | should | Score evidence | Synthetic clock/tamper fixture and private cross-song comparison | partial |

No requirement is marked implemented or validated by the present documentation.
