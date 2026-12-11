---
text: 0007-stripe-api-documentation
reviewer: zinsser
weight: 0.25
rubric_version: v1.1
created: 2026-04-23
---

# Zinsser Reviews Stripe API Documentation

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 15 | 15 |
| Reader | 14 | 15 |
| Organization | 23 | 25 |
| Style | 20 | 25 |
| Economy | 20 | 20 |
| **Total** | **92** | **100** |

---

Let me say the obvious thing: this is the cleanest Economy score I have given in this project. 20 out of 20. Every word is working. There is nothing here that arrived without being chosen. The getting started guide has no throat-clearing, no ambient context, no introductory preamble that delays the actual beginning. The reference section has no redundancy of the kind that plagues most technical documentation (the field described twice, in the field definition and again in an example note). This is Economy as a standard, practiced at a level I rarely see.

Economy: 20. The technical writing environment — documentation that is tested by user behavior, that generates support requests when it fails, that is iteratively improved by real usage data — produces economy by a different mechanism than the literary writer's revision produces it. The literary writer revises by judgment. The technical writer revises by failure data. Both arrive at economy; the technical writer's path is more systematic. The result here is the same: every word earns its place.

Organization: 23. Progressive disclosure is the right organizational principle. The guide is organized by the task; the reference is organized for look-up. Both correct. I dock two points for the same thing Feynman noted: the reference section's alphabetical parameter organization is correct for look-up but does not make the API's architecture legible. A developer building a mental model of how payments work would benefit from parameters grouped by function, not by alphabet. This is a genuine organizational choice and the alphabetical organization is defensible — it serves the reader who knows what they're looking for. But it does not serve the reader who is trying to understand the whole.

Reader: 14. Progressive disclosure is brilliant reader calibration. The guide gets the beginner to success; the reference gets the practitioner the information they need. One point off for a moment in the Getting Started guide where the language softens into ambiguity ("you might want to" where "you should" or "use" would be more useful). Ambiguity in technical documentation is a reader failure — it forces the developer to make a decision the documentation should have made for them.

Style: 20. This is my most careful score. The voicelessness is correct. The "no style is the highest style" principle applies here: the documentation should be transparent to its content, and this documentation is. But I notice that "transparent to content" and "Style score 25" are different things. The Style dimension asks for "voice that is consistent, alive, and calibrated to the form." Alive seems wrong for a form whose excellence lies in not being alive — in being precise and invisible. I score 20 because the execution is excellent but I cannot score 25 for voicelessness without examining whether "alive" is the right criterion for this form.

This is the panel's central Style question and I am flagging it as an innovation rather than resolving it in the score.

Purpose: 15. The documentation does exactly what it claims to do. I give 15.

---

## Flagged Innovations

**Innovation A — Purposeful voicelessness and the "alive" criterion:** The Style top-band anchor asks for voice that is "consistent, alive, and calibrated to the form." "Alive" is the word that technical documentation cannot meet — its excellence lies in not being alive in the literary sense; it is invisible rather than present. If "alive" is the right criterion, then technical documentation cannot score in the Style top band on the same terms as literary prose. If the Style dimension scores technical documentation on its own terms (precision, consistency, correctness), then the top band should say so explicitly and "alive" should be qualified for this form. This is a rubric gap: the Style dimension cannot simultaneously score maximum voicelessness and maximum distinctiveness in the same band without specifying that these are different achievements.

**Innovation B — Economy by failure data versus Economy by judgment:** Technical writing achieves economy by a different mechanism than literary writing — through user testing, support request analysis, and iterative revision based on comprehension failures, not through the writer's subjective judgment. The Economy dimension does not currently distinguish between these paths to economy. They arrive at the same place (every word earning its place) but by different means, and the technical writing path is more systematic. Candidate Economy dimension note.
