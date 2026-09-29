# PERFORM product role review — 2026-09-27

This is a historical review of `883d9b5`. For disposition of these findings
after subsequent Rust work and Giovanni's Guajiro route decision, see the
2026-09-29 four-role status in `docs/vtrace/REVIEW.md`.

**Artifact reviewed:** PERFORM `883d9b5` plus the live local Guajiro workbenches
at ports 8778 and 8780. The worktree also contains an **uncommitted** Python
phonetic-hint experiment (`perform/phonetics.py` and related edits). Its behavior
is not part of the reviewed product revision. These are role-checklist findings
by the agent, not independent reviewers' opinions or principal approvals.

**User's intended product:** a Rust end-to-end singing workbench and editor that
helps validate and correct the CAIMITOS scores, shape Spanish and English
phrasing, assign appropriate male/female/chorus performers, render and compare
performances over the original music, and eventually cover 32 songs. Reusing
real singers' voices requires separate permission and a technically viable
model route. A working Rust command alone does not establish this product.

## Findings by role

| Role | Finding | Evidence | Impact / disposition |
|---|---|---|---|
| Score Evidence Reviewer | **Blocker to score validation:** source, inferred pitch and candidate edits are separated, but there is no adjudication flow that turns a reviewed discrepancy into an accepted score version with the composer's decision. The source pitch screen has no voicing-confidence measure and cannot resolve 126 Guajiro prompts automatically. | `perform/source_pitch_audit.py` records YIN median/spread and explicitly says no voicing confidence; `perform/server.py` exposes candidate edit and preview routes but no accept/reject route. The live Spanish page returned 188 notes and 126 prompts. | Build a review decision ledger bound to source event, occurrence, evidence, candidate, reviewer and version. Add interval/phoneme evidence and uncertainty before claiming a validated score. Keep Giovanni's actual pitch decision separate. |
| Voice Rights Steward | **Blocker to intended casting:** the render route accepts a technical synthetic singer, while the original singer's voice, female/chorus roles, and consented voice adaptation are not implemented. The Guajiro source and performance notes still have unknown singer lanes. | Rust `src/main.rs` requires `voice_kind: synthetic`; `perform/preview.py` refuses more than one lane; `engines/openutau-host.ps1` requires one track and one voice part. Live Spanish workbench: 188/188 lanes unknown. | Resolve singer roles from source listening, add role-to-singer routing and multiple tracks, then evaluate licensed synthetic voices. A real-voice route needs speaker-specific consent and exact model/use records before synthesis or training. |
| Reproducibility Reviewer | **Partial engineering proof:** Python preview/mix/assembly have extensive hash checks, and the new Rust engine command reproduced one dry WAV byte for byte. Rust does not yet prepare the score/USTX job, verify its notes against a source-linked score, mix with the backing, or emit a full audition receipt. Its receipt does not pin the Rust executable/build. | `src/main.rs` exposes only `render-openutau`; Python `perform/preview.py`, `perform/mix.py`, and `perform/server.py` own the rest. `docs/RUST_RUNTIME.md` states the migration order. The private dry SHA-256 parity is `8438ca8da3c7f940e6a0f82630902caeb4575837f6c6db2a46ec699a74a1c8bd`. | Port a single end-to-end path through Rust and test changed score, model, backing, and output rejection. Pin binary/build provenance. Avoid a second independent implementation that drifts from the Python prototype. |
| Musician Workflow Advocate | **Blocker to useful performance editing:** the browser shows notes and source audio and can save pitch, word, lane and note clocks, but it has no visual syllable/phoneme timing, stress, breaths, multi-singer arrangement, or product-level saved-take A/B. A single preview selector is not a practical way to fix “scent,” “fragrance,” or “happenstance.” No hands-on musician walkthrough is recorded. | `perform/static/index.html` has numeric note start/end and one free-text “Phonetic idea” field; `perform/static/app.js` exposes one current candidate take in the mode selector. Separate CAIMITOS A/B pages are hand-authored. The live English page shows 187 notes and a preview. | Build phrase-focused timing and pronunciation controls, render only the chosen variant, compare retained takes on one clock with dry/mix/source switching, and record a musician walkthrough before scaling. |

## Product assessment

PERFORM is a **credible research prototype and partial workbench**, not yet the
end-to-end singing studio described in its README. Its strongest pieces are
source/candidate separation, cached asset checks, a synthetic fixture with four
seeded discrepancies, and real Guajiro technical auditions. The main deficits
are product ownership in Rust, score adjudication, phonetic performance editing,
multi-singer routing, and a quality path beyond one external OpenUtau model.
The external engine can sing a score, but it has not passed naturalness or
source-melody review; Rust orchestration by itself will not repair that.

The 32-song rollout should wait for a **first-song acceptance gate**:

1. A synthetic two-lane, two-language fixture imports, edits, renders, mixes,
   compares, and emits full receipts using the Rust CLI/server without Python
   in the product execution path. Changed score, singer, backing and cached
   outputs each fail or produce a distinct receipt as appropriate.
2. Guajiro has a source-linked Spanish score with composer-reviewed corrections,
   a separately reviewed English underlay, explicit singer roles, and visible
   unresolved events. No machine prompt is silently promoted to truth.
3. A musician can directly edit syllable/phoneme onset, duration, stress,
   breath and phrase boundaries, then hear dry and original-backing A/B takes
   in the same product workbench. The first test phrase must include a hard
   final consonant and a multisyllabic English word.
4. Male, female, lead/response and chorus passages are tested with appropriate
   singer routing. A second independent backend or model strategy is compared
   before blaming every defect on the score. Real-voice adaptation waits for
   documented consent and rights scope.
5. Giovanni listens against the selected Spanish recording and judges musical
   fit; Andresito reviews English poem wording where required. Those decisions
   are recorded against exact versions before any song is called selected.

**Near-term build order:** finish Rust document/score/preview contract first;
then Rust mix/receipt and take comparison; then phonetic timeline and multiple
singer lanes; then quality evaluation with a second route. Preserve the Python
prototype as reference during migration, but stop adding song-specific Python
renderers. Do not call the first song complete on the strength of a successful
render or passing unit tests.

## Verification performed

- `cargo test --locked`: 2 Rust tests passed.
- `py -m unittest discover -s tests -q`: 31 Python prototype tests passed.
- Node syntax, ROLES, PITFALL Python/Rust, and VTRACE Rust checks passed.
- Live local pages at ports 8778 and 8780 returned HTTP 200. Their state APIs
  reported 187 English notes with a preview, and 188 Spanish notes, 188 unknown
  singer lanes, and 126 source-pitch prompts. This is HTTP/UI-state inspection,
  not a listening or usability walkthrough.

**Open disagreement:** the product README says phonetic hints fail before
rendering, while the current dirty worktree has an uncommitted hint experiment.
The released contract and the experiment should not be described as one state.
