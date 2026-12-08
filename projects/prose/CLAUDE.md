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

- **Rubric:** v1.8 — 8 versions, 18 amendments ratified. Clusters A (7 variants), B, D, F, H, I, J, K, L, M, N, O, P all ratified. Fictional demonstratio (A 7th variant) and pyramid-base-as-emotional-keystone confirmed.
- **Texts:** 48 complete (score range 47.6–96.9). 11 forms documented. 47 PASS, 1 ADVISORY.
- **Score range:** 47.6 (0042 generic abstract — first quality ADVISORY in project) to 96.9 (0039 PROSE Panel Guide)
- **Innovations:** 155 logged
- **Clusters ratified:** A (v1.1, 7 variants), B (v1.3), D (v1.2), F (v1.3), H (v1.3), I (v1.4), J (v1.4), K (v1.5), L (v1.5), M (v1.5), N (v1.6), O (v1.7), P (v1.7)
- **Active forming clusters:** R (hybrid stable/dynamic pyramid — nascent, 1 text: 0040 D-Day), S (fictional demonstratio — nascent, 1 text 3 reviewers: 0041 Borges Funes)
- **Form ceilings:** technical-writing 96.9, literary-fiction 94.3, marketing-copy 93.4, lyric-essay 92.7, feature-writing 92.6, political-essay 91.1, short-story 90.3, personal-essay 89.8, personal-letter 89.8, news-article 89.9 (dynamic)/89.0 (stable), science-writing 88.6, literary-essay 83.9 (one text), academic-writing 81.2 (advisory floor 47.6)

## Immediate Next Actions

1. **Confirm Cluster R** — second hybrid pyramid text needed. Candidate: original breaking-news piece with stable lead + dynamic body, or historical wire (VE Day). Three independent Innovation 146 identifications required for ratification.
2. **Confirm Cluster S** — second fictional demonstratio text needed. Candidate: Kafka "The Metamorphosis" opening chapter (0049). Panel should include DFW (30%), Woolf (25%), Rhetorician (20%), Baldwin (15%), first-reader (10%).
3. **Push literary-fiction past 94.3** — second original novel opening with explicit formal-content alignment from first sentence; target 95.0–95.5. Design: interiority-first (Woolf mode), reason-to-continue by paragraph 3.

After Cluster R or S confirmation: draft v1.9 amendment language. After second original novel opening: update literary-fiction ceiling.

## Session Resume Protocol

1. Read latest `docs/handoff/YYYY-MM-DD-<slug>.md` (most recent: `2026-04-25-session-3.md`)
2. Confirm rubric version via `scoring/RUBRIC.md` header
3. Report in one sentence: rubric version + most recent text + top priority
4. Do NOT re-read full CLAUDE.md or TRACKER unless instructed

## Editorial Rules

1. **Form first** — every writing decision traceable to form conventions; don't mix form grammars without naming the tension
2. **No hierarchy of forms** — journalism is not simpler than literary fiction; technical writing is not less demanding than poetry; business communication is not less rigorous than the literary essay; each form has its own standards and its own ways of failing
3. **Personas disagree** — Orwell and DFW will rarely agree on a text; White and Hemingway will disagree on the economy question; that friction is the point
4. **Innovation over repetition** — a panel that finds no new structural technique has not looked hard enough
5. **Forward-only rubric** — rubric amendments apply to texts created after ratification; never retroactively re-score completed texts
