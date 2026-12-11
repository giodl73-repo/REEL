---
text: 0027-django-tutorial
stage: panel
reviewer: white
weight: 0.20
rubric_version: v1.4
created: 2026-04-23
---

# Panel Review: E.B. White on Django Tutorial Part 1 (2023)

## Step 0 — Organization Mode

**Progressive disclosure with embedded teaching sequence.** The tutorial builds capability through action. Each step creates the state the next step requires. The organization is causally determined: you cannot run manage.py before manage.py exists.

## Score Table

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 14 | 15 |
| Reader | 14 | 15 |
| Organization | 22 | 25 |
| Style | 22 | 25 |
| Economy | 19 | 20 |
| **Total** | **91** | **100** |

---

## Review

The style question for this tutorial is the voice question: is the tutorial's warmth a style achievement or a style choice that costs it something?

The Stripe API documentation (0007) is cooler in register -- it is professional and precise and does not address the reader as "you" in a warm sense. It addresses the reader as an implementer. The Django tutorial addresses the reader as someone learning -- the "Let's learn by example" voice is inclusive and slightly encouraging. Is this appropriate for the form?

My answer: yes, and it is better calibrated than the Stripe documentation for the specific reader. A beginner tutorial is read by beginners who may feel intimidated. The Stripe documentation is read by professional developers implementing a specific API call. Different reader psychological states; different appropriate registers. The Django tutorial's warmth is purposeful, not decorative.

That said, the warmth is not uniform. The section on file structure shifts into a more encyclopedic register -- listing components and their functions without the warm explanatory voice that characterizes the better sections. This is a tonal inconsistency that slightly disrupts the register. A good technical prose style is consistent; this one wavers.

**On Purpose:**

Fourteen. The tutorial achieves its purpose. One point docked for the sections that slightly exceed the part's scope.

**On Reader:**

Fourteen. The beginner programmer is well-served. The register correctly implies that confusion is expected and normal. One point docked for the virtual environment assumption.

**On Organization:**

Twenty-two. The capability sequence is right. Three points docked for the file structure and database sections. The tutorial's organization is at its strongest in the command-dense sections and at its weakest in the description-dense sections -- which is, precisely, the teaching-vs-describing distinction.

**On Style:**

Twenty-two. The warm instructional voice ("Let's," "you," direct address) is correctly calibrated for a beginner tutorial. Three points docked for the register inconsistency between the warm sections and the encyclopedic sections. The best technical documentation maintains a consistent register throughout; this tutorial does not quite achieve that.

**On Economy:**

Nineteen. The tutorial is economical in its command-dense sections. One point docked for the file structure and database sections which extend beyond Part 1's immediate requirements.

**On purposeful voicelessness vs. purposeful instructional voice:**

The Cluster F note (purposeful voicelessness) says that in technical and functional writing forms, the absence of a distinguishable authorial voice IS the stylistic achievement. The Django tutorial has more voice than the Stripe documentation. Is this a violation of the purposeful voicelessness criterion?

I think it is not. The Cluster F note describes a style achievement that is appropriate for functional writing where the writer's job is to serve the reader's task without friction. A beginner tutorial has a different relationship with the reader: the reader is learning, and learning involves encouragement, acknowledgment of difficulty, and reassurance. The Django tutorial's slight warmth serves the learning relationship. It is not in violation of purposeful voicelessness because it is purposefully warm rather than accidentally personal.

This suggests a refinement to the Cluster F criterion: purposeful voicelessness is the correct criterion for documentation that serves a reader performing a task they already know how to approach. For documentation that teaches a reader to approach a task for the first time, a more warmer but equally purposeful register may be appropriate. The register serves the reader's state, not the writer's personality.
