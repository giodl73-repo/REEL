---
text: 0007-stripe-api-documentation
reviewer: white
weight: 0.20
rubric_version: v1.1
created: 2026-04-23
---

# White Reviews Stripe API Documentation

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 15 | 15 |
| Reader | 14 | 15 |
| Organization | 23 | 25 |
| Style | 23 | 25 |
| Economy | 19 | 20 |
| **Total** | **94** | **100** |

---

I have spent a long time with this documentation and I want to say the thing that is hardest to say: the prose is excellent, and it has no voice, and these are not separate observations. The excellence is the absence of voice. This is the correct conclusion and I am not sure what to do with it.

Let me approach the Style question carefully, because it is the panel's central question and I have more authority on it than most.

Style, as I have always understood it, is how the content is held. Not the decoration laid over the content but the form in which the content exists. Plain prose is not styleless; it is styled plainly. The technical writer who has stripped their prose of every unnecessary word, every qualifying hedge, every bit of authorial warmth — this writer has made a choice, and the choice is a style. It is the style of radical transparency: the prose that calls no attention to itself so that the content can be seen clearly.

Stripe's documentation practices this style with near-perfect consistency. "You'll use the Payment Intent API to accept payments. Create a PaymentIntent with the amount and currency." This is not a sentence without style. It is a sentence in the style of maximum service: every word in its place, no word present that is not necessary, the reader addressed directly, the action stated precisely. This is E.B. White's ideal applied to technical writing.

I score Style 23. I do not score 25, and I want to say why. Twenty-five would mean I could find nothing to improve. There are three or four moments in the Getting Started guide where the sentence construction is technically correct but not optimal — where a different word order would be slightly more scannable, where an introductory clause could be cut without losing information. These are small things. The prose is excellent. But not 25.

Organization: 23. Progressive disclosure is the right architecture. The guide is organized chronologically because the task is chronological. The reference is organized for look-up. Both correct. I dock two points because the documentation system's navigation — how the reader moves between tiers, how the guide points to the reference — is slightly less clear than the individual tiers. The architecture of the system is right; the signposting within the system could be clearer.

Reader: 14. The documentation meets its reader where they are with extraordinary precision. One point off for the "you might want to" moments that Feynman and Zinsser also noted — ambiguity is a failure mode in technical writing that this documentation almost entirely avoids, and the moments where it doesn't are the panel's only Reader reservations.

Economy: 19. Near-ceiling. One point off for two or three parameter descriptions in the reference that could be shorter without losing precision.

---

## Flagged Innovations

**Innovation A — Purposeful voicelessness as Style excellence (White angle):** The Style dimension should score voicelessness-executed-perfectly as a top-band Style achievement on a par with distinctiveness-executed-perfectly. These are different achievements, not the same achievement at different levels of execution. The current Style anchor says "consistent, alive, and calibrated to form" — for technical writing, "alive" should be replaced by "transparent" or "invisible," because the excellence lies in the prose disappearing rather than in its presence. Candidate Style anchor addition for technical writing forms.

**Innovation B — The Style criterion for technical writing is distinct:** This is the central innovation from Work 0007. The Style dimension currently uses a single set of anchors for all forms. The top-band anchor already includes a note for technical documentation (Cluster A amendment: "sentences stripped of personality in exactly the right way"). But the anchor needs to go further: the criterion for technical writing Style is not "alive" but "correct and invisible." This is not a lower bar; it is a different bar.
