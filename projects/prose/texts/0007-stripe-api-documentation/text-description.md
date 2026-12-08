---
text: 0007-stripe-api-documentation
stage: text-description
form: technical-writing
rubric_version: v1.1
created: 2026-04-23
---

# Text Description: Stripe API Documentation (2023)

## Physical Facts

- **Author:** Stripe technical writing team (multiple authors, no individual attribution)
- **Published:** Stripe documentation website (docs.stripe.com), 2023
- **Reviewed text:** "Getting Started" guide (~2,000 words) + "Payments" API reference section (~1,500 words) = ~3,500 words total
- **Structure:** Two-tier progressive disclosure — tutorial (Getting Started) → reference (Payments API)
- **Told in:** Second person ("you") throughout; no authorial "I"; no named author

---

## Summary

**Getting Started Guide**

The guide opens by telling the developer what they will accomplish: by the end, they will have charged a credit card using a Stripe Payment Intent. No preamble; no background on Stripe's history or vision. The first action is: create a Stripe account. Then: install the Stripe library for your language. Then: create a Payment Intent. Each step has code examples in multiple programming languages, shown inline with the prose, not in separate sidebars.

The guide explains what each step does and what it produces. After creating a Payment Intent, the guide shows what the response object looks like. After completing a charge, the guide shows where to find the transaction in the Stripe Dashboard. Every action produces an immediate visible result; every result is shown in the documentation.

The guide does not explain what a payment gateway is, what tokenization means, or why Stripe is organized around "intents" rather than direct charges. This information is available elsewhere; this guide is for doing, not for understanding the architecture.

**Payments Reference Section**

The reference section begins at the practitioner level. It does not explain what a Payment Intent is — it specifies what the Payment Intent API does, what parameters it accepts, what it returns, and what errors it can produce. The structure is parameter-by-parameter: each field has its type, its description, and any constraints. Code examples show how to create a Payment Intent with various combinations of parameters.

The reference section assumes the reader has completed the Getting Started guide or equivalent experience. It is organized for look-up, not for reading in sequence. Any reference entry should be comprehensible in isolation.

---

## PROSE Encoding

### Purpose

The documentation has a purpose so clear it barely needs naming: to enable a developer to integrate Stripe payment processing. Every word in the documentation is in service of this purpose. Nothing decorates; nothing provides ambient context; nothing performs.

The purpose is served by the form: progressive disclosure, active second person, integrated code examples, feedback loops (showing the result of each action). The documentation does not claim to serve its purpose; it demonstrates the claim by being usable.

### Reader

The documentation meets its reader precisely where they are, which is different for each tier:

- **Getting Started reader:** has programming knowledge, has a Stripe account, does not know how Stripe's payment flow works. The guide assumes the programming knowledge (it does not explain what an API library is) and provides the Stripe-specific knowledge.
- **Reference reader:** has completed the Getting Started guide or equivalent; knows how Stripe's payment flow works; needs precise technical specifications.

This is the most precise Reader calibration in the project: not just "who is the reader?" but "who is the reader right now, in this specific tier of the documentation system?" Progressive disclosure is a Reader strategy — it answers the reader question not once for the whole text but continuously, as the reader's level of knowledge changes.

### Organization

The documentation's organization is progressive disclosure: tutorial before reference, simple before complex, doing before understanding. Within each tier:

**Getting Started:** chronological — each step follows the previous step in the actual order a developer would complete them. The organization mirrors the task.

**Reference:** alphabetical by endpoint and parameter within endpoint. The organization mirrors look-up behavior — developers searching for a specific parameter need to find it fast, not read to it.

These are different organizations serving different purposes. Neither is architectural in the essay sense; both are precisely calibrated to the reading behavior they expect from the reader.

### Style

The documentation has no style in the literary sense. It has style in the technical-writing sense: consistent, correct, invisible. The active second person is not a stylistic choice in the literary sense; it is a technical-writing convention that happens to be the right convention. The absence of metaphor is correct. The absence of qualifying adjectives is correct. The absence of authorial self is correct.

This is what the Cluster A amendment to the Style top-band anchor was written to describe: "for a deliberately impersonal form like technical documentation, sentences that have been stripped of personality in exactly the right way." The Stripe documentation is the test case for this language. The question is whether "stripped of personality in exactly the right way" is a Style achievement in the same sense that Baldwin's prophetic register is a Style achievement.

My assessment: yes, and the distinction matters. The Stripe documentation achieves purposeful voicelessness — the absence of voice as a deliberate formal achievement. This is not the failure to develop a voice; it is the successful execution of a style philosophy that holds that documentation should be transparent to its content. This is a distinct Style achievement, and it should score in the top band.

### Economy

The documentation is maximally economical in two different senses:

**Getting Started:** economical in the literary sense — every word earns its place; nothing is added for warmth, context, or narrative; the prose cuts to the action.

**Reference:** economical in the technical sense — complete, which means every parameter documented, every error state named, every constraint specified. The reference section appears dense because it must be dense; every piece of information serves a user who needs it.

These are different economies. The Economy dimension's criterion ("every word earning its place") applies to both but means different things in each tier.

---

## Key Formal Features for the Panel

1. **Purposeful voicelessness:** the absence of authorial personality as a deliberate formal achievement, not a failure to develop style.

2. **Progressive disclosure as Organization:** the documentation system answers the reader question continuously, not once; the organization mirrors the reader's changing knowledge state.

3. **Active second person throughout:** "you" as technical convention that functions as invitation without performing intimacy.

4. **Integrated code examples:** code is in the prose, not separated; this is a specific technical-writing choice with reader-experience implications.

5. **The first clean Copy Editor result:** the Copy Editor lens may find nothing to correct — the first time in the project.
