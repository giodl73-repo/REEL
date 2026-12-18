
# REEL assembly crate roles

On REEL 2f9f764, declare reel-assembly a kit. It provides deterministic
dependency selection, validation, and semantic transformations over
caller-provided records. It has no REEL workspace dependencies and no
filesystem, process, or media-rendering adapter in its source. The
assembly workbench owns the WASM entry point and native control binary.

The root report drops from nine to six disallowed dependencies while the
Cargo graph stays the same. The independent assembly workbench passes
enforcement. Its path dependency points to the kit in the root workspace.

The locked assembly and workbench suites passed 55 tests, and the locked
WASM target check passed. Hosted validation is pending.
