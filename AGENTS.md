# PERFORM agent instructions

Read `CONTEXT.md` first, then `README.md`, `PRODUCT_PLAN.md`, and
`context/waves/PHASES.md`. Read the active wave and pulse before editing.
For requirements or release claims, inspect `docs/vtrace/`, `.roles/`, and
`.pitfall/`. Run the commands in `CONTEXT.md` before a checkpoint.
Keep source recordings and score revisions distinct. Never treat a model
inference, waveform match, or successful render as a composer's score approval.

Use synthetic or clearly licensed public fixtures in this repository. Private
project recordings, lyrics, voice references, model weights, and consent
records belong in the owning project's approved storage. Do not upload or
train on them without the exact owner's production authorization and the
speaker-specific permission required by that project.

Engine adapters must declare their model, voice, language, license/consent
scope, input hashes, output hashes, and local/cloud processing mode. Keep
editor, analysis, synthesis, mixing, and human review states separate.

Implement new PERFORM product runtime paths in Rust. The existing Python
workbench is a prototype to migrate, not a precedent for new render features.
Project repositories supply versioned song inputs and review artifacts; do
not put a project-specific renderer there. An external singer engine may use
its native process behind a Rust-verified adapter.

Make small, testable vertical slices. The first product test should use a
synthetic song with an intentionally wrong note, short syllable, repeat, and
two singer lanes; it should expose each defect without inventing a correction.
