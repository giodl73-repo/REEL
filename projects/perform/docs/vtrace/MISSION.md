# PERFORM mission trace

## Scope and need

This repository must enable a musician to repair a draft singing score and
create reviewable Spanish and English performances with known voice permissions
and exact audio provenance. Initial validation uses only a synthetic passage.

| User | Need | Success signal |
|---|---|---|
| Composer/score editor | Reconcile source recording and written events | Can inspect and accept each proposed correction |
| Vocal producer | Shape intelligible phrases in the right singer lane | Can listen to dry and mixed bilingual takes |
| Project owner | Protect voices and reproducible masters | Can identify permission scope and exact inputs |

## Constraints and non-goals

Local-first processing; source artifacts immutable; project data stays with its
owner. The first wave does not claim real-song quality, voice consent, or release
readiness. See `PRODUCT_PLAN.md` for the workflow.

## Success criteria

The synthetic passage exposes four seeded defects and exports distinct Spanish
and English candidates over the same backing with complete receipts. A human
listener evaluates phrase quality. No such result exists yet.
