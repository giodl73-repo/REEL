# Rust dry vocal audit

`cargo run --locked -- audit-dry SESSION CANDIDATE MIX_JOB CACHE OUTPUT`
measures each performance note's RMS and peak in the exact cached dry WAV.
V2 reports a short lyric-bearing note slot below 120 ms and an unusually quiet interior
slot only when its neighboring notes are both sufficiently energetic and
touch its edges. A note may hold a whole word or one syllable inside a word;
this screen does not know the word boundary. V1's historical “short word onset”
label remains readable in the workbench as “Short note slot.” These are listening prompts, not missing-word or score
corrections.

The command verifies the session, source assets, candidate hash, backing,
performance-score source-event coverage, model and dry-vocal hashes. For an
OpenUtau DiffSinger job it also checks the cached render job, receipt,
runtime, USTX note times, pitches and lyrics against the performance score.
It refuses to overwrite an audit and ingests the report into the supplied
cache. Human-voice jobs require a cached permission record covering the
speaker, model, language, local private audition and synthesized singing.

The Rust screen reproduced the existing private Guajiro English results in
all three passages: 187 notes, four short-onset prompts and two quiet-slot
prompts. Every note kept the same prompt; the largest per-note RMS difference
from the Python prototype was below 2.3e-8. A changed dry-vocal hash was
rejected before output. This parity verifies the signal screen and the
current source chain. It does not prove perceptual singing quality or
replace musician listening. The owning project retains the private reports
and media; this repository contains the generic implementation and synthetic
tests only.
