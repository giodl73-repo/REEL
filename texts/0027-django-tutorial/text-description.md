---
work: 0027
slug: 0027-django-tutorial
---

# Text Description: Django "Writing your first Django app, Part 1" (2023)

## The Text

The Django project's official beginner tutorial, Part 1 of 7. Available at docs.djangoproject.com/en/stable/intro/tutorial01/. Approximately 2,500 words. Written and maintained by the Django Software Foundation and a community of contributors.

The tutorial's stated goal for Part 1: at the end of Part 1, the reader will have a working Django development server running a polls application. This is a specific, verifiable, observable goal. The reader either has a running server or does not.

## The Tutorial's Method

The tutorial is organized around imperatives. Every section contains a command to run, a file to open, or code to write. The reader does not understand Django before performing the tutorial; they understand it (partially, at beginner level) after. Understanding emerges from doing.

The structure of nearly every tutorial step:
1. One or two sentences explaining what is about to happen and why (minimal)
2. A specific command or code block (precise)
3. One or two sentences about what should have happened and how to verify it (minimal)

The tutorial does not explain what Django is in the abstract before showing the reader what Django does in the concrete. It begins with the first command within the first few paragraphs. By the end of Part 1, the reader has:
- Created a Django project
- Understood the project's file structure (briefly)
- Configured the development database
- Started the development server
- Observed the server running in the browser

None of these steps requires the reader to understand why Django works the way it works. Understanding why comes later. Part 1 teaches capability, not comprehension.

## Key Tutorial Decisions

**Decision 1: Commands before concepts.** The tutorial gives the reader something to run before it explains why the thing works. This is counterintuitive for traditional documentation (which typically explains the concept before the example) but pedagogically sound: the running server is the concept made concrete.

**Decision 2: Minimal prose between commands.** The tutorial does not add explanatory prose that the reader must process before acting. The prose between commands is close to the minimum required for the reader to understand what they are doing without understanding why they are doing it.

**Decision 3: Visible progress markers.** At the end of Part 1, the reader has a running server — a visible, verifiable state. The tutorial could not have been organized around anything invisible (an understanding, an insight) and achieved the same reader experience of completion.

**Decision 4: Acknowledged limitations.** The tutorial notes at several points that what is being shown is the development configuration, not the production configuration. This is honest about scope.

## Comparison with Other Technical-Writing Texts in the Project

| Feature | Stripe API (0007) | Apple HIG (0012) | PROSE Guide (0024) | Django Tutorial (0027) |
|---------|-------------------|------------------|--------------------|------------------------|
| Organization mode | Progressive disclosure | Modular | Progressive disclosure | Progressive disclosure (capability-embedded) |
| Reader goal | Perform one API action | Understand one guideline | Read a PROSE summary | Have a working server |
| Teaching method | Describe + example | Describe | Describe how to do | Do, then understand |
| Voice | Voiceless | Voiceless | Slightly warmer | Warmer than Stripe |
| Primary Economy metric | Clarity per word | Clarity per word | Clarity per word | Friction per sentence |

The Django tutorial is the most imperative-mode of the technical-writing texts in the project: it commands the reader more than it describes to the reader. This is the defining feature of the teaching-by-doing method.

## The Teaching vs. Describing Distinction

Innovation 105 (from 0024:Feynman) proposed: "For instructional documentation, the Purpose top-band criterion should be: 'Can the reader perform the task after reading?' rather than merely 'Does the piece accomplish what it set out to do?' Teaching = reader can act; describing = reader knows what things are called."

The Django tutorial is the test case for this distinction. If the tutorial is "teaching," the reader who completes it can run a Django development server. If it is "describing," the reader who completes it knows what Django is and what its components are called. The question is which outcome the tutorial achieves.

The claim of this text-description: the Django tutorial teaches. The reader who follows every step in Part 1 has a running server. They may not know why the server is running, but they know how to make it run. That capability is what the tutorial delivers.
