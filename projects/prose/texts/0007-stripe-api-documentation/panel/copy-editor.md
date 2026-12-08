---
text: 0007-stripe-api-documentation
reviewer: copy-editor
weight: 0.15
rubric_version: v1.1
created: 2026-04-23
lens: true
---

# Copy Editor Reviews Stripe API Documentation

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | — | 15 |
| Reader | — | 15 |
| Organization | — | 25 |
| Style | 24 | 25 |
| Economy | 19 | 20 |
| **Total** | **43/45** | **45** |

*Note: Copy Editor lens scores Style and Economy only.*

---

I have reviewed all the preceding texts in this project and found sentence-level issues in each of them. This is the first text where I have found almost nothing to correct.

I will record what I found, because what I found is precise enough to be useful:

**Style observations:**

- Hyphenation is consistent throughout (two-word modifiers before nouns are consistently hyphenated; standalone uses are consistently not). This is correct and rare — most technical documentation is inconsistent.
- Subject-verb agreement is correct throughout, including in complex constructions with intervening clauses.
- The "that/which" distinction is observed correctly: restrictive clauses use "that"; non-restrictive clauses (rare in technical writing) use "which." Consistent.
- Pronoun reference is always clear. In highly technical prose with many pronouns and object references, this is a significant achievement.
- Active voice throughout. No passive constructions that hide agency. One borderline case ("The payment is created" appears twice in the reference section) but in both cases the passive is defensible because the agent (the API) is understood from context and would be redundant to state.

**Economy observations:**

- "In order to" appears twice. It should be "to" in both cases. This is the only consistent Economy failure in the text.
- One sentence in the reference section: "This field is required if payment method types other than card are specified." This is correctly precise but could be written more cleanly: "Required unless payment_method_types is ['card']." The original is not wrong; the revision is tighter.

**The finding:**

The Copy Editor lens finds two minor Economy issues ("in order to" appearing twice; one sentence that could be tighter) and one borderline passive-voice usage in the reference section. There are no grammar errors, no punctuation inconsistencies, no pronoun-reference failures, no subject-verb disagreements, and no register inconsistencies.

This is the first text in this project where the Copy Editor lens finds nothing that would be called a correction. The two Economy issues and the borderline passive are observations, not corrections.

Style: 24. The one point off is for the borderline passives and "in order to" appearances, which are minor but not zero.

Economy: 19. One point off for "in order to" and the sentence that could be tighter.

---

## Flagged Innovations

**Innovation A — The first clean Copy Editor result:** This is the first text in the project where the Copy Editor lens finds no corrections. This is itself a finding about the form: professional technical writing, subject to review processes that include technical review, copy editing, and user testing, can produce prose that the copy editor lens cannot improve. This suggests that technical writing's quality ceiling — achieved by systematic process — is different from literary writing's quality ceiling — achieved by individual craft. Candidate note for the PROSE forms documentation.

**Innovation B — "In order to" as a technical writing specific issue:** The phrase "in order to" appears in otherwise clean technical prose, suggesting it is a specific copy-editing failure mode in technical writing that survives review processes more often than other issues. This is an observation about where technical writing's copy-editing process is typically weakest, not about this text specifically.
