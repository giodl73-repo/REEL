# Rust whole-song audition assembly

`cargo run --locked -- assemble-song JOB CACHE OUTPUT_DIR` assembles an existing `perform.song-assembly-job.v1` on the exact backing song clock. Before writing, it verifies the cached full-song session, every passage session/candidate/mix job and mix receipt, source-event coverage without duplication, source clocks, performance score, OpenUtau render chain, dry vocal, and backing identity. Passage vocals are summed into one backing copy; a single peak scale is applied to the whole result. The PCM24 WAV and receipt are ingested into the supplied cache. The command refuses to overwrite an output.

The private 150-second *El guajiro pintor* English job verified 188 source events across three passages. It matched the Python assembly's 44.1 kHz stereo, 6,615,000 frames, prelimit peak and scale. Decoded samples differed by at most one PCM24 step (RMS 5.31e-8). The WAV hashes differ because the writer header and some quantized samples differ. Changing the declared backing hash was rejected before an output directory was created. The owning project retains the inputs and parity evidence.

This is an unselected technical audition with a synthetic singer. PCM parity does not validate notes, English words, voice naturalness, permission for an original singer, or release.
