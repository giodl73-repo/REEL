---
text: 0027-django-tutorial
stage: panel
reviewer: copy-editor
weight: 0.15
rubric_version: v1.4
created: 2026-04-23
---

# Panel Review: Copy Editor on Django Tutorial Part 1 (2023)

## Step 0 — Organization Mode

**Progressive disclosure with embedded teaching sequence.** The tutorial's organization is governed by the reader's capability state. Each step creates the precondition for the next.

## Score Table

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 13 | 15 |
| Reader | 13 | 15 |
| Organization | 22 | 25 |
| Style | 21 | 25 |
| Economy | 18 | 20 |
| **Total** | **87** | **100** |

---

## Review

The copy-editing yield on the Django tutorial is higher than on the Stripe API documentation (0007) or the Ogilvy/DDB advertisements (0021, 0025). Professional open-source documentation produced by community consensus has a higher copy-editing yield than either professional technical documentation (Stripe) or professionally reviewed advertising (Ogilvy, DDB). This is expected: the mechanism differs. Stripe's low yield comes from systematic professional process. Django's higher (but still low) yield comes from community review, which catches most but not all copy issues.

Specific findings:

**Register inconsistency.** The tutorial shifts between "Let's" (inclusive first person plural) and direct imperative ("Run this command") without a stable choice between them. The register choice is not wrong in either form, but the inconsistency is a copy-level issue that a style guide decision would resolve.

**Tense shifting.** Some explanatory passages use present tense; others use future tense. "This creates a project directory" vs. "This will create a project directory." Both are correct; the inconsistency is a copy issue.

**Sentence-level clarity.** A few explanatory sentences between commands could be tightened. "The development server is an important tool for development, as it allows you to run the server locally" contains the word "development" twice and could be simplified.

**Code formatting.** Consistent throughout -- code blocks are correctly formatted, commands are clearly distinguished from prose. No issues.

**What I did not find:** Grammatical errors. Subject-verb disagreements. Pronoun reference problems. The prose is clean in the standard sense.

**Conclusion:**

The Django tutorial has slightly more copy-editing yield than the project's other technical-writing texts, which reflects the difference between community-reviewed open-source documentation and professionally produced documentation. This is a pattern finding, not a criticism: the tutorial is well-maintained and the issues I found are minor and correctable. No error rises to the level of significantly impeding the reader's ability to follow the tutorial.

**Score notes:**

Purpose 13 and Reader 13: defer to substantive reviewers on purpose and reader assessment; I add one point of skepticism from the copy-editing perspective (the register inconsistency slightly affects reader calibration). Economy 18: the sections that Feynman and Zinsser flag as taxonomic rather than capability-building also show up here as slightly padded at the sentence level.
