# Running Your First PROSE Panel Review: A Step-by-Step Guide

---

## Before You Begin

You have already done the following:
- Read `CLAUDE.md` and `scoring/RUBRIC.md`
- Run `prose-review` to produce `assignment.md` and `text-description.md` for your text
- Selected your 3 personas and 2 lenses

You have not yet run `prose-panel`. This guide takes you from that exact point to a complete, valid panel review: 5 reviewer files and a `SUMMARY.md`.

Do not proceed past any step until you have completed it. Each step creates what the next step requires.

---

## Step 0: Confirm Your Prerequisites

Open `assignment.md` and locate the following:

- The text's form (e.g., short-story, political-essay, technical-writing)
- The organization mode named in the brief, or name it yourself using the Step 0 table in `scoring/RUBRIC.md`
- Your 5-person panel: 3 personas (with percentage weights) and 2 lenses (with percentage weights)
- The expected score range

If any of these are missing, complete `prose-review` before continuing.

---

## Step 1: Name the Organization Mode

Before writing any reviewer file, state the organization mode for your text.

Open `scoring/RUBRIC.md` and read the Step 0 table. Identify which mode your text uses. If the text uses two modes simultaneously, identify the primary mode and note the secondary.

Write the mode at the top of a scratch document or hold it in mind. You will include it in every reviewer file.

You cannot write reviewer files without the mode. Every PROSE reviewer states Step 0 before scoring Organization.

---

## Step 2: Write the Five Reviewer Files

Write one file per reviewer: `panel-[slug].md` where slug is the reviewer's identifier (e.g., `panel-hemingway.md`, `panel-copy-editor.md`).

Each file follows this structure:

**Header:**
```
# Panel Review — [Reviewer Name] ([weight]%)
## Work [number]: [title] — [form]
```

**Organization Mode (Step 0):**
State the mode. For primary reviewers, add 2–4 sentences explaining why this mode is correct for this text and what success looks like in it.

**Score Table:**
```
| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose   |       | 15  |
| Reader    |       | 15  |
| Organization |    | 25  |
| Style     |       | 25  |
| Economy   |       | 20  |
| **Total** |       | **100** |
```

**Dimension Sections (one per dimension):**
For each dimension, write a headed section (`## Purpose — X/15`, etc.) containing:
- The reviewer's criterion for this dimension (what they look for)
- Their assessment of the text against that criterion
- Specific evidence from the text (quotation or detail)
- Justification for points withheld (if any)

**Order the dimensions in your panel's scoring order.** Lead with the dimension the reviewer weights most heavily.

**Apply the reviewer's voice.** Each persona has a characteristic focus: Hemingway on Economy and the iceberg; Woolf on interiority and Style; DFW on self-awareness and Reader; Feynman on whether the reader can actually do the task; Zinsser on clutter. Lenses are impersonal: the Copy Editor names specific errors; the First Reader reports the reading experience; the Developmental Editor assesses architecture.

**Note innovations.** If the text does something the rubric has no vocabulary for, note it at the end of the reviewer's file. Format: `[Reviewer] observes: [technique name] — [dimension] — [implication]`. These become candidates for INNOVATIONS.md.

---

## Step 3: Score the Lenses

Lens files follow the same structure as persona files. The difference is voice: lenses are impersonal and systematic rather than voice-driven.

**Copy Editor:** Work through the text sentence by sentence. Report every grammatical error, punctuation violation, consistency issue, and usage confusion in sequence. If the text is clean, say so. Format: `Paragraph [N], sentence [N]: [issue].`

**Developmental Editor:** Assess architecture. Is the opening doing necessary work? Is the middle doing real work or filling space? Does the structure match the form's grammar? Recommend structural changes where needed.

**First Reader:** Report the reading experience chronologically. When did you follow? When did you lose the thread? What did you take away? What questions were left open — productively or not?

**Subject Expert:** Assess factual accuracy, terminology, and field conventions. For PROSE project texts, the subject expert is the PROSE project itself: does the text meet PROSE's own standards? Would a new practitioner following this text produce a valid result?

**Rhetorician:** Assess the argumentative and persuasive structure. What appeals does the text use (ethos, logos, pathos)? Are they appropriate to the form? Is the argument logically sound?

---

## Step 4: Write the SUMMARY

Create `SUMMARY.md`. Structure:

**Panel Scores table:** One row per reviewer showing their raw scores across all five dimensions and their weighted contribution. Final row: Panel Total (sum of weighted contributions).

**Dimension Aggregates:** The weighted aggregate for each dimension across the panel. These are your final scores per dimension.

**Organization Mode:** Restate the mode. Add 2–4 sentences on how the text executed that mode.

**Key Findings:** 3–5 numbered findings. A finding is a substantive observation about the text that is not captured by the score alone. Good findings include:
- What the text does that the rubric rewards (and why)
- What the text does that the rubric has no vocabulary for (candidate innovation)
- What the text does not do that the form requires
- Specific tension between two reviewers on the same dimension

**Score vs. Expected Range:** State the expected range (from `assignment.md`) and the actual score. If outside the range, explain the discrepancy.

**Panel Tensions:** Name specific disagreements between reviewers. Format: `[Reviewer A] vs. [Reviewer B] ([dimension]): [reason for disagreement].`

**Innovations Logged:** List any innovations identified in reviewer files. Format: `**#[number]**: [technique name] — [dimension] — [source reviewer]`.

**Project Notes:** 2–3 sentences on what this text contributes to the project — new form, cluster confirmation, score pattern, or revision note.

---

## Step 5: Check for Innovations and Cluster Implications

Before finalizing, review the innovations you've noted across reviewer files.

For each innovation, ask:
- Has this technique appeared in a prior text? Check `scoring/INNOVATIONS.md`.
- If yes in one prior text: note the second identification. A technique identified in 2+ texts by 2+ reviewers is a cluster candidate.
- If yes in 2+ prior texts: name the cluster and assess whether it meets the ratification threshold (2+ innovations, 2+ texts).

Update your SUMMARY innovations log with the correct innovation numbers. These numbers continue from the last entry in `scoring/INNOVATIONS.md` — check the file before numbering.

If the panel identifies a cluster at or near ratification threshold, note it in the SUMMARY Project Notes.

---

## Completion Checklist

Before marking the work complete, confirm:

- [ ] Five reviewer files exist (`panel-[slug].md` for each persona and lens)
- [ ] Every reviewer file includes Step 0 (organization mode)
- [ ] Every reviewer file includes the score table
- [ ] Every reviewer file includes one section per dimension with evidence
- [ ] `SUMMARY.md` exists and includes: panel scores table, dimension aggregates, organization mode, key findings, score vs. expected range, panel tensions, innovations logged, project notes
- [ ] Innovation numbers are consecutive with the last entry in `scoring/INNOVATIONS.md`
- [ ] No reviewer file is missing a dimension section

A valid panel review passes all seven checks.
