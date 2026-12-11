# Skill: prose-handoff

**Pipeline position:** End of session — always  
**Rubric version:** current  
**Produces:** `docs/handoff/YYYY-MM-DD-<slug>.md`

---

## Purpose

Create a resume point before context clears. The handoff contains everything needed to continue work in the next session without re-reading the full project. The next session begins by reading the latest handoff, not CLAUDE.md or TRACKER.

The handoff is not a summary of what was accomplished; it is a navigation document for the next session. It should be written with the next reader in mind: someone who has cleared context and needs to find their footing quickly.

## Preconditions

- End of a substantive working session
- At least one text has been touched or a significant structural decision has been made

## Procedure

1. **Identify the active or most recently touched text** (slug + number).

2. **Snapshot the session:**
   - What was accomplished this session?
   - What stage did the active text reach? (assignment / draft / panel / complete)
   - What rubric version is current?
   - Were any innovations logged? Any clusters formed? Any amendments ratified?

3. **State open items:**
   - What remains to be done on the active text?
   - Any open questions in the assignment or draft that need resolution?
   - Any cluster candidates in INNOVATIONS.md that haven't been acted on?

4. **Rank next priorities** (top 3):
   - Ordered by urgency and dependency
   - First priority is typically: complete the active text's next stage, or begin the next text

5. **Write the handoff file** to `docs/handoff/YYYY-MM-DD-<text-slug>.md`.

6. **Update TRACKER.md** with current rubric version, texts completed, and active work status.

## Output Format

```markdown
---
handoff_date: YYYY-MM-DD
active_text: NNNN-slug
rubric_version: v1.X
---

# Handoff: YYYY-MM-DD — [Text Title]

## Session Summary
[2-3 sentences: what was accomplished this session]

## Active Text Status
- Text: NNNN-slug
- Stage reached: [assignment | draft | panel | complete]
- Gate status: [PASS / ADVISORY / FAIL / not yet paneled]
- Form: [form-slug]

## Open Items
- [ ] [specific thing to do next on this text]
- [ ] [open question needing resolution]
- [ ] [cluster candidate, if any]

## Top 3 Priorities for Next Session
1. [most urgent / blocked thing]
2. [next most important]
3. [longer-horizon item]

## Project State
- Rubric version: v1.X
- Texts completed: N
- Innovations logged: N
- Forms documented: N
- Active clusters: [none / Cluster X (candidate, N innovations)]
```

## Session Resume Protocol

Next session: read the latest `docs/handoff/` file. Report in one sentence: rubric version + active text + top priority. Do not re-read CLAUDE.md, TRACKER.md, or form/persona files unless specifically needed.

## Example Invocation

`/prose-handoff` — produces handoff for the current session, names the most recent active text.
