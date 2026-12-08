# Skill: prose-innovation

**Pipeline position:** Stage 3b — after panel, before handoff  
**Rubric version:** v1.0 — PROSE  
**Produces:** entries in `scoring/INNOVATIONS.md`

---

## Purpose

Log structural innovations identified during panel sessions. An innovation is a technique the text deploys, or a rubric gap the text exposes, that the current PROSE rubric does not yet name. Innovations are the raw material for rubric amendments. When two or more innovations point at the same gap across two or more texts, a cluster is named and an amendment is triggered.

Logging innovations is not optional. A panel that identifies no innovations has not looked hard enough. The rubric is not complete; it is the current best description of what good writing does. Every text reveals something the rubric has not yet named.

## Preconditions

- Panel reviews exist in `texts/NNNN-slug/panel/`
- Innovations have been flagged in individual reviewer files or in the SUMMARY

## Procedure

1. **Read the SUMMARY and individual panel files** to collect all innovations flagged.

2. **Format each innovation:**
   `TEXT:REVIEWER — TECHNIQUE NAME — RUBRIC DIMENSION — IMPLICATION`

   - `TEXT` — the text number and slug (e.g., `0001-orwell-rules`)
   - `REVIEWER` — the persona or lens slug (e.g., `hemingway`, `developmental-editor`)
   - `TECHNIQUE NAME` — a short, specific name for the technique or gap (3-7 words)
   - `RUBRIC DIMENSION` — which PROSE dimension this innovation touches (Purpose, Reader, Organization, Style, Economy) — or "cross-dimensional" if it spans multiple
   - `IMPLICATION` — one to three sentences explaining what the technique does, why it matters, and what rubric gap it exposes

3. **Check for clusters.** After logging, scan `scoring/INNOVATIONS.md` for patterns:
   - Do 2+ recent innovations point at the same rubric gap?
   - Are innovations from 2+ different texts?
   - If both conditions are met: name the cluster. Flag in the SUMMARY and note cluster candidate status.

4. **Append to `scoring/INNOVATIONS.md`** under the current date and text heading. Do not edit previous entries; append only.

5. **Update TRACKER.md** with the new innovation count.

## Output Format

Entries are appended to `scoring/INNOVATIONS.md` under the date heading:

```markdown
## YYYY-MM-DD — Text NNNN: [Title]

| # | Text:Reviewer | Technique Name | Rubric Dimension | Implication |
|---|---------------|----------------|-----------------|-------------|
| N | 0001-slug:persona | [Technique Name] | Organization | [1-3 sentence implication] |
| N+1 | 0001-slug:lens | [Technique Name] | Economy | [1-3 sentence implication] |
```

## Cluster Naming Convention

Clusters are named alphabetically (Cluster A, Cluster B, ...) in order of formation. A cluster requires:
- 2+ innovations pointing at the same rubric gap
- Those innovations coming from 2+ different texts

A single innovation from a single text is a candidate; it needs confirmation before becoming a cluster.

## Example Invocation

`/prose-innovation 0001-orwell-rules` — extracts innovations from the 0001 panel, formats them, appends to INNOVATIONS.md, checks for clusters.
