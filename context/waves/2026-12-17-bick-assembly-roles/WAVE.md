# REEL assembly workbench role

The independent assembly workbench owns a WASM entry point and a native
control binary. Declare it a binary and verify its external path to
reel-assembly in the owning workspace.

The hosted Pages guard checks the entire reel-assembly directory against
e4d22e0, including Cargo.toml. Keep that foundation unchanged. The role
of the frozen crate therefore remains undeclared in the root audit.

The locked assembly and workbench suites passed 55 tests and the locked
WASM target check passed. The independent workbench passes BICK enforcement.
