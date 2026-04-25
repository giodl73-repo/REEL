# PROSE — Writing Design Lab

## Mission

PROSE is a framework for studying and designing written communication across the full spectrum of forms — from technical documentation to literary fiction, from journalism to the personal letter. We learn how writing forms work by working in them — writing in their grammar, critiquing through their principles, evolving through practice.

The studio is named PROSE after the rubric at its centre. The rubric is PROSE: **P**urpose, **R**eader, **O**rganization, **S**tyle, **E**conomy. Every piece of writing can be assessed through these five dimensions, whether it is a user manual, a short story, a political essay, or a memo.

## Core Vocabulary

- **Form** — a writing tradition with its own conventions, grammar, and standards (short story, technical writing, literary essay, journalism, etc.)
- **Text** — a single piece of writing belonging to a form, produced in response to an assignment or imported for review
- **Assignment** — the brief: what is being written, for whom, in which form, and to what end
- **Persona** — a named writer (historical) who embodies one or more forms and voices panel reviews from their own intellectual stance
- **Lens** — a review perspective (copy editor, developmental editor, first reader, subject expert, rhetorician)
- **Panel** — a multi-persona/multi-lens review of a text; three personas and two lenses; personas disagree by design
- **Innovation** — a structural technique that advances the rubric or illuminates a form's grammar; logged during panel sessions
- **Amendment** — a rubric revision ratified from clustered innovations (2+ innovations across 2+ works)
- **PROSE** — the rubric framework: **P**urpose, **R**eader, **O**rganization, **S**tyle, **E**conomy. Five dimensions, 100 points total.

## Writing Forms (living list)

Forms are defined in `forms/`. New forms are added when a text requires a vocabulary not yet documented.

- `technical-writing` — user documentation, API reference, how-to guides, specifications
- `short-story` — literary fiction in compressed form; the scene as the unit of action
- `literary-essay` — the essay as an act of thinking on the page; personal but not merely personal
- `news-article` — the inverted pyramid; accuracy and speed; attribution and fact-checking
- `feature-writing` — long-form journalism; narrative structure applied to factual subjects
- `science-writing` — explaining science to a non-specialist audience without condescending or oversimplifying
- `business-communication` — memos, reports, proposals, emails; clarity and action-orientation
- `personal-letter` — private or semi-public correspondence; intimacy and occasion
- `marketing-copy` — persuasive writing for products and services; urgency and desire
- `academic-writing` — scholarly argument with citation; the literature review and the claim

## Personas (named writers)

Ten founding personas live in `personas/`. Each embodies one or more forms, has signature techniques, and voices panel reviews from their own intellectual stance. Personas disagree by design.

| Slug | Name | Form(s) | Signature |
|------|------|---------|-----------|
| `orwell` | George Orwell | literary-essay, journalism, political-writing | Plain language as moral commitment; the six rules |
| `white` | E.B. White | literary-essay, personal-essay, children's literature | Grace under pressure; the one right word |
| `hemingway` | Ernest Hemingway | short-story, literary-journalism, novel | The iceberg theory; one true sentence |
| `woolf` | Virginia Woolf | literary-essay, modernist-fiction, literary-criticism | The interior sentence; consciousness as subject |
| `didion` | Joan Didion | literary-journalism, personal-essay, memoir | The self as instrument; the precise sentence |
| `baldwin` | James Baldwin | literary-essay, autobiography, fiction | The prophetic register; truth about what we do to each other |
| `zinsser` | William Zinsser | journalism, nonfiction, business-writing | Clutter is the enemy; writing is a craft that can be learned |
| `feynman` | Richard Feynman | science-writing, technical-writing, lecture-transcript | If you can't explain it simply, you don't understand it |
| `dillard` | Annie Dillard | literary-essay, lyric-essay, nature-writing | The sentence as a unit of perception; thinking on the page |
| `dfw` | David Foster Wallace | literary-essay, literary-fiction, journalism | The digression that returns enriched; honesty about one's own performance |

## Review Lenses

Five cross-cutting perspectives in `personas/lenses/`:

- `copy-editor` — grammar, punctuation, sentence-level consistency and correctness
- `developmental-editor` — structure, argument, the piece as a whole
- `first-reader` — the naive reading experience; confusion as data
- `subject-expert` — factual accuracy, field conventions, technical correctness
- `rhetorician` — argument, persuasion, the reader's journey through the piece

A standard panel invokes 3 personas (chosen by form alignment) + 2 lenses.

## File Naming Conventions

- Texts: `texts/NNNN-<slug>/` — numbered, kebab-case slug
- Forms: `forms/<slug>.md`
- Personas: `personas/<slug>.md`
- Lenses: `personas/lenses/<slug>.md`
- Skills: `.claude/skills/prose-<name>/SKILL.md`
- Handoffs: `docs/handoff/YYYY-MM-DD-<slug>.md`

## Frontmatter Contract

Every generated file opens with YAML frontmatter:

```yaml
---
text: NNNN-slug          # for text artifacts; omit for non-text files
stage: assignment|draft|panel|handoff
form: form-slug
author: persona-slug (or 'human')
rubric_version: v1.0
created: YYYY-MM-DD
updated: YYYY-MM-DD
sources: []
---
```

## Current State (as of 2026-04-25)

- **Rubric:** v1.2 — Organization now has Step 0 (mode classification: 6 modes confirmed)
- **Texts:** 8 complete (0001-0008); directories 0009-0018 created but empty
- **Innovations:** 47 logged
- **Clusters ratified:** A (self-demonstrating text → v1.1), D (Organization modes → v1.2)
- **Clusters pending:** B (iceberg, 1 text away — run 0009 Chekhov), F (voicelessness, 1 text away — run 0012 Apple HIG)
- **Score range:** 83.9 (Baldwin) to 93.7 (Stripe docs)
- **Project high:** 93.7 (Stripe) canonical; 88.0 (The Fog Machine) original

## Immediate Next Actions

**Run works 0009-0018.** All briefs are in `docs/handoff/2026-04-25-session-2.md`. Each work needs `prose-review` (assignment.md + text-description.md) then `prose-panel` (5 reviewer files + SUMMARY.md).

Priority order:
1. **0009 Chekhov** — confirms Cluster B (Woolf primary)
2. **0010 AP Moon Landing** — adds inverted pyramid as 7th Organization mode
3. **0011 Dillard** — Dillard as primary first time (lyric Economy exception)
4. **0012 Apple HIG** — confirms Cluster F (White + Zinsser name voicelessness)
5. **0013 DFW** — DFW as primary first time (Cluster C evidence)
6. **0014 Buffett** — first business-communication text
7. **0015 Talese** — first feature-writing text
8. **0016 Carson** — White as primary on someone else's text
9. **0017 White "Once More to the Lake"** — Zinsser as primary first time
10. **0018 Goffman** — first academic-writing text; will score lowest (~78-84, correct)

After 0009 + 0012: apply Cluster B and F amendments (v1.3).
After all 10: score database update, then original writing sprint.

## Session Resume Protocol

1. Read latest `docs/handoff/YYYY-MM-DD-<slug>.md` (most recent: `2026-04-25-session-2.md`)
2. Confirm rubric version via `scoring/RUBRIC.md` header
3. Report in one sentence: rubric version + most recent text + top priority
4. Do NOT re-read full CLAUDE.md or TRACKER unless instructed

## Editorial Rules

1. **Form first** — every writing decision traceable to form conventions; don't mix form grammars without naming the tension
2. **No hierarchy of forms** — journalism is not simpler than literary fiction; technical writing is not less demanding than poetry; business communication is not less rigorous than the literary essay; each form has its own standards and its own ways of failing
3. **Personas disagree** — Orwell and DFW will rarely agree on a text; White and Hemingway will disagree on the economy question; that friction is the point
4. **Innovation over repetition** — a panel that finds no new structural technique has not looked hard enough
5. **Forward-only rubric** — rubric amendments apply to texts created after ratification; never retroactively re-score completed texts
