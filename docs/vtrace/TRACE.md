# Foundation trace matrix

`planned` means neither implementation nor evidence exists. PITFALL IDs state
the motivating failure mode; they are not proof of closure.

| Requirement | Spec | Design surface | Implementation | Verification | Validation | Pitfall | Status |
|---|---|---|---|---|---|---|---|
| REQ-001 | SPEC-001 | `docs/ARCHITECTURE.md` document core | `perform/session.py`, `server.py`; candidate edits | Source/candidate and hash-rejection tests | Composer review pending | PERF-PF-01 | partial |
| REQ-002 | SPEC-002 | Validator and editor | `perform/analysis.py`, pitch-proposal UI | 30 ms and word-fit screens; full four-defect fixture pending | Musician inspection pending | PERF-PF-01 | partial |
| REQ-003 | SPEC-003 | Engine host | planned | Permission rejection fixture | Project owner checks use scope | PERF-PF-02 | proposed |
| REQ-004 | SPEC-004 | Render and review | planned | Receipt/hash fixture | Reopen exact backing comparison | PERF-PF-03 | proposed |
| REQ-005 | SPEC-005 | Local editor | Browser event inspector and same-clock audio | Browser screenshot and HTTP smoke; phrase edit proof pending | Bilingual listening review pending | PERF-PF-01 | partial |
