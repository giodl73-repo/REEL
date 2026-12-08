# Skill: prose-brief

**Pipeline position:** Stage 1 — before writing  
**Rubric version:** v1.0 — PROSE  
**Produces:** `texts/NNNN-slug/assignment.md`

---

## Purpose

Define a writing assignment clearly enough that drafting can begin. A brief names the subject, the intended audience, the form, the core purpose, the constraints, and the open questions. A well-formed brief is the contract between intent and execution — it prevents the piece from drifting away from its reason for existing.

The brief is also a diagnostic: if you cannot state the purpose in one sentence, the piece is not ready to be written.

## Preconditions

- Writer has a subject, topic, or prompt in mind
- A form has been identified or will be selected during briefing

## Procedure

1. **Assign a text number and slug.** Count existing `texts/` directories; next number is N+1. Slug is 2-4 words from the subject, kebab-case. Create `texts/NNNN-slug/`.

2. **Draft the assignment** with these sections:

   ### Subject
   What is this piece about? State the subject precisely. Not a topic — a subject: the specific angle, claim, story, or question this piece will address. "Climate change" is a topic. "Why the 1970s clean air legislation succeeded where subsequent environmental policy failed" is a subject.

   ### Audience
   Who is reading this? What do they bring — their background, assumed knowledge, relationship to the subject? In what context will they encounter this piece (magazine, technical documentation, literary journal, internal memo, personal correspondence)?

   ### Form
   Which writing form applies? Consult `forms/` for documented form grammars. If the form is new to the project, note that a form document will be needed. If multiple forms are candidates, name them and state which is primary.

   ### Core Purpose
   State in one sentence what this piece must accomplish. Not what it will discuss — what it must do. "Convince a skeptical reader that X." "Explain Y to someone who has never encountered it." "Document Z accurately enough that a practitioner can execute the procedure." If you cannot write this sentence, the brief is not complete.

   ### Constraints
   - Length: word count range, page count, time to read
   - Register: formal/informal, technical/accessible, personal/impersonal
   - Deadline context: is this a one-draft piece or does it have revision cycles?
   - What must be included? What is explicitly out of scope?
   - Any publication or format requirements

   ### Open Questions
   List anything that needs resolution before writing can proceed. An unresolved question about the subject, the audience, or the purpose will become a problem in the draft. Better to surface it here.

3. **Write frontmatter** and save to `texts/NNNN-slug/assignment.md`.

## Output Format

```markdown
---
text: NNNN-slug
stage: assignment
form: form-slug
author: human (or persona-slug if AI-generated)
rubric_version: v1.0
created: YYYY-MM-DD
updated: YYYY-MM-DD
sources: []
---

# Assignment: [Title]

## Subject
...

## Audience
...

## Form
...

## Core Purpose
...

## Constraints
...

## Open Questions
...
```

## Example Invocation

`/prose-brief` — prompts for subject, audience, form; produces assignment.md in the next numbered text directory.
