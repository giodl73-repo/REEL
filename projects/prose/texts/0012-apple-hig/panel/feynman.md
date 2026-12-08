---
text: 0012-apple-hig
reviewer: feynman
weight: 0.30
rubric_version: v1.2
created: 2026-04-23
---

# Feynman Reviews Apple Human Interface Guidelines

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 14 | 15 |
| Reader | 14 | 15 |
| Organization | 23 | 25 |
| Style | 20 | 25 |
| Economy | 18 | 20 |
| **Total** | **89** | **100** |

---

**Organization mode: progressive-disclosure. Score: 23.**

The organization is correct and clear. The principle precedes the practice; the practice precedes the specific values; the specific values are given in units the developer can use directly. I particularly appreciate the numerical specificity: 44×44 points on iOS is not a guideline to be interpreted — it is a fact to be implemented. Good technical writing gives you facts where facts exist and principles where facts are insufficient.

The "Accessibility" section is slightly better organized than the "Buttons" section. The four accessibility domains (visual, auditory, motor, cognitive) provide a clear taxonomy that guides the developer through the space. The Buttons section's organization is more sequential — what a button is, how to size it, how to label it, where to put it — which is also correct but less elegant.

Where I want more: the "why" behind several guidelines. "Use the minimum touch target of 44×44 points" — why 44? What was tested? What failure modes arise below 44 points? The Stripe documentation is similarly thin on "why," but the Apple HIG is addressing a more varied developer audience including beginners who might benefit from understanding the reasoning. A "Learn more" pointer would be sufficient.

Economy is 18. The "Always ensure…" construction appears approximately eight times. Eight instances of one unnecessary word each. Direct: "Use high-contrast text." Indirect: "Always ensure you use high-contrast text." The indirect form adds two words and zero precision. Stripe uses the direct form; Apple should too.

---

## Flagged Innovations

**Innovation — "Why" as Reader criterion for technical writing:** Documentation that explains the reasoning behind a guideline enables developers to apply the principle correctly in edge cases not covered by the guideline. "Always ensure 44×44" tells the developer what; it does not tell them what happens when they cannot achieve 44×44 on a constrained layout. The "why" enables judgment. Candidate Reader top-band criterion for technical writing.
