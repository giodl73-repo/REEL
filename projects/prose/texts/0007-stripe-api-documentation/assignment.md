---
text: 0007-stripe-api-documentation
stage: assignment
form: technical-writing
review_type: canonical-import
historical_author: Stripe technical writing team
historical_date: 2023
author: claude
rubric_version: v1.1
created: 2026-04-23
---

# Assignment: Stripe API Documentation (2023)

**Review type:** Canonical import — the text is a published, publicly available documentation corpus and cannot be revised by this panel. The panel reviews as literary-critical act, not as editorial act. Scores inform rubric development, not authorial revision.

---

## Subject

The reviewed text consists of selected pages from Stripe's public API documentation (2023 edition): specifically the "Getting Started" guide (approximately 2,000 words) and the "Payments" reference section (approximately 1,500 words). Stripe's documentation is widely cited in technical writing communities as the standard against which API documentation is measured.

The Getting Started guide assumes nothing: it walks a developer from "you have a Stripe account" to "you have charged a credit card" in the minimum number of steps, explaining each step at the level of someone who has never used Stripe before. The Payments reference section assumes everything: it provides precise technical specifications for the Payment Intent API, using terminology established in the Getting Started guide and requiring practitioner-level knowledge of payment processing concepts.

Key properties of the documentation:
- Every sentence does exactly one thing
- Progressive disclosure: the Getting Started guide is for beginners; the reference section is for practitioners
- Code examples are integrated into prose — not separated into sidebars
- Active voice throughout; no passive constructions
- The reader is always "you": "You'll use the Stripe Dashboard to track payments"
- Feedback loops: every action has an immediate visible result shown in the docs
- No voice: the writing has been stripped of authorial personality in exactly the right way

---

## Audience

**Getting Started guide:** A developer who has decided to integrate Stripe but has not yet done so. They have programming knowledge but may not be familiar with payment processing concepts. They need to succeed at a specific task (charge a credit card) and need the documentation to hold their hand through the first time.

**Reference section:** A developer who is integrating Stripe and needs precise technical specifications. They know what they're doing; they need accurate, complete information fast. They do not need encouragement or orientation; they need specifications.

**The two audiences are not the same**, and the documentation is correctly designed to serve both differently. This is progressive disclosure: the documentation system provides the right information to the right reader at the right level of assumed knowledge. This is the text's most important structural feature.

**The tension:** Technical writing has an unusual Reader situation. The documentation does not try to be accessible to non-developers — it assumes programming knowledge as a baseline. But within that constraint, it meets developers where they are. The question for the panel is whether "meets its reader where they are" means the same thing in technical writing as it does in literary writing.

---

## Form

**Technical writing** — specifically API documentation, the reference and tutorial writing that enables practitioners to use a technical system.

Technical writing's formal grammar is different from all other forms in this project:
- **No authorial voice:** the documentation deliberately eliminates personality; the authorial self is not a virtue here
- **Purposeful voicelessness:** the absence of voice is not a failure to achieve voice but a specific stylistic achievement — the right tool for this form
- **Progressive disclosure as organizational principle:** the documentation system is organized by assumed knowledge, from beginner to expert
- **Completeness as a form of Economy:** the reference section is dense with information because every piece of information is needed by the reader who is consulting it
- **Active second person as default:** "you" does the work of invitation without warmth — it addresses the reader directly and precisely without performing intimacy

The central rubric question this text surfaces: the Style dimension currently rewards "voice that is consistent, alive, and calibrated to the form." The top-band anchor adds the Cluster A amendment: "for a deliberately impersonal form like technical documentation, sentences that have been stripped of personality in exactly the right way." This text is the test case for that amendment language. Does the Style dimension, as currently written, score this correctly?

---

## Constraints

1. **The text is published.** Stripe's documentation team cannot be revised by this panel.

2. **No single author.** Stripe's documentation is written by a team. The panel treats it as a unified text for purposes of evaluation.

3. **The panel cannot recommend revisions.** Design recommendations directed at the PROSE rubric.

4. **The Copy Editor should find nothing.** The text is produced by professional technical writers with editorial processes. If the Copy Editor finds no sentence-level improvements, this is itself a finding — the first time in the project that the Copy Editor lens finds nothing to correct.

5. **The Subject Expert should audit technical accuracy.** Payment processing concepts, API conventions, and code example correctness should be assessed.

---

## Open Questions

**1. Does the Style dimension score purposeful voicelessness correctly?**

The current Cluster A amendment to the Style top-band anchor explicitly names technical documentation: "for a deliberately impersonal form like technical documentation, sentences that have been stripped of personality in exactly the right way." Does the Stripe documentation meet this criterion? And is the criterion itself correct — is the absence of voice a Style achievement in the same sense that a distinctive voice is a Style achievement?

**2. Is "no style" the highest style for this form?**

White will note that the documentation has no voice — it is precisely crafted to have no voice, which is the correct choice for this form. But does "no voice" score 25/25 on Style, or is it a different criterion altogether? The panel must address whether the Style dimension can accommodate both maximum voice (Baldwin, Didion) and maximum voicelessness (Stripe) in the same top band.

**3. What does Economy mean when completeness is required?**

The reference section must be complete — every field, every parameter, every error state must be documented. Omitting information is an Economy failure with real user costs (confusion, broken integrations, support requests). But the Economy dimension asks "is every word earning its place?" — a criterion that assumes the writer has chosen what to include. In technical writing, the writer does not choose whether to include a parameter definition; they must include it.

**4. Can the Copy Editor find anything?**

This is an empirical question the panel must answer. If the answer is no, this is itself an innovation: it implies that professional technical writing processes (technical review, copy editing, user testing) can produce prose that the Copy Editor lens cannot improve.
