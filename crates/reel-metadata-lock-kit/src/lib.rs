//! Bounded exclusive transactions over an explicit metadata directory.

use std::{
    fs::{self, File, OpenOptions},
    path::Path,
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
pub struct MetadataBusy(pub std::io::Error);
impl std::fmt::Display for MetadataBusy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Storage metadata is in use; explicit transaction wait budget exhausted: {}",
            self.0
        )
    }
}
impl std::error::Error for MetadataBusy {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

pub struct MetadataLock(File);

impl Drop for MetadataLock {
    fn drop(&mut self) {
        // Unix flock survives closing one descriptor when a clone (including a
        // briefly inherited pre-exec child descriptor) still references it.
        // Release ownership explicitly before closing our descriptor.
        let _ = fs2::FileExt::unlock(&self.0);
    }
}

pub fn lock(dir: &Path) -> Result<MetadataLock> {
    lock_for(dir, std::time::Duration::ZERO)
}

/// Explicit bounded transaction wait. This never waits for a job's lifetime
/// reservation and never releases another process's lock.
pub fn lock_for(dir: &Path, timeout: std::time::Duration) -> Result<MetadataLock> {
    if timeout > std::time::Duration::from_secs(2) {
        return Err("Metadata transaction wait exceeds two-second bound".into());
    }
    lock_for_budget(dir, timeout)
}

fn lock_for_budget(dir: &Path, timeout: std::time::Duration) -> Result<MetadataLock> {
    fs::create_dir_all(dir)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("state.lock"))?;
    let started = std::time::Instant::now();
    loop {
        match fs2::FileExt::try_lock_exclusive(&file) {
            Ok(()) => break,
            Err(e)
                if (e.kind() == std::io::ErrorKind::WouldBlock || e.raw_os_error() == Some(33))
                    && started.elapsed() < timeout =>
            {
                std::thread::sleep(std::time::Duration::from_millis(10))
            }
            Err(e) => {
                if e.kind() == std::io::ErrorKind::WouldBlock || e.raw_os_error() == Some(33) {
                    return Err(MetadataBusy(e).into());
                }
                return Err(e.into());
            }
        }
    }
    Ok(MetadataLock(file))
}

/// Let completed job outputs wait for a busy metadata writer before publication.
pub fn lock_for_job_publication(dir: &Path) -> Result<MetadataLock> {
    lock_for_budget(dir, Duration::from_secs(30))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn metadata_guard_releases_ownership_even_with_a_surviving_descriptor() {
        let t = tempfile::tempdir().unwrap();
        let guard = lock(t.path()).unwrap();
        let inherited = guard.0.try_clone().unwrap();
        assert!(lock(t.path()).is_err());
        drop(guard);
        let next = lock(t.path()).unwrap();
        assert!(lock(t.path()).is_err());
        drop(next);
        drop(inherited);
        assert!(lock(t.path()).is_ok());
    }
}
