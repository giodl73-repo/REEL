# PROSE Pipeline

```
ASSIGNMENT → [FORM] → DRAFT → PANEL → [INNOVATION] → [AMENDMENT] → HANDOFF
     ↑                                     |
     └──── revise assignment or draft ─────┘
           (if gate ADVISORY or FAIL)
```

## Stages

| Stage | Skill | Output | Gate |
|-------|-------|--------|------|
| 1. Assignment | `prose-brief` | `texts/NNNN-slug/assignment.md` | Core purpose stated in one sentence? |
| 1b. Form | `prose-form` | `forms/<slug>.md` | Form grammar documented? |
| 2. Draft | `prose-write` | `texts/NNNN-slug/draft.md` | Draft matches assignment? |
| 2b. Canonical Import | `prose-review` | `texts/NNNN-slug/assignment.md` + `text-description.md` | Text described accurately? |
| 3. Panel | `prose-panel` | `texts/NNNN-slug/panel/` | Score ≥ 60? |
| 3b. Innovation | `prose-innovation` | entries in `scoring/INNOVATIONS.md` | Cluster formed? |
| 3c. Amendment | `prose-amendment` | updated `scoring/RUBRIC.md` | 2+ texts, 2+ innovations? |
| 4. Handoff | `prose-handoff` | `docs/handoff/YYYY-MM-DD-*.md` | Always |

## Gate Thresholds

- **PASS**: aggregate score ≥ 60 — text is complete
- **ADVISORY**: 50–59 — text is provisionally complete with identified weaknesses; writer may proceed or revise
- **FAIL**: < 50 — text requires revision before archiving

The advisory threshold is not a failure. An advisory score on a canonical import means the rubric has found something important to say about a significant work; the work does not need revision, but the finding is recorded. An advisory score on an original draft means the draft needs structural attention before it can be considered complete.

## Revision Loop

If gate ADVISORY or FAIL on an original draft:
1. Read panel SUMMARY for specific recommendations
2. Revise `draft.md` (or `assignment.md` if the problem is upstream of the draft)
3. Run panel again (increment review round: R1, R2, ...)
4. Gate applies to the revised draft; prior round is archived

## Two-Track Entry

The pipeline has two entry points:

**Track A — Original Writing**: `prose-brief` → `prose-form` (if needed) → `prose-write` → `prose-panel`

**Track B — Canonical Import**: `prose-review` → `prose-panel`

Both tracks converge at the panel. Both tracks log innovations. Both tracks contribute to cluster formation and rubric amendment.

## Form Documentation

Form documentation is required before writing in a new form, but not before reviewing a canonical import in that form. When reviewing a canonical import, the form document may be written concurrently with the panel — the review itself contributes to understanding the form's grammar.

## Innovation and Amendment

Innovations are logged after every panel. Clusters are checked after every innovation batch. Amendments are ratified immediately when a cluster is confirmed — they do not wait for end-of-session. The rubric version in the active text's frontmatter reflects the version at time of panel, not at time of writing.

## Handoff

Every session ends with a handoff. The handoff is not optional. Without a handoff, the next session cannot be resumed without re-reading the full project. The handoff is what makes forward-only work possible across many sessions.
