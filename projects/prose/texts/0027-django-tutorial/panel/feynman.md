---
text: 0027-django-tutorial
stage: panel
reviewer: feynman
weight: 0.30
rubric_version: v1.4
created: 2026-04-23
---

# Panel Review: Richard Feynman on Django Tutorial Part 1 (2023)

## Step 0 — Organization Mode

**Progressive disclosure with embedded teaching sequence.** Each step builds reader capability, not merely reader knowledge. The tutorial cannot be started from step 4; you must have completed step 3's command for step 4 to make sense. This is a distinct variant of progressive disclosure — it is not just information layered in order of complexity, it is capability layered in order of dependency. You cannot have the server running until you have created the project. The organization is governed by causal dependency in the reader's capability state, not by information complexity.

## Score Table

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 14 | 15 |
| Reader | 14 | 15 |
| Organization | 23 | 25 |
| Style | 21 | 25 |
| Economy | 19 | 20 |
| **Total** | **91** | **100** |

---

## Review

Here is my test for this tutorial. Before reading it, I don't know how to create a Django development environment. After following every step in Part 1, do I have a working server? Yes. Completely. The server runs. I can see it in the browser. That is the test of teaching. The tutorial passes the test.

This is what I mean by "can the reader perform the task?" as the Purpose criterion for instructional documentation. Not "does the reader understand Django?" — that comes later, across seven parts of a tutorial, across months of practice. Part 1's purpose is narrow and achievable: give the reader a working server. Every sentence in Part 1 either advances the reader toward that server or does not belong there.

Let me test the second part of that claim — that every sentence advances the reader toward the server.

The tutorial begins with "Let's learn by example." Then a command. The command creates the project. This is correct: begin with the first action, not with a description of Django's architecture. The reader does not need to know Django's architecture to create a project. They need to run the command.

Does every sentence pass the advancement test? Mostly yes, with two exceptions.

The first exception: the section describing the file structure created by "django-admin startproject" is more descriptive than necessary for Part 1's goal. The reader who has just created the project does not need to understand what every file does before moving to the next step. They need to know which file to open next. The description of the file structure teaches taxonomy (knowing the names of things) rather than capability (being able to do the next thing). This is the teaching-vs-describing distinction: the file structure description is describing, not teaching.

The second exception: the database configuration section explains more about database backends than the reader needs for Part 1. The default configuration works without modification. The reader who gets lost in database configuration options has been slowed by information that serves Part 4 (which covers databases in depth) rather than Part 1.

These are minor exceptions in an otherwise excellent pedagogical document. They do not significantly impair the reader's ability to reach the working server.

**On Purpose:**

Fourteen. The purpose — give the reader a working Django development server — is achieved. Every reader who follows Part 1's instructions without errors has a server. This is a complete purpose achievement.

One point docked for the exceptions noted above. The purpose would be more purely served if the file structure description were deferred to Part 2, where the reader has more context for it, and if the database configuration discussion were limited to "leave this at default for now."

**On Reader:**

Fourteen. The reader is a programmer who knows Python but has not used Django. The tutorial correctly assumes Python knowledge (it does not explain what a Python module is) and correctly assumes Django ignorance (it explains what "manage.py" does). The calibration is accurate.

One point docked for one moment of assumed knowledge: the tutorial briefly mentions "virtual environments" without explaining what they are or why the reader should use one. For the target reader (beginner Django developer), this is a reasonable assumption (Python developers know virtual environments), but a reader new to Python would be lost here.

**On Organization:**

Twenty-three. The capability-first sequence is exactly right. The tutorial cannot be started from step 4. Each step's command creates the precondition for the next step's command. This is causally constrained organization — the strongest form of progressive disclosure. Two points docked for the file structure description section, which is taxonomic (describing what things are called) rather than causal (creating the precondition for the next step).

**On Style:**

Twenty-one. The tutorial is warmer than Stripe API documentation (0007) — it uses "Let's" and addresses the reader directly. This warmth is appropriate for a beginner tutorial where the reader may feel intimidated. The voicelessness is purposeful but not extreme; the human presence in "Let's learn by example" is a pedagogical choice, not a style failure.

Four points docked because the tutorial's prose between commands is occasionally more explanatory than it needs to be. Some passages describe what Django does in terms that the reader cannot verify and does not need to act on. The explanatory prose should be as minimal as the commands; in several places it is not.

**On Economy:**

Nineteen. The tutorial's economy is measured primarily in friction — how much confusion does each sentence create versus how much capability it delivers? By this measure, the tutorial is highly economical. The command-dense sections have near-zero friction: run this command, see this output, proceed to next command. The more explanatory sections (file structure, database options) create friction without proportional capability delivery.

One point docked for friction in the file structure section.

**On Cluster M — teaching vs. describing confirmed:**

This tutorial confirms Cluster M. The teaching-vs-describing distinction (Innovation 105, Work 0024) is real, and this tutorial is a clear case of teaching: the reader performs the task after reading. The contrast with Work 0024 "How to Read a PROSE Panel Summary" is instructive: Work 0024 described how to read a PROSE summary (giving the reader a procedure to follow), but the reader who didn't have a PROSE summary in front of them couldn't verify that they had "done it." This tutorial gives the reader a verifiable outcome (a running server) that exists independently of the tutorial.

Cluster M criterion confirmed: for instructional documentation, "can the reader perform the task after reading?" is the correct Purpose criterion. The Django tutorial passes this test completely.

The variant this text adds: **capability-first organization** — organizing the tutorial around the reader's capability state rather than around information complexity. Each step creates a new capability (project exists; database configured; server running) that is the precondition for the next step. This is more constrained than simple progressive disclosure because the sequence is causally determined, not just pedagogically appropriate.
