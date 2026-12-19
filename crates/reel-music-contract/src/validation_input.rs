//! Byte access shared by model, source, and score validators.

use std::path::Path;

use anyhow::Result;

/// One validation operation's input source.
///
/// An admitted provider supplies previously authorized names and must
/// reject unavailable input without falling back to the filesystem.
/// Reads, lengths, and digests must describe the same input bytes.
pub trait ValidationInput {
    fn is_admitted(&self) -> bool;
    fn read(&mut self, path: &Path) -> Result<Vec<u8>>;
    fn sha256(&mut self, path: &Path) -> Result<String>;
    fn len(&mut self, path: &Path) -> Result<u64>;

    fn text(&mut self, path: &Path) -> Result<String> {
        Ok(String::from_utf8(self.read(path)?)?)
    }
}
