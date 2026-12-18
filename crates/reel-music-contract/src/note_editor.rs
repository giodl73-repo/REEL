//! Shared note edit request records.

use serde::{Deserialize, Serialize};

pub const EDIT_SCHEMA: &str = "reel.music-note-edit.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub part_id: String,
    pub note_id: String,
    pub midi_note: u8,
    pub start_tick: u64,
    pub duration_ticks: u64,
    pub rationale: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub schema: String,
    pub expected_model_sha256: String,
    pub candidate_model_id: String,
    pub rows: Vec<Row>,
}
