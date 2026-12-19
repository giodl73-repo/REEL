//! Note and lyric underlay operations selected by an editor host.

use anyhow::Result;
use std::path::Path;

pub type NoteExport = fn(&[u8], &Path) -> Result<usize>;
pub type NoteProposal = fn(&[u8], &[u8]) -> Result<(Vec<u8>, usize)>;
pub type UnderlayExport = fn(&[u8], &[u8], &Path) -> Result<usize>;
pub type UnderlayProposal = fn(&[u8], &[u8], &[u8]) -> Result<(Vec<u8>, usize)>;

pub struct EditorOperations {
    pub export_notes: NoteExport,
    pub propose_notes: NoteProposal,
    pub export_underlay: UnderlayExport,
    pub propose_underlay: UnderlayProposal,
}
