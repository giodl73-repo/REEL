//! Shared lyric underlay edit request records.

use serde::{Deserialize, Serialize};

use crate::model::LyricUnderlay;

pub const EDIT_SCHEMA: &str = "reel.music-underlay-edit.v1";
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub schema: String,
    pub expected_model_sha256: String,
    pub expected_lyric_sha256: String,
    pub lyric_layer_id: String,
    pub candidate_model_id: String,
    pub underlay: Vec<LyricUnderlay>,
    pub rationale: String,
}
