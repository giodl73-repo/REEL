---
created: 2026-04-25
type: design-specification
version: 1.0
---

# PROSE Design Specification

*Writing Design Lab — initial specification*

---

## 1. Mission

PROSE is a framework for studying and designing written communication across the full spectrum of literary and practical forms. Its purpose is not to produce writing as an end in itself, but to understand how writing works — how different forms organize meaning, how different voices produce different effects on different readers, how the same subject can be handled with more or less precision, economy, and care.

We learn how writing forms work by working in them. We write in their grammar. We critique through their principles. We evolve our understanding through practice and revision.

The studio is named PROSE after the rubric at its centre: **P**urpose, **R**eader, **O**rganization, **S**tyle, **E**conomy. Every piece of writing can be examined through these five dimensions, whether it is a user manual, a short story, a political essay, a science explainer, or a business memo. Together the dimensions determine whether a piece of writing reaches its reader and does what it set out to do.

PROSE is a sister project to ASPECT (the visualization design lab). Same methodology: rubric-driven, persona-reviewed, innovation-tracked, forward-only. Different medium.

---

## 2. Architecture

### 2.1 The Rubric

PROSE v1.0 has five dimensions totaling 100 points:

| Dimension | Points | Core question |
|-----------|--------|---------------|
| Purpose | 15 | What is this piece for? Does the form serve the aim? |
| Reader | 15 | Who is reading? Does the piece meet them where they are? |
| Organization | 25 | Does the architecture serve the content? Does the sequence create momentum? |
| Style | 25 | Is the voice consistent, alive, and calibrated to the form? |
| Economy | 20 | Is every word earning its place? |

Organization and Style receive the most points because they are the dimensions that most often determine whether a piece succeeds or fails at the level of craft. Purpose and Reader receive fewer points not because they matter less — a piece that fails its purpose or misreads its audience has failed fundamentally — but because they tend to be pass/fail at a coarser scale than the craft dimensions.

**Advisory threshold: < 60. Binding threshold: 60+.**

The rubric is forward-only. Amendments are ratified from clustered innovations (2+ across 2+ texts). Earlier texts are not rescored retroactively.

### 2.2 The Texts

Texts live in `texts/NNNN-slug/`. Each text has:
- An assignment brief (`assignment.md`) — the contract
- A draft or text description (`draft.md` or `text-description.md`)
- A panel directory (`panel/`) — one file per reviewer, plus SUMMARY

Texts are numbered sequentially. The slug is 2-4 words from the subject, kebab-case.

Two types of texts:
- **Original writing** — new pieces generated in response to an assignment brief
- **Canonical imports** — existing published works reviewed against the rubric

Both types follow the same panel process and contribute equally to innovation logging and rubric development.

### 2.3 The Forms

Forms are the writing traditions with their own grammars — technical-writing, short-story, literary-essay, and so on. Forms are documented in `forms/<slug>.md`.

Forms are not a hierarchy. Journalism is not simpler than literary fiction. Technical writing is not less demanding than poetry. Each form has its own standards, its own forbidden moves, its own ways of succeeding and failing.

Forms are defined in practice, not in theory. A form document describes what the form does when it is doing it well, by reference to its best practitioners.

**Ten forms in the initial living list:**
`technical-writing`, `short-story`, `literary-essay`, `news-article`, `feature-writing`, `science-writing`, `business-communication`, `personal-letter`, `marketing-copy`, `academic-writing`

### 2.4 The Personas

Ten historical writers serve as founding reviewers. Each embodies one or more forms, has signature techniques, and voices panel reviews from their own intellectual stance. Personas disagree by design.

| Persona | Forms | Signature stance |
|---------|-------|-----------------|
| George Orwell | literary-essay, journalism | Plain language as moral commitment |
| E.B. White | literary-essay, personal-essay | Grace is the highest craft virtue |
| Ernest Hemingway | short-story, literary-journalism | The iceberg theory; what you leave out |
| Virginia Woolf | literary-essay, modernist-fiction | The sentence must follow the mind |
| Joan Didion | literary-journalism, personal-essay | The first person as instrument of precision |
| James Baldwin | literary-essay, autobiography | Tell the truth; do not accept evasion |
| William Zinsser | journalism, nonfiction | Clutter is the enemy |
| Richard Feynman | science-writing, technical-writing | If you can't explain it simply, you don't understand it |
| Annie Dillard | literary-essay, lyric-essay | Each sentence must see something |
| David Foster Wallace | literary-essay, literary-fiction | Good writing is a gift to the reader |

Personas are defined in `personas/<slug>.md`. Each definition includes: historical ground, core philosophy, signature techniques, preferred PROSE axes, voice in review, and key works to reference.

### 2.5 The Lenses

Five cross-cutting review perspectives serve as lenses. Unlike personas, lenses do not have historical identities or preferred forms — they bring specific analytical tools to any piece.

| Lens | Focus |
|------|-------|
| Copy Editor | Sentence-level correctness, consistency, grammar |
| Developmental Editor | Structure, argument, the piece as a whole |
| First Reader | The naive reading experience; confusion as data |
| Subject Expert | Factual accuracy, field conventions, technical correctness |
| Rhetorician | Argument, persuasion, the reader's journey |

Lenses are defined in `personas/lenses/<slug>.md`.

### 2.6 The Panel

A standard panel: 3 personas + 2 lenses. Personas chosen by form alignment. Lenses chosen by the assignment's concerns.

Weighted aggregate: primary persona 30%, secondary 25%, tertiary 20%, lens 1 15%, lens 2 10%.

The panel produces:
- Five individual reviewer files (voiced, scored)
- A SUMMARY with score table, key agreements, key tensions, innovations flagged, gate status, recommendations

### 2.7 The Innovation Log

Every panel produces innovations — techniques the text deploys or rubric gaps the text exposes that the current rubric does not yet name. Innovations are logged in `scoring/INNOVATIONS.md` in a structured format: `TEXT:REVIEWER — TECHNIQUE NAME — RUBRIC DIMENSION — IMPLICATION`.

When 2+ innovations point at the same gap across 2+ texts, a cluster is named. A cluster triggers a proposed amendment.

### 2.8 The Amendment Process

Amendments are ratified from confirmed clusters. They apply forward-only. The rubric version is bumped on each amendment.

No amendment changes the point weights without exceptional cause. Amendments add nuance to anchors, add modifiers, or clarify scoring conventions. They do not retroactively change completed scores.

---

## 3. Forms in Detail

### 3.1 The Initial Form Set

The ten initial forms represent the major traditions of practical and literary writing. They are deliberately diverse — forms that differ in audience, register, purpose, and evidence standards.

**technical-writing** makes the form that enables action its subject. Its highest virtue is clarity sufficient for execution. It fails when it is unclear, when it assumes knowledge it hasn't established, when it hedges procedures that must be specific.

**short-story** is the form of compressed narrative. Its highest virtue is the scene that carries subtext — the thing that happens and the thing the happening means, simultaneously present. It fails when it summarizes rather than scenes, when it explains its own implications, when it mistakes event for story.

**literary-essay** is the form of thinking in public. Its highest virtue is the sentence that advances the thought rather than reporting it. It fails when it arrives at its conclusion before it begins, when it mistakes evidence for thinking, when it performs inquiry rather than enacting it.

**news-article** is the form of immediate factual communication. Its highest virtue is accuracy combined with accessibility — the true thing, told simply enough that it can be understood quickly. It fails when it obscures the fact, when the inverted pyramid collapses, when attribution is absent or misleading.

**feature-writing** is long-form journalism — the reported piece with narrative structure. Its highest virtue is the true story shaped for the reader's sustained attention. It fails when the narrative is at odds with the facts, when the scene-setting substitutes for reporting, when the narrative momentum requires distortion.

**science-writing** is the form of explaining science to people who are not scientists. Its highest virtue is the accurate analogy — the mental model that is true at the level of detail the reader needs. It fails when it oversimplifies to the point of misinforming, when it claims certainty that the evidence does not warrant, when jargon substitutes for explanation.

**business-communication** is the form that enables organizational action. Its highest virtue is clarity about what is being asked and why. It fails when the action request is buried, when hedging substitutes for analysis, when the register is inflated to sound important.

**personal-letter** is the form of intimate address. Its highest virtue is genuine attention to the specific recipient — the letter that could only have been written to this person, about this thing, at this moment. It fails when it becomes generic, when it performs intimacy rather than enacting it.

**marketing-copy** is the form of persuasion toward purchase or adoption. Its highest virtue is honest urgency — making a genuine case for something that genuinely delivers. It fails when urgency becomes manipulation, when the benefit is misrepresented, when the reader's desires are exploited rather than served.

**academic-writing** is the form of scholarly argument with citation. Its highest virtue is precision — the claim that is exactly right, supported by evidence that establishes it, with counterarguments fairly represented. It fails when jargon replaces clarity, when the literature review substitutes for argument, when the hedge is so extensive the claim disappears.

### 3.2 Form Boundaries

The forms are not isolated categories. They shade into each other, and boundary cases are productive. The literary essay and the personal essay are adjacent; the difference is degree of self-implication. The feature and the literary essay are adjacent; the difference is whether the reporting or the thinking is primary. Science writing and technical writing are adjacent; the difference is whether the goal is understanding or execution.

When a text is genuinely working at a boundary, the panel should name the boundary and assess it against both adjacent forms' standards.

---

## 4. Personas in Detail

### 4.1 Persona Design Principles

Each persona is designed around a genuine historical writer with a documented critical stance and distinctive techniques. The persona is not a caricature of the writer's biography; it is a distillation of the writer's critical intelligence as expressed in their work and stated principles.

Persona disagreement is structural. The ten personas were not selected because they agree; they were selected because they illuminate different dimensions and have different tolerances. Orwell's ruthlessness about economy will collide with DFW's tolerance for maximalist complexity. Hemingway's suspicion of the long sentence will collide with Woolf's commitment to the sentence that follows the mind wherever it goes. Baldwin's demand for political honesty will collide with Feynman's demand for epistemic precision. These collisions are the panel's value.

### 4.2 Preferred Axes

Each persona has preferred PROSE axes — dimensions they score with more detail and more severity. This is by design. A Hemingway review will be harshest on Economy and Organization. A Woolf review will be harshest on Style and Organization. A Feynman review will be harshest on Reader and Purpose. The SUMMARY's job is to aggregate these different severities into a weighted score and to surface the tensions as information.

### 4.3 Persona Stability

Personas do not change. Their historical ground, core philosophy, and signature techniques are fixed at the time the persona file is written. If a persona is found to be inadequate — if their preferred axes do not cover the relevant dimensions for a form they are regularly asked to review — the issue is addressed by adding a new persona or adjusting panel composition, not by revising the existing persona.

---

## 5. The Rubric in Detail

### 5.1 Five Dimensions

**Purpose (15 pts)** is the entry-level filter. A piece without a clear purpose cannot be well-organized, cannot be well-styled, cannot be economical. Purpose is assessed by asking: what must this piece accomplish? And then: does it accomplish it? The form is part of the assessment — a form that actively works against the purpose (a persuasive essay in the wrong register, a technical document that is too literary to be executable) is a Purpose failure.

**Reader (15 pts)** is the relationship dimension. The same content at the wrong register for the wrong audience is as much a failure as content that is wrong. Reader awareness is not condescension and not oversimplification — it is accurate calibration to the specific reader's knowledge, context, and needs.

**Organization (25 pts)** is the structural dimension. It receives the most points because structure is the dimension most often decisive — and the hardest to fix in revision. A piece that is well-organized but poorly styled can be improved at the sentence level. A piece that is well-styled but poorly organized has to be rebuilt.

**Style (25 pts)** is tied with Organization as the largest dimension. Style is not decoration; it is how meaning is carried at the sentence level. The wrong voice for the form is as serious a failure as the wrong structure. The right voice makes every other dimension easier.

**Economy (20 pts)** is the compression dimension. Economy is not about length; it is about the ratio of meaning to words. The economical piece has nothing to spare; every word earns its place. Economy failures range from detectable excess (redundant phrases, weak qualifiers) to structural padding (sections that do not advance the argument).

### 5.2 Advisory Threshold

The advisory threshold (< 60) reflects a fundamental problem with the work that is not merely a matter of craft improvement. A piece that scores below 60 has either failed its purpose, significantly misread its reader, or has structural problems that individual improvements cannot address.

A piece that scores 60+ has passed even if individual dimensions are weak. A piece that scores 75+ is doing most things right. A piece that scores 85+ is doing almost everything right and is approaching the level of the form's best work.

---

## 6. Pipeline in Detail

### 6.1 Two Tracks

**Original writing** enters at the assignment (prose-brief), proceeds through form documentation (prose-form, if needed), draft generation (prose-write), and panel (prose-panel). The draft is a designed object — it is written to fulfill the assignment and to be seriously evaluated.

**Canonical imports** enter at the review setup (prose-review), proceed directly to panel. The panel is reviewing the work as it exists, against the rubric, in the context of its original occasion and constraints.

### 6.2 The Revision Loop

An advisory or fail gate triggers revision. The revision is not a new text; it is a revised draft of the same text. The panel runs again on the revised draft (as R2, R3, ...). The original panel results are archived; the final gate is the most recent round.

Revision targets should be specific: the panel SUMMARY identifies the dimensions and issues most in need of attention. Revision that addresses these specifically is more likely to move the score than revision that makes general improvements.

### 6.3 Forward-Only

The forward-only principle is absolute. When a rubric amendment changes the scoring convention for a dimension, texts paneled before the amendment are not rescored. Their scores reflect the rubric version at the time of panel. The TRACKER and individual text frontmatter record the rubric version to make this traceable.

Rescore batches may be declared explicitly — when a major amendment changes scores substantially enough that the historical record is misleading. Rescore batches are documented with their own files (e.g., `scoring/RESCORE-v1.X.md`) and their own justification.

---

## 7. Scope and Direction

### 7.1 Near-Term Scope

The immediate work of PROSE is:
1. Begin accumulating texts — both canonical imports (major essays, landmark journalism, foundational technical documents, canonical short stories) and original writing
2. Document the first forms as texts require them
3. Run the first panels to test the rubric against real material
4. Log innovations from those panels
5. Allow the rubric to evolve from the innovation record

The rubric at v1.0 is a starting point, not an endpoint. The ASPECT rubric went through 12 amendments in its first 55 works. PROSE should expect a similar rate of evolution — each amendment driven by a genuine rubric gap, each gap found in an actual piece of writing.

### 7.2 Longer-Term Direction

The studio aspires to build a corpus that represents the full range of the writing forms:
- Canonical imports spanning historical periods and traditions
- Original writing across multiple forms and registers
- Form documents that describe each tradition's grammar with precision
- An innovation record that chronicles how the rubric found its shape

Unlike ASPECT, which worked primarily with visual objects (charts, maps, diagrams), PROSE works with text — with the medium of its own records. This creates interesting feedback: a panel review is itself a piece of writing, scored implicitly by the same rubric it applies. The studio should be self-aware about this recursion.

### 7.3 The Learning Loop

```
TEXT → PANEL → INNOVATIONS → CLUSTER → AMENDMENT → NEXT TEXT
```

The learning loop is the studio's fundamental mechanism. Each text teaches the rubric something. Each rubric amendment changes how the next text is assessed. Over time, the rubric becomes a precise instrument — not because it was designed precisely at the start, but because it was tested against a wide range of real writing and forced to account for what it found.

---

*PROSE v1.0 — Writing Design Lab — seeded 2026-04-25*
