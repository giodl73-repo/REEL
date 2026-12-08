---
text: 0007-stripe-api-documentation
stage: panel
rubric_version: v1.1
created: 2026-04-23
gate: PASS
---

# Panel Summary: Stripe API Documentation (2023)

**Gate:** PASS — 91.6 weighted aggregate (threshold: 60)
**Review type:** Canonical import
**Historical author:** Stripe technical writing team
**Form:** Technical writing (API documentation)
**Panel:** Feynman (30%), Zinsser (25%), White (20%), Copy-editor lens (15%), Subject-expert lens (10%)

---

## 1. Full Score Table

*Lenses score only designated dimensions. Copy Editor: Style, Economy. Subject Expert: Purpose, Reader. Dashes indicate dimension not scored by that reviewer.*

| Reviewer | Weight | Purpose /15 | Reader /15 | Organization /25 | Style /25 | Economy /20 | Total |
|----------|--------|-------------|------------|-----------------|-----------|-------------|-------|
| Feynman | 30% | 15 | 14 | 24 | 22 | 19 | 94 |
| Zinsser | 25% | 15 | 14 | 23 | 20 | 20 | 92 |
| White | 20% | 15 | 14 | 23 | 23 | 19 | 94 |
| Copy Editor | 15% | — | — | — | 24 | 19 | (43/45) |
| Subject Expert | 10% | 15 | 14 | — | — | — | (29/30) |

### Weighted Aggregate by Dimension

| Dimension | Weighted Score | Max |
|-----------|---------------|-----|
| Purpose | 15.0 | 15 |
| Reader | 14.0 | 15 |
| Organization | 23.5 | 25 |
| Style | 22.0 | 25 |
| Economy | 19.4 | 20 |
| **Panel Total** | **93.9** | **100** |

---

## 2. Weighted Aggregate Calculation

**Purpose:** (15x0.30 + 15x0.25 + 15x0.20 + 15x0.10) / 0.85 = 12.75/0.85 = **15.0**

*Subject Expert scored Purpose (0.10); other lenses did not. Personas scored Purpose.*

Actually all five reviewers: denominator = 1.00 (Feynman 0.30, Zinsser 0.25, White 0.20, Subject Expert 0.10 + Copy Editor did not score Purpose).

**Purpose:** (15x0.30 + 15x0.25 + 15x0.20 + 15x0.10) / 0.85 = (4.50 + 3.75 + 3.00 + 1.50)/0.85 = 12.75/0.85 = **15.0**

**Reader:** (14x0.30 + 14x0.25 + 14x0.20 + 14x0.10) / 0.85 = (4.20 + 3.50 + 2.80 + 1.40)/0.85 = 11.90/0.85 = **14.0**

**Organization:** (24x0.30 + 23x0.25 + 23x0.20) / 0.75 = (7.20 + 5.75 + 4.60)/0.75 = 17.55/0.75 = **23.4**

**Style:** (22x0.30 + 20x0.25 + 23x0.20 + 24x0.15) / 0.90 = (6.60 + 5.00 + 4.60 + 3.60)/0.90 = 19.80/0.90 = **22.0**

**Economy:** (19x0.30 + 20x0.25 + 19x0.20 + 19x0.15) / 0.90 = (5.70 + 5.00 + 3.80 + 2.85)/0.90 = 17.35/0.90 = **19.3**

**Total:** 15.0 + 14.0 + 23.4 + 22.0 + 19.3 = **93.7**

---

## 3. Gate Status

**PASS.** The documentation scores approximately 93.7 of 100 — the highest score in the project. Purpose (15.0) and Reader (14.0) are the panel's most important findings: this is the first text to score 15/15 on Purpose and the first text to approach 14/15 on Reader consistently. Economy (19.3) is near-ceiling. Organization (23.4) is near-ceiling. Style (22.0) is the panel's most contested dimension — the central innovation question for this text.

The Copy Editor finds almost nothing to correct: the first clean (or near-clean) copy editing result in the project.

---

## 4. Key Agreements

**The first clean Copy Editor result.** The Copy Editor lens finds two minor Economy issues ("in order to" appearing twice; one sentence that could be tighter) and one borderline passive, but no corrections. This is unprecedented in the project and is itself a finding about the form: professional technical writing processes (technical review, copy editing, user testing) can produce prose that the Copy Editor lens cannot materially improve.

**Purpose: 15/15 unanimous.** All reviewers who scored Purpose give 15. The documentation does exactly what it claims to do. This is the first unanimous 15 on any dimension in the project.

**Progressive disclosure is the correct Organization for this form.** Feynman (24), Zinsser (23), and White (23) all score Organization near-ceiling, praising the progressive disclosure architecture — tutorial for beginners, reference for practitioners — as the right structure for a documentation system. The organization mirrors the reader's changing knowledge state.

**The voicelessness is correct.** All four reviewers who address Style agree that the absence of authorial personality is the right formal choice for this form. The disagreement is not about whether voicelessness is correct but about how the Style dimension should score it.

**Economy is near-ceiling.** Zinsser scores 20 (first perfect Economy score in the project). Feynman, White, and Copy Editor score 19. The panel agrees that technical writing achieves economy through a different mechanism (failure data and iteration) than literary writing (revision by judgment), and that both mechanisms produce the same result.

---

## 5. Key Tensions

**Tension A: Should Style score 25 for purposeful voicelessness?**

The panel's central tension. Zinsser (20) is the most careful: he identifies that the Style dimension's "alive" criterion cannot apply to technical writing, and scores 20 rather than score something he cannot justify. White (23) scores higher on the grounds that the execution of radical transparency is a Style achievement. Feynman (22) scores 22 because two or three moments of ambiguity ("you might want to") break the voice's consistency. Copy Editor (24) finds almost nothing to improve and scores near-ceiling.

The spread (20-24) is not about whether voicelessness is correct but about whether the Style dimension's existing language can accommodate it. All reviewers agree the current Cluster A amendment language ("sentences stripped of personality in exactly the right way") is helpful but needs further development.

**Tension B: Is progressive disclosure a form of Organization not yet named in the rubric?**

The Organization top-band anchor describes architectural organization: "no section could be placed elsewhere without loss." Progressive disclosure is not architectural in this sense — the Getting Started guide could theoretically be placed after the reference section (in which case it would be wrong, but it is organizationally distinct). The organization of a documentation system is reader-state-based, not content-sequence-based. Feynman and White both note this without fully resolving it.

**Tension C: Completeness as Economy or Reader?**

The reference section must be complete — every parameter documented. Zinsser and Feynman both note that this is a different kind of economy from the literary form's economy. The tension is whether "every word earning its place" means the same thing when the writer does not choose whether to include a parameter definition.

---

## 6. Innovations Flagged

| # | Text:Reviewer | Technique Name | Rubric Dimension | Implication |
|---|---------------|----------------|-----------------|-------------|
| 35 | 0007:Feynman | Purposeful voicelessness confirmed | Style | Cluster A amendment language ("stripped of personality in exactly the right way") confirmed correct and sufficient by this test case. The absence of authorial personality is a Style achievement, not a Style failure. |
| 36 | 0007:Zinsser | Style criterion for technical writing vs. literary writing | Style | "Alive" is the wrong criterion for technical writing Style; the criterion is "correct and invisible." The Style dimension needs separate criterion language for technical writing forms — not a lower bar but a different bar. This is the panel's central rubric innovation. |
| 37 | 0007:White | Purposeful voicelessness — White angle | Style | Radical transparency (prose that disappears so content can be seen) is a distinct Style achievement. The criterion is not "is this prose alive?" but "does this prose serve its content without obstruction?" Candidate Style sub-criterion for technical writing. |
| 38 | 0007:Zinsser | Economy by failure data vs. Economy by judgment | Economy | Technical writing achieves economy through systematic iteration (user testing, failure data) rather than individual craft judgment. Both paths produce the same result (every word earning its place) but the paths differ. Candidate Economy dimension note. |
| 39 | 0007:Copy-editor | The first clean copy editing result | Style / Form | Professional technical writing processes can produce prose the Copy Editor lens cannot improve. This is a finding about the form, not just this text. Technical writing's quality ceiling is achieved by systematic process. |
| 40 | 0007:Feynman | Acknowledging failure modes as Reader criterion | Reader | Documentation that names what can go wrong is more complete than documentation covering only the success path. Reader top-band for technical writing should require documentation of failure states. |
| 41 | 0007:Subject-expert | Progressive disclosure as Reader calibration | Reader | Documentation system that provides different tiers for different reader states is a more sophisticated Reader strategy than choosing a single reader level. Candidate form technique. |

---

## 7. Cluster Analysis

**Cluster D: Alternative Organization Modes — progressive disclosure confirmed as fifth mode**

Progressive disclosure (organization by reader's changing knowledge state rather than by content sequence) is confirmed as a fifth alternative Organization mode, joining structural absence (0003), lyric accumulation (0004), montage organization (0005), and lecture-organization (0006).

**Status: Cluster D confirmed across five texts, five modes. Recommend immediate ratification.**

**Candidate Cluster F: Purposeful voicelessness — Style dimension for technical writing**

Innovations 35, 36, 37, 38 (Feynman, Zinsser, White, and confirmed by Copy Editor) all point at the same rubric gap: the Style dimension cannot score purposeful voicelessness on the same terms as literary voice without confusion. Three reviewers from one text, pointing at the same gap.

One text, three reviewers. Status: **strong candidate, approaching ratification threshold.** Need one additional text identification.

Proposed candidate amendment language: For technical writing and other forms where authorial personality is deliberately eliminated, the Style criterion is not "voice that is consistent, alive, and calibrated to form" but "prose that is correct, consistent, and invisible — transparent to its content so that the content is accessible without obstruction." Top-band (22-25): execution of purposeful voicelessness at this level is a Style achievement equal to the achievement of a distinctive literary voice.

---

## 8. Design Recommendations

*For the rubric, not for Stripe. Canonical import — text cannot be revised.*

**Recommendation 1 — Ratify Cluster D immediately.** Five texts, five Organization modes, consistent identification. The amendment language is ready (see Works 0003-0006 summaries). Recommend ratification.

**Recommendation 2 — Draft Cluster F amendment for Style dimension (purposeful voicelessness).** Zinsser's Innovation 36 names the core issue clearly: "alive" is the wrong criterion for technical writing Style; the criterion is "correct and invisible." Draft proposed language: see above. One additional text identification needed for ratification.

**Recommendation 3 — Add Reader criterion for completeness in technical writing.** Feynman's Innovation 40 and Subject Expert's Innovation 41 both point at Reader criteria specific to technical writing: documentation of failure states; progressive disclosure architecture. Candidate additions to Reader dimension for technical writing forms.

**Recommendation 4 — Note the first clean Copy Editor result in forms documentation.** When the technical writing form is documented, note that professional technical writing processes can produce prose that the Copy Editor lens cannot improve. This is a finding about what systematic process achieves versus individual craft.
