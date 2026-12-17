//! Private read-only production views. Observations are not approval/custody.
pub mod comic;
pub mod control;
pub mod film;
#[cfg(windows)]
pub mod host;
mod metadata;
pub mod model;
pub mod overview;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod snapshot;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod snapshot_host;
pub mod spoken;
pub use model::*;
use reel_workflow::{Error, ErrorKind};
pub(crate) fn error(kind: ErrorKind, code: &str) -> Error {
    Error {
        kind,
        code: code.into(),
    }
}
