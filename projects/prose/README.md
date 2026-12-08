# PROSE

**A writing design lab where disagreement improves the rubric.**

**P**urpose · **R**eader · **O**rganization · **S**tyle · **E**conomy — five dimensions, 100 points, reviewed by ten historical writer voices.

PROSE studies writing by working across forms: technical documentation,
fiction, journalism, essays, letters, academic writing, science writing, and
marketing copy. Each panel asks not only whether a text succeeds, but what the
text reveals that the current rubric cannot yet name.

The rule is forward-only: new work can improve the standard, but completed work
is never silently rescored under a later rubric.

**Series:** [Design Labs](https://github.com/giodl73-repo/giodl73-repo/blob/main/series/design-labs.md)

A sister project to [SCENE](https://github.com/giodl73-repo/SCENE), the
visualization design lab. Same methodology. Different medium.

**Review roles:** This repo uses
[ROLES](https://github.com/giodl73-repo/ROLES), the `.roles` convention for
repository-local review panels.

---

## Why PROSE

Most writing rubrics freeze judgment into generic advice. PROSE treats judgment
as evidence. Writers and editors disagree by design; repeated disagreements
become innovations, clustered innovations become amendments, and amendments
become a more precise vocabulary for the next text.

The transferable principle is: **evaluation systems should learn in public
without rewriting their own history.**

## Evidence so far

| Measure | Current state |
|---------|---------------|
| Rubric | PROSE v1.8 |
| Completed texts | 48 |
| Documented forms | 11 |
| Logged innovations | 155 |
| Ratified amendments | 18 |
| Review outcomes | 47 PASS · 1 ADVISORY |
| Score range | 47.6–96.9 |

Start with the [rubric](scoring/RUBRIC.md), the
[score analysis](scoring/SCORE-ANALYSIS.md), and the
[innovation ledger](scoring/INNOVATIONS.md).

---

## The PROSE Dimensions

| | Dimension | Pts | The question |
|-|-----------|-----|-------------|
| **P** | Purpose | 15 | What is this piece for? Does the form serve the aim? |
| **R** | Reader | 15 | Who is reading? Does the piece meet them where they are? |
| **O** | Organization | 25 | Does the architecture serve the content? Does the sequence create momentum? |
| **S** | Style | 25 | Is the voice consistent, alive, and calibrated to the form? |
| **E** | Economy | 20 | Is every word earning its place? |

Advisory threshold: < 60. Binding threshold: 60+.

---

## The Ten Personas

Ten historical writers review every text. They were selected because they disagree — about economy, about what the first person can do, about how long a sentence should be allowed to run, about what purpose writing serves in a life. That disagreement is the point.

| Persona | Forms | Signature |
|---------|-------|-----------|
| **George Orwell** | literary-essay, journalism | Plain language as moral commitment. Obfuscation serves power. |
| **E.B. White** | literary-essay, personal-essay | Grace is the highest craft virtue. The one right word. |
| **Ernest Hemingway** | short-story, literary-journalism | The iceberg theory. What you leave out gives the writing its power. |
| **Virginia Woolf** | literary-essay, modernist-fiction | The sentence must follow the mind as it moves. |
| **Joan Didion** | literary-journalism, personal-essay | The first person is not self-indulgence; it is the instrument of precision. |
| **James Baldwin** | literary-essay, autobiography | The writer's job is to tell the truth. Not the comfortable truth. |
| **William Zinsser** | journalism, nonfiction | Writing is a craft. The enemy of writing is clutter. |
| **Richard Feynman** | science-writing, technical-writing | If you can't explain it simply, you don't understand it well enough. |
| **Annie Dillard** | literary-essay, lyric-essay | The essay is a form of thinking. Each sentence must see something. |
| **David Foster Wallace** | literary-essay, literary-fiction | Good writing is a gift to the reader. It must be honest about its own performance. |

---

## The Five Lenses

Five cross-cutting analytical perspectives, applied to any form:

| Lens | Focus |
|------|-------|
| **Copy Editor** | Grammar, punctuation, sentence-level consistency and correctness |
| **Developmental Editor** | Structure, argument, the piece as a whole — does the opening earn the close? |
| **First Reader** | The naive reading experience; where does confusion begin? |
| **Subject Expert** | Factual accuracy, field conventions, technical correctness |
| **Rhetorician** | Argument, persuasion, the reader's journey through the piece |

---

## The Forms

Writing traditions with their own grammars, conventions, and ways of failing. The list is living — new forms are added when a text requires a vocabulary not yet documented.

`technical-writing` · `short-story` · `literary-essay` · `news-article` · `feature-writing` · `science-writing` · `business-communication` · `personal-letter` · `marketing-copy` · `academic-writing`

No form is simpler than another. Journalism is not less demanding than literary fiction. Technical writing is not less rigorous than poetry. Each form has its own standards and its own ways of failing.

---

## The Pipeline

```
ASSIGNMENT → [FORM] → DRAFT → PANEL → [INNOVATION] → [AMENDMENT] → HANDOFF
```

Eight skills in [`.claude/skills/`](.claude/skills/):

| Skill | Does |
|-------|------|
| `prose-brief` | Define a writing assignment |
| `prose-form` | Document a form's grammar |
| `prose-write` | Generate original writing |
| `prose-review` | Set up a canonical import for panel review |
| `prose-panel` | Run a 3-persona + 2-lens panel review |
| `prose-innovation` | Log structural innovations from panel sessions |
| `prose-amendment` | Ratify rubric amendments from clustered innovations |
| `prose-handoff` | Session wrap and resume point |

---

## Repository Layout

```
PROSE/
├── scoring/
│   ├── RUBRIC.md               PROSE v1.0
│   └── INNOVATIONS.md          innovations log, append-only
├── forms/                      form grammar documents
├── personas/                   10 historical writers + 5 lenses
│   └── lenses/                 copy-editor, developmental-editor, first-reader, subject-expert, rhetorician
├── texts/                      texts (assignment + draft/description + panel/)
├── .claude/skills/             8 pipeline skills
├── docs/
│   ├── PIPELINE.md             pipeline stages and gates
│   ├── STYLE-GUIDE.md          writing in persona voice; about the forms
│   ├── handoff/                session resume points
│   └── specs/                  design specifications
├── CLAUDE.md                   house rules
└── TRACKER.md                  texts log + amendment history
```

---

## How a Panel Works

Three personas are chosen for form alignment — a primary (most identified with the form), a secondary (adjacent or contrasting), a tertiary (covers a dimension the first two may neglect). Two lenses are chosen for the assignment's concerns.

Each reviewer produces a score table across all five PROSE dimensions, a voiced review in the persona's register, and 1-2 flagged innovations — structural techniques the current rubric does not yet name.

The SUMMARY aggregates the scores (weighted: primary 30%, secondary 25%, tertiary 20%, lens 1 15%, lens 2 10%), surfaces the tensions, logs innovations, checks for cluster formation, and determines gate status.

### Retained corpus proof

Run the focused proof from the repository root:

```powershell
pwsh -NoProfile -File tools/check-prose-proof.ps1
```

The fixture checks the real Work 0048 PASS summary and Work 0042 ADVISORY
summary against PROSE v1.8 dimension caps, score arithmetic, the declared
100-point total, and the 60-point gate. It validates retained record mechanics,
not the panel's literary judgment.

---

## Where to Go Next

- **The rubric** — [`scoring/RUBRIC.md`](scoring/RUBRIC.md): all five dimensions, all anchors, the amendment protocol
- **The personas** — [`personas/`](personas/): 10 historical writers with signature techniques and review voices
- **The lenses** — [`personas/lenses/`](personas/lenses/): 5 cross-cutting analytical perspectives
- **The pipeline** — [`docs/PIPELINE.md`](docs/PIPELINE.md): stages, gates, revision loop
- **The style guide** — [`docs/STYLE-GUIDE.md`](docs/STYLE-GUIDE.md): writing in persona voice; about the forms
- **The design spec** — [`docs/specs/2026-04-25-prose-design.md`](docs/specs/2026-04-25-prose-design.md): full architecture and rationale
- **Current state** — [`TRACKER.md`](TRACKER.md) or [`docs/handoff/`](docs/handoff/) for the session resume point

---

## Status

Rubric v1.8 · 48 completed texts · 155 innovations · 18 ratified amendments ·
11 documented forms · 10 writer personas · 5 editorial lenses.

Current priorities are to confirm the next emerging clusters and push the
literary-fiction ceiling with new original work. See [`TRACKER.md`](TRACKER.md)
for the live studio state.

---

*Named for the rubric: every good piece of writing serves its Purpose, meets
its Reader, earns its Organization, sustains its Style, and achieves Economy.*

---

## License

PROSE uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
