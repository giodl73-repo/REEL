# Foundation trace matrix

`planned` means neither implementation nor evidence exists. PITFALL IDs state
the motivating failure mode; they are not proof of closure.

| Requirement | Spec | Design surface | Implementation | Verification | Validation | Pitfall | Status |
|---|---|---|---|---|---|---|---|
| REQ-001 | SPEC-001 | `docs/ARCHITECTURE.md` document core | `perform/session.py`, `performance_score.py`, `server.py`; source-linked candidate and note splits | Source/candidate hash and USTX split/merge tests | Composer review pending | PERF-PF-01 | partial |
| REQ-002 | SPEC-002 | Validator and editor | `perform/analysis.py`, pitch-proposal UI, performance-note source links | Synthetic five-event fixture has sounded wrong note, 70 ms slot, repeated phrase and male-to-female handoff; four review prompts and immutable edit test pass | Musician inspection and real-song adjudication pending | PERF-PF-01 | partial |
| REQ-003 | SPEC-003 | Engine host | `perform/mix.py` imported-take gate; `perform/openutau_engine.py` accepts synthetic singers only | Human model/language/use mix rejection; engine job rejects nontechnical state | Project owner verifies any later human model permission | PERF-PF-02 | partial |
| REQ-004 | SPEC-004 | Render and review | `perform/mix.py`, `perform/openutau_engine.py`, `perform/assembly.py`, `perform/render_audit.py`, `perform/preview.py`, versioned jobs/receipts | Synthetic score/render/dry substitution, whole-song coverage/receipt, audible-gap and candidate-version fixtures; private Guajiro 188-event English assembly, 187-note dry-vocal audit and one-note Leif preview | Human English phrase and singer-quality review pending | PERF-PF-03, PERF-PF-05, PERF-PF-06, PERF-PF-08, PERF-PF-09 | partial |
| REQ-005 | SPEC-005 | Local editor | Source-event and performance-note inspectors; pinned audition and cached dry-audit listening queue on the source clock | Browser candidate edit/export fixture; synthetic whole-song audition HTTP range and wrong-backing rejection; cached prompt-note binding and duplicate/tampered rejection; private 188-event Guajiro page with six English guide prompts; human listening/edit judgment pending | Bilingual listening review pending | PERF-PF-01, PERF-PF-07, PERF-PF-08 | partial |
