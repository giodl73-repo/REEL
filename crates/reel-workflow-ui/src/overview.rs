//! Declaration-only project summary. Does not open media or journals.
use crate::{Board, Designation};
use serde_json::{Value, json};

pub fn inspect(board: &Board) -> Value {
    let versions: Vec<_> = board.units.iter().flat_map(|u| &u.versions).collect();
    json!({
        "ok": true,
        "metadata_checked": true,
        "preview_bytes_read": false,
        "journals_read": false,
        "project": board.project,
        "work_id": board.work_id,
        "title": board.title,
        "format": board.format,
        "source_commit": board.source_commit,
        "synthetic": board.synthetic,
        "languages": board.languages,
        "scenes": board.scenes.len(),
        "units": board.units.len(),
        "versions": versions.len(),
        "unselected_versions": versions.iter().filter(|v| v.designation == Designation::Candidate).count(),
        "versions_without_preview": versions.iter().filter(|v| v.preview.is_none()).count(),
        "cues": board.cues.len(),
        "cues_without_preview": board.cues.iter().filter(|c| c.preview.is_none()).count(),
        "declared_media": board.media.len(),
        "declared_journals": board.tasks.len(),
        "preview_status": "Declarations only; availability and media bytes have not been verified.",
        "host_command": if cfg!(windows) { Some("serve") } else if cfg!(any(target_os = "macos", target_os = "linux")) { Some("serve-snapshot") } else { None },
        "journal_observations_supported": cfg!(windows)
    })
}
