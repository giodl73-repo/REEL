# Rust runtime decision — 2026-09-27

Giovanni chose Rust for PERFORM's product runtime. Keep project-specific song
bytes and decisions in the owning project. A command in CAIMITOS should supply
manifests and paths to PERFORM, not implement a custom renderer in Python.

## Boundary

- Rust owns import contracts, score/event edits, validation, local editor API,
  phoneme and underlay control, singer-job preparation, cache verification,
  engine orchestration, mixing, A/B receipts, and human review state.
- An external model runtime may use its native process. OpenUtau is a .NET
  application; the current adapter is PowerShell invoking its local DLL.
  Rust verifies the exact cached USTX, registered synthetic models, runtime
  DLL, output WAV, and hashes around that process. Replacing the adapter with
  a small .NET host remains possible without changing the Rust job contract.
- Rust does not make unsupported voice rights or song-quality claims. The
  existing Python workbench remains a prototype while features migrate.

## Migration order

1. Rust engine boundary and parity against a retained Guajiro job. **Proven:**
   identical dry WAV digest, frame count, peak, and pinned OpenUtau host digest.
   Rust dry-vocal audit now verifies the score/USTX/render chain and matched
   all 187 note prompts across the three Guajiro English passages.
2. Rust session, candidate, score, USTX, phonetic-inventory and preview-plan
   implementation, with parity and substitution tests.
3. Rust mixer and cache receipts, then the local score/editor API and A/B UI.
   The passage mixer now reproduces the three private Guajiro English mix
   clocks and peaks with decoded samples within one PCM24 step; full-song
   assembly now reproduces the 150-second private Guajiro guide with 188
   source events and decoded PCM within one 24-bit step. Editor integration
   and musician A/B remain open.
4. Remove Python from the product execution path after the synthetic two-lane
   fixture and private first-song audition both work end to end through Rust.

The Python phonetic timing exploration of “scent” is unselected research. It
does not establish a corrected lyric, score, or complete Rust workflow.
