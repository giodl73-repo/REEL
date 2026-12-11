# Skill: prose-form

**Pipeline position:** Stage 1b — after brief, before draft (when form is new or undocumented)  
**Rubric version:** v1.0 — PROSE  
**Produces:** `forms/<slug>.md`

---

## Purpose

Document a writing form's grammar — its conventions, standards, allowed moves, and forbidden moves — before attempting to write in it. A form document is not a definition; it is a working description of what writers in this tradition are doing when they are doing it well. Forms are defined by their best practitioners, not by their average ones.

Writing in a form without a documented grammar produces work that does not know whether it has succeeded. The form document creates the standard that the panel will apply.

## Preconditions

- A text is being written in a form not yet documented in `forms/`
- OR the assignment brief references a form whose grammar has not been established

## Procedure

1. **Name the form** with a slug (kebab-case, matches the `form:` field in frontmatter).

2. **Write the form document** with these sections:

   ### Origin and Claim
   What tradition does this form emerge from? Who are its founders or most important practitioners? What claim does the form make on the world — what is it uniquely equipped to do that other forms cannot? This section should not be a Wikipedia summary; it should characterize the form's distinctive intelligence.

   ### Conventions
   The grammar the form shares across its best practitioners:
   - **Structure**: how is a piece in this form organized? What is the standard architecture (if there is one), and what are the allowed variations?
   - **Register**: what is the appropriate register — formal, intimate, authoritative, exploratory? How does this form address its reader?
   - **Length**: what is the natural scale of this form? What does length do to it — what is the cost of writing short, the cost of writing long?
   - **Voice**: what kind of voice does this form expect or allow? First person, third person, impersonal? Can it sustain multiple voices?
   - **Evidence standards**: what counts as evidence in this form? Anecdote? Data? Quotation? Authority? First-hand experience?

   ### What Success Looks Like
   Describe a piece in this form that is working. What does the reader experience? What does the writer achieve? This is the target the panel will hold the text against.

   ### Canonical Exemplars
   3-5 specific works that represent the form at its best. These are the standard setters. Reviewers will refer to these when assessing form fidelity.

   ### Adjacent Forms
   What forms are related to this one, and what distinguishes them? Where is the line between this form and its neighbor? A piece might be doing something interesting at the boundary — or might have missed the form entirely.

   ### Forbidden Moves
   What violates this form's grammar? What moves would cause a practitioner to say "that is not a [short story / essay / technical document]"? These are the hard limits — not stylistic preferences but structural violations.

3. **Save to `forms/<slug>.md`.**

## Output Format

```markdown
---
slug: form-slug
rubric_version: v1.0
created: YYYY-MM-DD
---

# [Form Name]

## Origin and Claim
...

## Conventions

### Structure
...

### Register
...

### Length
...

### Voice
...

### Evidence Standards
...

## What Success Looks Like
...

## Canonical Exemplars
...

## Adjacent Forms
...

## Forbidden Moves
...
```

## Example Invocation

`/prose-form short-story` — documents the short story form's grammar in `forms/short-story.md`.
