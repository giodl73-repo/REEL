# REEL assembly source and build

See browser/assembly/README.md in source.zip for exact compiler/bindings, commands,
limits and interpretation. Rust 1.95.0, wasm-bindgen CLI 0.2.127, Python 3.11+,
Node 22 and Playwright 1.61.1 are required. Set an absolute CARGO_TARGET_DIR;
no TRACKER-relative path or media cache is required. Original native CLI controls
compile with the root Cargo.lock; the browser adapter lock retains all shared
production versions, sources and checksums. Cargo fetches dependencies: this is
not an offline vendored dependency archive.

Compiled WASM is pkg/reel_assembly_workbench_bg.wasm; its bindings are
pkg/reel_assembly_workbench.js. These are distinct from complete first-party Git
source, including original native sources/tests and committed vendor notices,
in source.zip. Exact file hashes are in source-files.json.gz (gzip-compressed
UTF-8 JSON, identified in build provenance). Independent verification decompresses
the complete manifest and checks every entry against Git and source.zip. Root scoped software,
content, vendor and prior grants remain intact. Software/ordinary software docs
are MIT; original non-software content retains CC BY-NC 4.0. All first-party and
resolved WASM dependency notices are retained separately from Rust 1.95.0 notices.

The static package stages explicit runtime, source, legal and provenance files
only. Native test requests, CLI executables, Cargo metadata, screenshots and logs
stay outside the served tree. Exact Git source and served inventory are checked
before and after artifact transfer; the initial runtime budget is 512 KiB and the complete source/legal site budget
is 13 MiB. The optional complete source archive grew from 7,570,307 to 10,786,688 bytes when PROSE, SCENE, SCORE, and PERFORM joined the workspace. The archive includes the committed SDK and project-specific notices.
CONSTELLATION's CS-00 publication measured 12,597,739 bytes for the complete
site, exceeding the former 12 MiB allowance by 14,827 bytes. Its complete source
archive was 11,202,010 bytes; the remaining Wave 1 source adds about 38 KiB to
the archive and source manifest. The bounded 13 MiB allowance retains the full
Git source and legal notices. The independent 512 KiB runtime limit is unchanged.
Its size grows independently of the 512 KiB initial runtime. M09's source/tests
crossed the former 8 MiB complete-package cap after main reached 8,375,358 bytes;
the runtime was 319,155 bytes. Both limits remain enforced by packaging and
independent artifact verification. Source replay uses
an extraction path with spaces outside every Git checkout and verifies first-party
manifest containment. Cross-directory binary identity is not claimed; native and
WASM results must agree exactly. Original production CI remains separate.

This browser is a semantic dependency diagnostic. No media is read or restored;
no renderer runs. Graph validity, pointer declarations, computed graph identity,
available media and human approval are distinct. Exported user reports contain
identities and are not privacy-safe release receipts. Default-branch hosted
qualification and fresh live verification remain separate from local checks.

The standalone release profile optimizes for size and strips debug information;
wasm-bindgen removes the optional debugging name section. Native contract fields,
error messages and dependency results stay intact and require exact parity.
Git source is read in one checked blob batch, without checkout/archive substitutions.
