---
text: 0012-apple-hig
stage: text-description
form: technical-writing
rubric_version: v1.2
created: 2026-04-23
---

# Text Description: Apple Human Interface Guidelines (2023)

## Physical Facts

- **Author:** Apple Inc. (corporate authorship; no individual byline)
- **Published:** Apple Developer Documentation, 2023
- **Length:** approximately 2,500 words across "Accessibility" and "Buttons" sections
- **Structure:** progressive disclosure — overview, then platform-specific guidance, then implementation specifics

---

## Summary

**"Accessibility" section:** Opens with the principle (make your app accessible to everyone), then defines the four accessibility domains (visual, auditory, motor, cognitive), then provides specific guidance for each platform (iOS, macOS, watchOS). Subsections address VoiceOver, Dynamic Type, Reduce Motion, and color contrast. Each subsection follows the same pattern: what the feature is, what developers should do, what to avoid.

**"Buttons" section:** Opens with what a button is and does, then addresses sizing, labeling, placement, and state communication. Platform-specific variations follow the general guidance. Each subsection gives specific values where relevant (minimum touch target: 44×44 points on iOS).

The prose throughout is clean, direct, and impersonal. No authorial personality. No rhetorical gesture. Several "Always ensure…" constructions. Specific numerical values where they exist. Analogies to physical-world interactions where they clarify digital behavior.

---

## PROSE Encoding

### Purpose

To enable developers to build accessible, well-designed interfaces. The purpose is achieved: a developer reading either section knows what to do and why. The HIG is prescriptive where prescription is warranted (minimum touch targets) and principled where principles are more useful than rules.

### Organization

**Organization mode: progressive-disclosure.** Each section establishes the principle, then the practice, then the specifics. A developer who reads only the overview understands the goal; a developer who reads the subsections understands the implementation. The document never requires the reader to hold more than they can hold. This is the same mode as Stripe (0007).

### Style

Purposeful voicelessness — the same phenomenon as Stripe. The difference: Apple's HIG has "Always ensure…" and "Never place…" constructions that Stripe replaces with direct imperatives. These are not errors; they are the HIG's form of prescriptive emphasis. But they are slightly less economical than Stripe's direct statement.

### Economy

High but not Stripe-level. The "Always ensure…" constructions add one word per sentence without adding precision. The rest of the prose is clean. Second-highest technical writing Economy in the project.
