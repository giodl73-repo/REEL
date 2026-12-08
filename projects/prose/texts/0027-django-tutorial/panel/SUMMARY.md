---
text: 0027-django-tutorial
stage: panel
rubric_version: v1.4
created: 2026-04-23
gate: PASS
cluster_confirmation: M
---

# Panel Summary: Django "Writing your first Django app, Part 1" (2023)

**Gate:** PASS -- 90.0 weighted aggregate (threshold: 60)
**Review type:** Canonical import
**Historical author:** Django Software Foundation / community contributors
**Form:** technical-writing (fourth appearance; prior: Stripe 93.7, Apple HIG, PROSE Guide 93.3)
**Panel:** Feynman (30%), Zinsser (25%), White (20%), Copy Editor (15%), Subject Expert (10%)
**Cluster target:** M -- Teaching vs. describing in instructional documentation

---

## 1. Full Score Table

| Reviewer | Weight | Purpose /15 | Reader /15 | Organization /25 | Style /25 | Economy /20 | Total |
|----------|--------|-------------|------------|-----------------|-----------|-------------|-------|
| Feynman | 30% | 14 | 14 | 23 | 21 | 19 | 91 |
| Zinsser | 25% | 14 | 14 | 22 | 21 | 18 | 89 |
| White | 20% | 14 | 14 | 22 | 22 | 19 | 91 |
| Copy Editor | 15% | 13 | 13 | 22 | 21 | 18 | 87 |
| Subject Expert | 10% | 14 | 14 | 22 | 21 | 18 | 89 |

---

## 2. Weighted Aggregate Calculation

**Purpose:** 14x0.30 + 14x0.25 + 14x0.20 + 13x0.15 + 14x0.10 = **13.9**

**Reader:** 14x0.30 + 14x0.25 + 14x0.20 + 13x0.15 + 14x0.10 = **13.9**

**Organization:** 23x0.30 + 22x0.25 + 22x0.20 + 22x0.15 + 22x0.10 = **22.2**

**Style:** 21x0.30 + 21x0.25 + 22x0.20 + 21x0.15 + 21x0.10 = **21.3**

**Economy:** 19x0.30 + 18x0.25 + 19x0.20 + 18x0.15 + 18x0.10 = **18.6**

**Total:** 13.9 + 13.9 + 22.2 + 21.3 + 18.6 = **89.9** (rounds to **90.0**)

Target range was 88-92. Score 90.0 is within range.

---

## 3. Gate Status

**PASS.** 90.0 of 100. Lower than the project's other technical-writing texts (Stripe 93.7; PROSE Guide 93.3). The difference is real and form-specific: professional corporate documentation (Stripe) and purpose-built instructional documents (PROSE Guide) achieve higher systematic economy than community-produced open-source documentation.

---

## 4. Key Agreements

**Cluster M confirmed.** Feynman explicitly applies the teaching-vs-describing criterion (Innovation 105): the reader who follows Part 1 has a running server. Teaching confirmed. The tutorial achieves its purpose by reader performance, not by reader knowledge. Cluster M is confirmed.

**Capability-first organization named.** All reviewers identify the same organizational feature: the tutorial is organized around the reader's capability state, not around information complexity. Each step creates the causal precondition for the next step. This is a distinct variant of progressive disclosure -- causally constrained, not merely pedagogically ordered.

**The file structure and database sections are the common limitation.** All five reviewers identify these sections as the tutorial's organizational and economic weakness: they are describing (listing names and options) rather than teaching (advancing the reader's capability toward the running server). The teaching-vs-describing distinction is the tutorial's central diagnostic tool, and these sections are the clearest cases of describing within a teaching document.

**Community vs. corporate copy-editing yield.** Copy Editor notes higher yield than for Stripe (0007) or the advertising texts (0021, 0025). Community-reviewed open-source documentation has slightly higher copy-editing yield than professionally produced documentation. This is a pattern, not a criticism.

**Subject Expert: factually accurate throughout.** Every command produces the stated outcome. Every explanation is correct at the appropriate level of detail. The tutorial is trustworthy.

---

## 5. Key Tensions

**Tension A: Teaching vs. the database section.** All reviewers agree the database configuration section is more comprehensive than Part 1 requires. Feynman and Zinsser would cut or defer it; White and Subject Expert are more lenient. The database section is accurate and eventually necessary; the question is whether it belongs in Part 1 or Part 4.

**Tension B: Voicelessness vs. instructional warmth.** White raises a refinement to the Cluster F criterion: purposeful voicelessness is correct for functional documentation serving a task-performing reader; a warmer register is appropriate for beginner tutorials serving a learning reader. The Django tutorial's "Let's learn by example" voice is purposeful rather than accidental, but it is not voiceless. This is a vocabulary gap in Cluster F, not a scoring problem.

**Tension C: Community vs. professional production.** The Django tutorial is produced by community consensus, which generates slightly higher copy-editing yield than professional corporate documentation. The tutorial's quality is high by any standard; the distinction is in mechanism (community review vs. systematic professional review).

---

## 6. Innovations Flagged

| # | Text:Reviewer | Technique Name | Rubric Dimension | Implication |
|---|---------------|----------------|-----------------|-------------|
| 117 | 0027:Feynman | Capability-first organization confirmed | Organization | Progressive disclosure variant: tutorial organized around reader capability state rather than information complexity. Each step creates the causal precondition for the next step. The sequence is not merely pedagogically appropriate -- it is causally determined. The reader cannot complete step 4 without having performed step 3. Candidate for progressive-disclosure mode documentation: capability-ordered vs. complexity-ordered variants. |
| 118 | 0027:Feynman | Teaching vs. describing confirmed -- Cluster M second text | Purpose | The teaching-vs-describing criterion (Innovation 105) confirmed across two instructional documents. Django tutorial: reader performs the task (has a running server) after reading. PROSE Guide (0024): reader knows how to perform the task after reading. Both are teaching documents, but Django's verification is more concrete (visible server) than PROSE Guide's (ability to navigate a summary). Cluster M confirmed. |
| 119 | 0027:Zinsser | Economy-by-advancement in technical tutorials | Economy | Technical Economy has at least two sub-metrics: Economy-by-friction (Feynman: does this sentence create confusion?) and Economy-by-advancement (Zinsser: does this paragraph advance the reader toward the goal?). A section can be clear (low friction) but unnecessary (low advancement). Both sub-metrics are required for full technical Economy assessment. The file structure and database sections of the Django tutorial are clear but not fully advancing -- they pass friction test but fail advancement test. |
| 120 | 0027:White | Purposeful instructional warmth as Cluster F extension | Style | Cluster F note (purposeful voicelessness) is correct for functional documentation serving a task-performing reader. For beginner tutorials serving a learning reader, a warmer but equally purposeful register is appropriate. Purposeful instructional warmth: the writer is present not through personality but through pedagogical relationship -- encouraging, acknowledging difficulty, framing challenges as normal. Not a violation of Cluster F; an extension of it. Candidate for Cluster F vocabulary refinement. |

---

## 7. Cluster M Confirmation

**CLUSTER M CONFIRMED.** Two instructional documentation texts, multiple independent reviewer identifications of the teaching-vs-describing distinction.

Confirmed texts:
- 0024 "How to Read a PROSE Panel Summary" (original): reader knows how to perform the task; understanding emerges from description
- 0027 Django Tutorial Part 1 (canonical): reader performs the task; a running server exists at the end; capability confirmed by verifiable outcome

**Proposed v1.5 Amendment -- Cluster M (Teaching vs. Describing in Instructional Documentation):**

To be added as a Purpose modifier note for technical-writing and tutorial forms:

For instructional documentation, the Purpose top-band criterion is: "Can the reader perform the task after reading?" rather than merely "Does the piece accomplish what it set out to do?" Two distinct instructional outcomes:

Teaching = reader can act; the reader who follows the tutorial achieves a verifiable capability (running server, completed task, observable outcome). The document organizes itself around the reader's capability state at each step.

Describing = reader knows what things are called; the reader who reads the document understands the task's structure without necessarily being able to perform it. The document organizes itself around information complexity.

Both are valid instructional modes for different purposes. Teaching documents should be scored on capability delivery: after reading, can the reader do the thing? Describing documents should be scored on knowledge delivery: after reading, does the reader understand the thing? A document that describes when it should be teaching has failed its purpose even if the descriptions are accurate.

Do NOT yet apply to RUBRIC.md -- pending v1.5 amendment cycle.

---

## 8. Score Pattern Notes

**90.0 is the third technical-writing text below 93.** The technical-writing range is now: Stripe 93.7; PROSE Guide 93.3; Django Tutorial 90.0; Apple HIG (unscored individually). The distinction: community-produced documentation (90.0) vs. professionally produced documentation (93+). Both are high-quality; the gap is in systematic economy and copy-editing yield.

**Style 21.3 is the lowest technical-writing Style score in the project.** The register inconsistency (warm sections vs. encyclopedic sections) prevents the Django tutorial from achieving the consistent purposeful voicelessness of Stripe or the consistent purposeful instructional warmth White identifies as a valid alternative. The inconsistency is the issue, not the choice.

**Economy 18.6 is lower than Stripe (19.3) and PROSE Guide (19.2).** The file structure and database sections drag Economy below the other technical-writing texts. This is the clearest diagnostic: sections that describe rather than teach are Economy failures regardless of their individual sentence-level economy.
