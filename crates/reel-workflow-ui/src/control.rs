//! Portable, bounded metadata snapshots. No preview reads or lifetime guards.
use crate::{Board, MAX_CONTROL_BYTES, error};
use reel_workflow::{ErrorKind, Result};
use std::{fs, io::Read, path::Path};

pub(crate) fn decode(raw: &[u8], pin: &str) -> Result<Board> {
    if raw.len() as u64 > MAX_CONTROL_BYTES {
        return Err(error(ErrorKind::Budget, "board-file-bytes"));
    }
    if reel_workflow::digest(raw) != pin {
        return Err(error(ErrorKind::Integrity, "board-profile-pin"));
    }
    let board: Board =
        serde_json::from_slice(raw).map_err(|_| error(ErrorKind::Invalid, "board-profile-json"))?;
    board.check()?;
    Ok(board)
}

/// Check one exact metadata snapshot on any host. Referenced media and journals
/// stay unopened. This does not acquire native namespace or retained-byte guards.
pub fn check(path: &Path, pin: &str) -> Result<Board> {
    decode(&read(path)?, pin)
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    let access = |e: std::io::Error| {
        error(
            match e.kind() {
                std::io::ErrorKind::NotFound => ErrorKind::Missing,
                std::io::ErrorKind::PermissionDenied => ErrorKind::Denied,
                _ => ErrorKind::NeedsRecovery,
            },
            "board-file-access",
        )
    };
    if !fs::symlink_metadata(path).map_err(access)?.is_file() {
        return Err(error(ErrorKind::Denied, "board-ordinary-file"));
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A leaf swapped after the metadata check cannot make open follow a
        // symlink or block waiting for a FIFO writer. The held file is checked
        // again below; directory lifetime/custody is deliberately not claimed.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
    }
    let file = options.open(path).map_err(access)?;
    let metadata = file.metadata().map_err(access)?;
    if !metadata.is_file() {
        return Err(error(ErrorKind::Denied, "board-ordinary-file"));
    }
    if metadata.len() > MAX_CONTROL_BYTES {
        return Err(error(ErrorKind::Budget, "board-file-bytes"));
    }
    let mut raw = Vec::new();
    file.take(MAX_CONTROL_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(access)?;
    Ok(raw)
}
