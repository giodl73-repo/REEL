# Rust same-backing passage mixer

`cargo run --locked -- mix-passage SESSION CANDIDATE MIX_JOB CACHE OUTPUT_DIR`
verifies the same source, score, OpenUtau render, model, USTX note sequence,
dry WAV, backing and permission chain as Rust `audit-dry`, then sums the dry
vocal over the exact named backing passage. A mono singer is copied to the
backing channels; one peak scale keeps the result at or below 0.98. The
output is PCM24 WAV with a cache-ingested mix and receipt. Existing output
files are never overwritten.

The three retained private Guajiro English jobs produced the same sample
rates, channel counts, frame counts, and prelimit peaks as the Python mixer.
Decoded sample differences were at most one 24-bit step; each comparison RMS
was below 7.6e-8. The WAV file hashes differ because the Rust writer emits a
different WAV header and quantizes some samples to a neighboring 24-bit
value. This is audio parity, not byte identity. A changed backing digest
failed before an output directory was created.

The owning project keeps song media and parity receipts. The product repo
keeps generic code and synthetic tests. Mixing a rendered voice does not
approve the score, lyric, singer, voice permission, audible quality, or
release. The Rust full-song assembler is documented in [Rust assembly](RUST_ASSEMBLY.md); editor A/B remains separate product work.
