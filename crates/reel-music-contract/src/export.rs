//! Serialized score-export plans and their reports.
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "reel.music-score-export-plan.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScoreExportPlan {
    pub schema: String,
    pub export_id: String,
    pub model_id: String,
    pub model_manifest_sha256: String,
    pub model_contract_sha256: String,
    pub pulses_per_quarter: u32,
    pub duration_ticks: u64,
    pub quantization: Quantization,
    pub artifacts: Vec<ArtifactRequest>,
    pub rehearsal_guide: RehearsalGuide,
    pub lyric_layers: Vec<LyricLayerBinding>,
    pub shareable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Quantization {
    pub tick_policy: String,
    pub expressive_timing_applied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRequest {
    pub kind: String,
    pub filename: String,
    pub adapter: String,
    pub adapter_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RehearsalGuide {
    pub filename: String,
    pub sample_rate_hz: u32,
    pub channels: u8,
    pub sample_format: String,
    pub waveform: String,
    pub part_selection: String,
    pub purpose: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LyricLayerBinding {
    pub id: String,
    pub kind: String,
    pub language: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanReport {
    pub schema: String,
    pub plan: String,
    pub plan_sha256: String,
    pub plan_contract_sha256: String,
    pub model_contract_sha256: String,
    pub artifacts: usize,
    pub lyric_layers: usize,
    pub shareable: bool,
    pub verified: bool,
}
