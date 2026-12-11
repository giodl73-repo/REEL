---
text: 0027-django-tutorial
stage: panel
reviewer: subject-expert
weight: 0.10
rubric_version: v1.4
created: 2026-04-23
---

# Panel Review: Subject Expert on Django Tutorial Part 1 (2023)

## Step 0 — Organization Mode

**Progressive disclosure with embedded teaching sequence.** The tutorial builds reader capability through a causally ordered sequence of commands. The subject expert assesses whether the commands are correct, whether the explanations are accurate, and whether the tutorial's picture of Django is honest.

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

The Django tutorial is accurate. The commands it gives will produce the stated outcomes on a standard Python installation. The explanations it provides are correct at the level of detail appropriate for a beginner tutorial. A professional Django developer would not be embarrassed to share this with a colleague.

**Accuracy of claims:**

- "django-admin startproject mysite" creates the stated directory structure. Correct.
- manage.py's described function is accurate for the development environment. Correct.
- The database configuration defaults (SQLite) are correct and appropriate for development. Correct.
- The migration description ("applies any necessary database migrations") is a slight simplification but not a misrepresentation. Acceptable.
- The development server warning ("never use in production") is honest and important. Correct.
- The server URL (127.0.0.1:8000) is correct. Correct.

**What the tutorial correctly omits for Part 1:**

The tutorial omits explanation of WSGI/ASGI (the server interface standard), the request/response cycle, middleware, and Django's internal architecture. These are all correct omissions for Part 1. A reader who understands all of these would not need the tutorial. A reader who is learning does not need them yet.

**What the tutorial might add without overloading:**

The tutorial mentions the virtual environment briefly but does not demonstrate its activation. For a beginner tutorial, showing the virtual environment activation once would be better than assuming the reader already knows to do it. This is the subject expert version of Feynman's virtual environment observation.

**The database section:**

The database configuration section accurately describes Django's database backend options (SQLite, PostgreSQL, MySQL, Oracle). For Part 1, this information is accurate but premature: the reader who is setting up their first Django project does not benefit from knowing that Oracle is supported. The section is truthful but not optimally targeted to Part 1's goal.

**Subject Expert conclusion:**

The Django tutorial is factually accurate, appropriately scoped for Part 1, and honest about what it is and what it is not showing. A practitioner would trust it. The minor issues (premature database options, virtual environment assumption) are pedagogical rather than factual.

**Score notes:**

Purpose 14, Organization 22, Economy 18 track the other reviewers' consensus. The subject expert does not find factual errors that would lower these scores. The docked points are for the pedagogical mismatches already identified by the other reviewers.
