//! Repair evidence and write receipt records.

use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "reel.music-repair-evidence.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceReport {
    pub schema: String,
    pub edl_sha256: String,
    pub edl_contract_sha256: String,
    pub repair_manifest_sha256: String,
    pub source_pcm_sha256: String,
    pub candidate_pcm_sha256: String,
    pub adapter: String,
    pub adapter_version: String,
    pub output_samples_per_channel: u64,
    pub segments: Vec<SegmentEvidence>,
    pub joins: Vec<JoinEvidence>,
    pub violations: Vec<String>,
    pub outside_regions_exact: bool,
    pub passed: bool,
    pub verified: bool,
    pub shareable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentEvidence {
    pub id: String,
    pub source_sha256: String,
    pub output_sha256: String,
    pub samples_per_channel: u64,
    pub exact: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JoinEvidence {
    pub operation_id: String,
    pub output_join_sample: u64,
    pub window_samples: u32,
    pub boundary_delta_millionths: u32,
    pub left_rms_millidbfs: i32,
    pub right_rms_millidbfs: i32,
    pub rms_delta_millidb: u32,
    pub window_correlation_millionths: i32,
    pub spectral_distance_millionths: u32,
    pub dc_offset_delta_millionths: u32,
    pub right_tail_samples: u64,
    pub right_tail_exact: bool,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WriteReport {
    pub schema: String,
    pub evidence: String,
    pub evidence_sha256: String,
    pub evidence_contract_sha256: String,
    pub candidate_pcm_sha256: String,
    pub joins: usize,
    pub outside_regions_exact: bool,
    pub passed: bool,
    pub verified: bool,
    pub shareable: bool,
}
