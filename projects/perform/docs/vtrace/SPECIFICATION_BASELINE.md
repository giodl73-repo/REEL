# Specification baseline

**Scope:** PERFORM foundation. **Type:** target. **Date:** 2026-09-27.

The README and architecture are current *intent*. There is no executable
product behavior or fixture yet. This proposed mapping reserves stable IDs
before implementation; contract details remain a pulse-01 deliverable.

| Spec ID | Requirement | Target behavior | Owner | Verification | Status |
|---|---|---|---|---|---|
| SPEC-001 | REQ-001 | Versioned song session separates immutable import and candidate score events. | Document core | Edit/immutability fixture | proposed |
| SPEC-002 | REQ-002 | Evidence events retain occurrence, clock transform, lane, confidence/unknown state, and discrepancy type. | Validator/editor | Seeded passage fixture | proposed |
| SPEC-003 | REQ-003 | Engine job binds model, speaker, use, language, processing mode, and permission record; uncovered jobs fail. | Engine host | Job rejection fixture | proposed |
| SPEC-004 | REQ-004 | Render receipt binds named input/output hashes, bytes, versions, and settings. | Render pipeline | Receipt round-trip fixture | proposed |
| SPEC-005 | REQ-005 | Editor provides editable bilingual underlays and dry/mixed audition on an aligned clock. | Editor/render | Human workflow scenario | proposed |
| SPEC-006 | REQ-006 | Cache-bound word sets verify syllable durations against event clocks and compare matching spelling, syllable count and stress index with one median per reference song. Mixed source methods remain labeled. | Score evidence | Synthetic negative fixture and owning-project pilot | partial |

**Gate:** deferred until schemas, fixture shapes, and independent review make
these statements precise enough to implement. Contract changes require a
version bump and trace update.
