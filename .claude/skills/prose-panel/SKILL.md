# Skill: prose-panel

**Pipeline position:** Stage 3 — after draft or canonical import setup  
**Rubric version:** v1.0 — PROSE  
**Produces:** `texts/NNNN-slug/panel/<persona>.md` and `texts/NNNN-slug/panel/SUMMARY.md`

---

## Purpose

Run a multi-voice panel review of a text. Three personas (chosen by form alignment) and two lenses each review the work against the PROSE rubric, disagreeing by design. The SUMMARY aggregates scores, surfaces tensions, logs innovations, and determines gate status.

Personas disagree by design. A panel that reaches easy consensus has not found the interesting problems. The tension between Orwell's focus on economy and DFW's tolerance for maximalist complexity is not a problem to be resolved; it is information about the text.

## Preconditions

- `texts/NNNN-slug/draft.md` exists (or `text-description.md` for canonical imports)
- `texts/NNNN-slug/assignment.md` exists
- `scoring/RUBRIC.md` is the current rubric version
- Personas are defined in `personas/`

## Procedure

1. **Select reviewers.** Choose 3 personas from `personas/` based on form alignment:
   - Primary: the persona most identified with the work's form (e.g., Hemingway for short story, Zinsser for journalism)
   - Secondary: a persona from an adjacent or contrasting form (productive friction)
   - Tertiary: a third persona chosen for a dimension the first two may neglect

   Select 2 lenses from `personas/lenses/` based on the assignment's concerns:
   - Default pairing for literary forms: `developmental-editor` + `first-reader`
   - Default pairing for technical/journalistic forms: `subject-expert` + `rhetorician`
   - Default pairing for any form where correctness is paramount: `copy-editor` + `subject-expert`

2. **Run each persona review.** For each persona:
   - Read their definition in `personas/<slug>.md`, especially their preferred axes and voice
   - Score the text on all 5 PROSE dimensions
   - Write the review in the persona's voice: specific, grounded in the text, referring to named elements, passages, or sentences
   - Identify 1-2 structural innovations — techniques the text deploys or problems the rubric doesn't yet name
   - Save to `texts/NNNN-slug/panel/<persona>.md`

3. **Run each lens review.** Same procedure, voiced from the lens perspective. Save to `texts/NNNN-slug/panel/<lens>.md`.

4. **Write the SUMMARY:**
   - Score table: each reviewer's scores by dimension + total
   - Weighted aggregate (primary persona: 30%, secondary: 25%, tertiary: 20%, lens 1: 15%, lens 2: 10%)
   - Key agreements: where do reviewers converge?
   - Key tensions: where do they most sharply disagree? what does that tension illuminate?
   - Innovations flagged: list any structural innovations named in reviews
   - Gate status: PASS (≥ 60), ADVISORY (50-59), FAIL (< 50)
   - Recommendations: 3-5 specific actionable revisions if ADVISORY or FAIL

   Save to `texts/NNNN-slug/panel/SUMMARY.md`.

## Available Personas

| Slug | Best for |
|------|----------|
| `orwell` | literary-essay, political-writing, journalism |
| `white` | literary-essay, personal-essay |
| `hemingway` | short-story, literary-journalism |
| `woolf` | literary-essay, modernist-fiction |
| `didion` | literary-journalism, personal-essay, memoir |
| `baldwin` | literary-essay, autobiography |
| `zinsser` | journalism, nonfiction, business-writing |
| `feynman` | science-writing, technical-writing |
| `dillard` | literary-essay, lyric-essay, nature-writing |
| `dfw` | literary-essay, literary-fiction |

## Available Lenses

| Slug | Best for |
|------|----------|
| `copy-editor` | sentence-level correctness; any form |
| `developmental-editor` | structure and argument; any form |
| `first-reader` | accessibility; general-audience forms |
| `subject-expert` | factual accuracy; technical, science, journalism |
| `rhetorician` | argument and persuasion; essay, journalism, business |

## Persona Review Format

```markdown
---
text: NNNN-slug
stage: panel
reviewer: persona-slug
rubric_version: v1.0
created: YYYY-MM-DD
---

# [Persona Name] — Panel Review

## Scores

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | | 15 |
| Reader | | 15 |
| Organization | | 25 |
| Style | | 25 |
| Economy | | 20 |
| **Total** | | **100** |

## Review

[Voiced review in the persona's register. Specific. Grounded in the text. References named elements, passages, or sentences. Does not hedge or generalize — says the thing the persona would say.]

## Innovations Flagged

[Any structural techniques this text deploys, or rubric gaps this text exposes, that the current rubric does not yet name.]
```

## SUMMARY Format

```markdown
---
text: NNNN-slug
stage: panel-summary
rubric_version: v1.0
created: YYYY-MM-DD
---

# Panel Summary: [Title]

## Score Table

| Reviewer | Purpose /15 | Reader /15 | Organization /25 | Style /25 | Economy /20 | Total /100 |
|----------|------------|------------|-----------------|-----------|------------|-----------|
| [Primary persona] | | | | | | |
| [Secondary persona] | | | | | | |
| [Tertiary persona] | | | | | | |
| [Lens 1] | | | | | | |
| [Lens 2] | | | | | | |
| **Weighted aggregate** | | | | | | **XX.X** |

Weights: primary 30% · secondary 25% · tertiary 20% · lens 1 15% · lens 2 10%

## Gate

**[PASS / ADVISORY / FAIL]** — [aggregate score]

## Key Agreements

[Where reviewers converge and why that convergence is meaningful]

## Key Tensions

[Where reviewers most sharply disagree, and what that disagreement illuminates about the text]

## Innovations Flagged

[Structural techniques or rubric gaps named across the reviews]

## Recommendations

[3-5 specific actionable revisions — only if ADVISORY or FAIL]
```

## Example Invocation

`/prose-panel 0001-orwell-rules` — runs full panel (3 personas + 2 lenses) on text 0001, produces panel/ directory and SUMMARY.
