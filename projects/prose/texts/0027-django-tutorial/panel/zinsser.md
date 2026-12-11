---
text: 0027-django-tutorial
stage: panel
reviewer: zinsser
weight: 0.25
rubric_version: v1.4
created: 2026-04-23
---

# Panel Review: William Zinsser on Django Tutorial Part 1 (2023)

## Step 0 — Organization Mode

**Progressive disclosure with embedded teaching sequence.** The tutorial advances the reader by building capability, not by building knowledge. Each step gives the reader something new they can do. The prose between steps exists to make the doing comprehensible; it does not exist for its own sake.

## Score Table

| Dimension | Score | Max |
|-----------|-------|-----|
| Purpose | 14 | 15 |
| Reader | 14 | 15 |
| Organization | 22 | 25 |
| Style | 21 | 25 |
| Economy | 18 | 20 |
| **Total** | **89** | **100** |

---

## Review

I am going to apply my standard test to each section of this tutorial: does this section advance the reader toward the goal? The goal is a running Django development server.

Section 1: Creating a project. Command, output, explanation of what was created. Yes, this section advances the reader.

Section 2: File structure overview. Six files listed and described. Does this advance the reader toward the running server? Partially. The reader needs to know that manage.py exists (they'll use it in the next section) but does not immediately need to know what settings.py, urls.py, asgi.py, and wsgi.py do. The file structure description is describing what things are called rather than teaching what to do with them.

This is my clutter test applied to technical writing: is this section doing real work toward the goal, or is it filling space between the creation command and the server-start command? I think it is doing partial work — the reader should know what manage.py is — but the section is longer than the real work requires.

Section 3: Development server. "Let's verify your Django project works." Command. Server output. Verification instruction. Yes — this section advances the reader and is exactly the right length.

Section 4: Database configuration. Long section on database backends, TIME_ZONE, installed apps. Is all of this necessary to get a running server? No. The default configuration works without modification. The reader who follows the tutorial can skip this section and still have a running server. This is the Economy failure in technical writing: not words that are individually unnecessary, but sections that are not advancing the reader's capability.

**On Purpose:**

Fourteen. The purpose is achieved: the reader who follows the tutorial has a server. One point docked for the sections that are not fully advancing the reader toward that purpose.

**On Reader:**

Fourteen. The calibration is good. The tutorial correctly assumes a programmer who is new to Django. It doesn't explain Python; it does explain Django-specific concepts as they arise. One point docked for the virtual environment assumption (Feynman also notes this).

**On Organization:**

Twenty-two. The capability-first sequence is correct; the exceptions (file structure, database options) create organizational detours. Three points docked.

**On Style:**

Twenty-one. The tutorial's "Let's learn by example" voice is appropriate and human. Four points docked for sections where the style becomes more encyclopedic — listing options the reader doesn't need for Part 1's goal.

**On Economy:**

Eighteen. Two points docked for the sections that don't advance the reader's capability. This is the technical-writing version of clutter: not filler words, but filler sections — sections that exist because the information is relevant to Django in general rather than because it advances the reader's capability in Part 1 specifically.

**On what technical-writing Economy means:**

I want to distinguish Economy-by-friction (Feynman's metric) from what I'd call Economy-by-advancement. Feynman asks: does this sentence create confusion? I ask: does this paragraph advance the reader toward the goal? Both metrics catch different problems.

The file structure section is not confusing (Economy-by-friction is okay) but it is not fully advancing the reader either (Economy-by-advancement fails). A section can be clear and still be unnecessary. The Django tutorial has several of these — clear sections that are not strictly advancing the capability the tutorial is building.

The most economical technical tutorial is one where every section is both clear AND necessary for the reader's progression. The Django tutorial is mostly this; the file structure and database sections fall slightly short.
