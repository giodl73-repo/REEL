# Skill: prose-review

**Pipeline position:** Stage 1 (alternate) — for canonical imports rather than original writing  
**Rubric version:** v1.0 — PROSE  
**Produces:** `texts/NNNN-slug/assignment.md` (as review brief) + `texts/NNNN-slug/text-description.md`

---

## Purpose

Set up a panel review of a famous existing text. For canonical texts — published works by historical writers, significant essays, foundational documents — the panel reviews the work as it exists rather than critiquing a draft. This skill produces the assignment brief (which describes the work and its original context) and a text description (which summarizes the work for reviewers).

Analogous to `degas-review` in ASPECT: the canonical import does not produce a new work; it subjects an existing work to the PROSE rubric.

## Preconditions

- A specific canonical text has been chosen (title, author, publication date, publication venue)
- The text is sufficiently well-known to be reviewable from the persona corpus (or a summary will be written)

## Procedure

1. **Assign a text number and slug.** Count existing `texts/` directories; next number is N+1. Slug is 2-4 words from the title/author, kebab-case. Create `texts/NNNN-slug/`.

2. **Write the review brief** (`assignment.md`). The review brief is the assignment document for the panel. It specifies:
   - **Text**: title, author, original publication year and venue
   - **Form**: which form this work belongs to
   - **Original Context**: what was the original occasion, audience, and purpose? What constraints was the writer working under?
   - **Review Focus**: what aspects of the work are most interesting to examine? (Optional — the panel will form its own view)
   - **Known Significance**: why does this work matter to the form's history?

3. **Write the text description** (`text-description.md`). A summary of the work sufficient for reviewers to apply the rubric. This is not a replacement for reading the text; it is a scaffold. Include:
   - A brief synopsis of the text's content and argument
   - The work's notable structural features (how it is organized, what kind of voice it uses)
   - Any widely noted strengths or weaknesses in the critical literature
   - Specific passages that will likely be cited in review (quoted or paraphrased)

4. **Save both files** to `texts/NNNN-slug/`.

## Output Format

### assignment.md

```markdown
---
text: NNNN-slug
stage: assignment
form: form-slug
author: [original author]
rubric_version: v1.0
created: YYYY-MM-DD
type: canonical-import
sources:
  - "[Title], [Author], [Year]"
---

# Review Brief: [Title] — [Author] ([Year])

## Text
...

## Form
...

## Original Context
...

## Review Focus
...

## Known Significance
...
```

### text-description.md

```markdown
---
text: NNNN-slug
stage: description
rubric_version: v1.0
created: YYYY-MM-DD
---

# Text Description: [Title]

## Synopsis
...

## Structural Features
...

## Critical Reception
...

## Notable Passages
...
```

## Example Invocation

`/prose-review "politics-and-the-english-language"` — sets up a canonical review of Orwell's 1946 essay; produces assignment.md and text-description.md in the next numbered text directory.
