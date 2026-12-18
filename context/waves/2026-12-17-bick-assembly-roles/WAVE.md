# REEL assembly workbench role

The independent assembly workbench owns a WASM entry point and a native
control binary. Declare it a binary and verify its external path to
reel-assembly in the owning workspace.

The hosted Pages guard checks the entire reel-assembly directory against
e4d22e0, including Cargo.toml. Keep that foundation unchanged. The role
of the frozen crate therefore remains undeclared in the root audit.

The locked assembly and workbench suites passed 55 tests and the locked
WASM target check passed. The independent workbench passes BICK enforcement.

## Independent workflow and PERFORM workspaces

The git-asset and native workflow crates declare implementation roles.
The HTTP CLI, workflow board, and PERFORM declare binary roles. The
board uses the native workflow library through a Windows path dependency
across Cargo workspaces.

Scoped discovery at base 8f59865 found seven maintained workspaces.
All six independent workspaces passed enforcement. The root reports two
remaining implementation edges from reel to reel-assets and reel-music.
The audit explicitly excluded the tracked vendor/git-asset-capacity,
vendor/tig, and vendor/tig-workflow manifests.

Locked checks compiled the test targets of all four workflow crates.
PERFORM passed 48 Rust tests, 31 Python tests, the JavaScript syntax
check, and the ROLES, PITFALL, and VTRACE validators.
