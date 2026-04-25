---
text: 0007-stripe-api-documentation
reviewer: feynman
weight: 0.30
rubric_version: v1.1
created: 2026-04-23
---

# Feynman Reviews Stripe API Documentation

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 15 | 15 |
| Reader | 14 | 15 |
| Organization | 24 | 25 |
| Style | 22 | 25 |
| Economy | 19 | 20 |
| **Total** | **94** | **100** |

---

This is honest documentation, and honest documentation is rare. The test I always apply: if I didn't already know how to use this, would I understand it from reading? The answer here is yes. I have used this test before — it is the same test I apply to explanations in physics lectures, in journal articles, in textbooks. Most of them fail it. This one passes.

The Getting Started guide is exactly the right genre. It tells you what you are going to accomplish, then walks you through accomplishing it, then shows you the result. Step by step. Code example for each step. What the response looks like. Where to find it in the dashboard. Every action produces a visible result. This is how I would want to be taught anything. This is how my Feynman Technique works in documentation form: if you can follow the instructions without getting stuck, the explanation is correct.

Purpose: 15. The purpose is to enable a developer to integrate Stripe payment processing. This purpose is served precisely and completely. I give 15 because there is no gap between purpose and execution.

Reader: 14. The progressive disclosure is correctly designed — the Getting Started guide assumes programming knowledge and provides Stripe-specific knowledge; the reference section assumes both. I dock one point for the Getting Started guide's assumption that the reader knows what an API library is without any explanation. This is likely correct for the intended audience (professional developers), but there is one moment in the guide where a slightly more junior developer might stumble. One moment. Otherwise the reader calibration is excellent.

Organization: 24. Progressive disclosure is the right organization for a documentation system. The Getting Started guide organized chronologically (mirroring the task); the reference section organized for look-up. These are different organizations serving different purposes, and they are both right. I dock one point for the reference section, which is organized alphabetically by parameter in a way that is correct for look-up but does not always group related parameters in the way that would make the architecture of the API most visible to someone building a mental model.

Style: 22. The voicelessness is correct. Personality in documentation is an obstacle, not a virtue — it adds noise between the reader and the information they need. The second person "you" is the right default. The active voice is the right default. Three points off not for failures of voicelessness but for two or three moments in the Getting Started guide where the prose softens ("you might want to..." instead of "use...") in ways that introduce ambiguity. Ambiguity in documentation has a cost: the developer reading at midnight does not want "might want to"; they want "do this."

Economy: 19. The Getting Started guide is maximally economical. The reference section is complete, which is a different kind of economy — not cutting to minimum but including everything necessary. Both are right. One point off for two parameter descriptions in the reference section that are slightly redundant with each other — they say the same thing in slightly different words rather than cross-referencing.

One thing I want to name as a finding: this documentation acknowledges what can go wrong. The error states are documented. The failure modes are named. This is scientific honesty applied to technical writing: you must not only tell the developer what happens when everything works; you must tell them what happens when it doesn't. Most documentation does not do this as well as Stripe does. This is a formal virtue worth naming.

---

## Flagged Innovations

**Innovation A — Purposeful voicelessness as Style achievement:** The absence of authorial personality is the correct style choice for this form, and it is executed with precision. This is not the failure to develop a style; it is the execution of a style philosophy. The Style dimension's Cluster A amendment already notes this ("for a deliberately impersonal form like technical documentation, sentences that have been stripped of personality in exactly the right way"). This text confirms that the amendment language is correct and sufficient.

**Innovation B — Acknowledging failure modes as a form of honesty:** Documentation that names what can go wrong, what errors mean, and how to handle them is more honest than documentation that only describes the success path. This is the Feynman principle applied to technical writing: honest documentation reports everything the user needs, including the things the user would prefer not to need. The Reader dimension should note that technical writing's top band requires documentation of failure states, not just success states.
