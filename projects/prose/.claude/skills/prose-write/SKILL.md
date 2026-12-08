# Skill: prose-write

**Pipeline position:** Stage 2 — after assignment and form are established  
**Rubric version:** v1.0 — PROSE  
**Produces:** `texts/NNNN-slug/draft.md`

---

## Purpose

Generate original writing in response to the assignment brief. This skill is for texts that do not exist yet — original pieces to be written, not canonical works to be imported. The draft follows the assignment's form, subject, audience, and purpose. It applies the form's documented grammar. It is written to be paneled.

A draft produced by this skill is not the final piece. It is the object of critique. It should be written to a quality that can be seriously evaluated, not as a sketch.

## Preconditions

- `texts/NNNN-slug/assignment.md` exists and is complete
- `forms/<slug>.md` exists for the form specified in the assignment (or is created concurrently)
- `scoring/RUBRIC.md` is the current rubric version

## Procedure

1. **Read the assignment.** Understand the subject, audience, form, core purpose, and constraints before writing.

2. **Read the form document.** The form document specifies the grammar the draft must work within. Note especially the forbidden moves — violations of form grammar are the most consequential errors.

3. **Declare target scores.** Before drafting, state the PROSE dimension scores the draft is designed to achieve. This is not a prediction; it is a declaration of intent that the panel will hold the draft against. Example: "Targeting P: 13, R: 12, O: 21, S: 20, E: 16 = 82." Unrealistic targets (P: 15, R: 15, O: 25, S: 25, E: 20 = 100 on a first draft) indicate the targets have not been seriously considered.

4. **Write the draft.** Apply the form's grammar. Serve the assignment's stated purpose. Meet the specified audience where they are. Honor the constraints. Do not write the piece you wish you were writing — write the piece the assignment specifies.

5. **Write a drafting note.** After the draft, a brief note (100-200 words) naming:
   - The primary structural choice made (why this organization, this opening, this close)
   - The primary stylistic choice made (why this voice, this register, this sentence length)
   - What the draft is most vulnerable to in panel review

6. **Save to `texts/NNNN-slug/draft.md`.**

## Output Format

```markdown
---
text: NNNN-slug
stage: draft
form: form-slug
author: human (or persona-slug)
rubric_version: v1.0
created: YYYY-MM-DD
updated: YYYY-MM-DD
sources: []
target_scores:
  purpose: N
  reader: N
  organization: N
  style: N
  economy: N
  total: N
---

# [Title]

[Draft text]

---

## Drafting Note

[Primary structural choice. Primary stylistic choice. Primary vulnerability.]
```

## Example Invocation

`/prose-write 0001-orwell-rules` — drafts the text for assignment 0001, applying the relevant form grammar, targeting declared scores.
