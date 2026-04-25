---
slug: technical-writing
name: Technical Writing
primary_personas: [zinsser, feynman, white]
adjacent_forms: [science-writing, reference-documentation, user-manual]
canonical_texts: [0007-stripe-api-documentation]
---

# Technical Writing

## Origin and Claim

Technical writing descends from the user manual tradition — military manuals, engineering specifications, instructional texts — which evolved through the software era into product documentation and developer experience. Its founding claim distinguishes it from all other prose forms: the writing is not the point. The user's ability to accomplish a task is the point, and writing is successful to the extent that it becomes invisible — that the user passes through it to the task without noticing the prose.

This is an inversion of the literary tradition's claim. The literary tradition asks the reader to notice the writing — its voice, its precision, its form. Technical writing asks the reader to forget the writing the moment it has served its purpose. Excellence in technical writing is not "wonderful prose" (though clarity and elegance are required); it is "the user succeeded and did not think about the documentation at all."

Technical writing's historical evolution tracks the shift from expert-to-expert documentation (the mid-century engineering manual, which assumed the reader was a specialist) to expert-to-user documentation (the contemporary product document, which assumes the reader is a motivated non-specialist who needs to accomplish a specific task). Stripe's API documentation is the landmark example of the latter: documentation built for developers who may not be API specialists, layered to provide exactly the right information at every stage of the user's engagement.

## Conventions

### Progressive disclosure
Technical documentation is organized by assumed knowledge, not by logical sequence or narrative arc. The reader who is just beginning needs a different document than the reader who knows what they are doing and needs a reference. Progressive disclosure serves both:
- **Getting Started:** Assumes nothing. Every term is defined at first use; every action has an immediate visible result; every task is broken into the smallest possible steps. The goal is a successful outcome in the reader's first session.
- **Guides:** Assumes the reader can follow Getting Started; extends into common patterns and more complex tasks. Some technical vocabulary is already established.
- **Reference:** Assumes the reader knows the system and needs authoritative information quickly. Comprehensive, searchable, with no explanatory prose that slows access to information.

The failure mode is mismatched disclosure — Getting Started material in a Reference document (which condescends to experienced users) or Reference material in a Getting Started guide (which abandons new users before they begin).

### Second person throughout
Technical documentation is addressed to "you" — the user performing the action. Not "the developer" or "users should" or "one can configure." The second-person voice is not informal; it is functional. It locates the action in the reader's hands and removes the ambiguity of third-person agency.

### Active voice
Every step is a command: "Click the button." "Paste the API key." "Run the command." Not "the button should be clicked," "the API key is pasted," "the command is run." Active voice makes the actor clear (the reader) and the action unambiguous.

### Code examples integrated into prose
In technical documentation for software systems, code is not supplementary to the prose — it is the primary content. The prose exists to set up, explain, and follow up on the code. A code example without prose context is incomplete; prose that promises code and doesn't deliver it is dishonest. Every action that involves code must include working, copyable code.

### Every action has an immediate visible result
This is the UX principle that makes documentation trustworthy: after the user completes each step, they know whether they have succeeded or failed before moving to the next step. Documentation that asks the reader to complete multiple steps before any feedback is possible has transferred the error-detection burden from the documentation to the user.

## Purposeful Voicelessness as Style Achievement (Cluster F Candidate)

Technical writing's Style excellence is not literary excellence. The criterion, identified in work 0007 by three independent reviewers (Feynman, Zinsser, White — Innovations 35, 36, 37), is "correct and invisible": prose that serves its content without obstruction and without drawing attention to itself.

This is a distinct Style achievement, not a Style failure or a Style absence. The criterion is not "is this prose alive?" (the literary question) but "does this prose serve its content without obstruction?" (the technical question). A voice that is noticed — however elegant — is a voice that has not done its job. A voice that the user passes through without noticing, because it has given them exactly what they needed in exactly the way they needed it, has achieved technical writing's specific Style excellence.

**Cluster F candidate:** Purposeful voicelessness was identified in work 0007 by three independent reviewers (Innovations 35, 36, 37). One text, three identifications. Awaiting second-text confirmation before ratification.

**Implications for scoring:** The Style top band in the rubric includes Amendment v1.1 language: "for a deliberately impersonal form like technical documentation, sentences that have been stripped of personality in exactly the right way." This language covers purposeful voicelessness at the general rubric level. The Cluster F amendment, if ratified, would add criterion specificity: "the criterion is not 'alive' but 'correct and invisible'; a technical writing Style score in the top band requires that the prose serves its content without obstruction and without drawing attention to itself."

**The economy mechanism difference (Innovation 38):** Technical writing achieves economy through systematic iteration — user testing, failure data, iterative revision based on what users cannot accomplish. Literary writing achieves economy through revision by judgment. Both produce "every word earning its place" but by different mechanisms. This has implications for how the Economy dimension interprets results in technical writing: the clean copy-edit result in work 0007 (first clean copy-edit result in the project — Innovation 39) was a consequence of systematic process, not individual craft. The distinction between these two economy mechanisms may warrant a note in the Economy dimension's anchor for technical writing.

## What Success Looks Like

A successful technical documentation piece produces one outcome: the user accomplishes the task. Not "the user understands the documentation," not "the user appreciates the explanation," not "the user finds the documentation clear" — the user accomplishes the task. If the documentation is well-written and the user does not accomplish the task, the documentation has failed. If the documentation is clumsy but the user accomplishes the task, the documentation has at least partially succeeded (and the clumsiness may become a problem in the next session, when the user has a different task and needs to navigate the same prose again).

The test: can a motivated user with no prior knowledge of the specific system, working through the Getting Started documentation, achieve a successful outcome in their first session? This is a behavioral criterion, not a prose quality criterion — and it is the right criterion for this form.

## Canonical Exemplars (PROSE project)
- 0007 Stripe (93.7): Stripe API documentation — founding canonical import for the technical writing form; progressive disclosure as Organization (Cluster D Mode 5); purposeful voicelessness as Style (Cluster F seed); systematic economy identified

## Forbidden Moves

- **Passive voice ("it can be configured to..."):** "It can be configured" tells the reader nothing about who configures it, when, or how. Technical documentation requires active voice with named actors. The passive voice in documentation is not modesty; it is evasion of the responsibility to tell the reader what to do.
- **Jargon without definition at first use:** Technical terms earn their use by the precision they provide. A technical term introduced without definition excludes the reader the document is supposed to serve and can only be justified if the term has been defined in an immediately preceding section.
- **Context buried inside procedures:** The reader who needs to understand why they are doing a step cannot receive that context mid-step. Context — what this procedure accomplishes, when to use it, what its preconditions are — belongs before the procedure, so the reader can decide whether to proceed before investing effort.
- **No example code:** Documentation that describes what code should do without showing what it looks like does not serve its reader. In technical writing for software systems, there is no substitute for a working example.
- **Documentation that tells instead of showing:** "The API returns a JSON object containing the payment details" tells the reader what happens. A code example showing the actual JSON response, with all fields present and annotated, shows it. In technical writing, showing is not a stylistic preference — it is the more useful form of instruction, and preference for telling is a failure of Reader calibration.

## Adjacent Forms

- **Science writing:** Both serve readers who need accurate information about a specialized domain. They differ in purpose: technical writing produces accomplished tasks; science writing produces genuine understanding. Technical writing suppresses voice; science writing uses voice as explanation. Technical writing's measure of success is behavioral; science writing's is cognitive.
- **Reference documentation:** Technical writing includes reference documentation as a mode (the Reference tier of progressive disclosure), but reference documentation alone is not technical writing — it lacks the onboarding and guidance tiers that technical writing proper requires. A complete technical writing system includes getting-started, conceptual, tutorial, how-to, and reference documentation.
- **User manual:** The historical predecessor to contemporary technical writing. The user manual tradition (instruction booklets, operator's guides) shares technical writing's second-person voice and active-step conventions but predates the systematic layering and user-testing iteration that contemporary technical writing practice requires. The Stripe documentation is to the user manual as the New Journalism is to the newspaper dispatch.
