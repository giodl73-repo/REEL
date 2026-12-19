//! Shared music model, timing, and score export records for REEL.

pub mod arrangement_plan;
pub mod arrangement_validation;
pub mod editor;
pub mod edl;
pub mod evidence;
pub mod export;
pub mod ffmpeg_repair;
pub mod model;
pub mod note_editor;
pub mod review;
pub mod score_receipt;
pub mod score_validation;
pub mod source;
pub mod time;
pub mod underlay_editor;
pub mod validation_input;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionRef {
    pub artifact_id: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorityRef {
    pub namespace: String,
    pub artifact_id: String,
    pub content_sha256: String,
    pub status: String,
    pub required_roles: Vec<String>,
    #[serde(default)]
    pub decision_refs: Vec<DecisionRef>,
}
