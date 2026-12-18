//! Repair edit lists and evidence policy records.

use std::path::PathBuf;

use crate::{
    source::RawPcmFormat,
    time::{AudioTimebase, SampleRange},
};

use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "reel.music-repair-edl.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EditDecisionList {
    pub schema: String,
    pub repair_manifest: PathBuf,
    pub repair_manifest_sha256: String,
    pub repair_contract_sha256: String,
    pub source_manifest: PathBuf,
    pub source_manifest_sha256: String,
    pub source_contract_sha256: String,
    pub source_id: String,
    pub source_pcm: PathBuf,
    pub source_pcm_sha256: String,
    pub format: RawPcmFormat,
    pub timebase: AudioTimebase,
    pub output_samples_per_channel: u64,
    pub segments: Vec<KeepSegment>,
    pub cuts: Vec<CutDecision>,
    pub evidence_policy: EvidencePolicy,
    pub shareable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KeepSegment {
    pub id: String,
    pub source: SampleRange,
    pub output: SampleRange,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CutDecision {
    pub operation_id: String,
    pub source: SampleRange,
    pub output_join_sample: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidencePolicy {
    pub profile: String,
    pub window_samples: u32,
    pub max_boundary_delta_millionths: u32,
    pub max_rms_delta_millidb: u32,
    pub min_window_correlation_millionths: i32,
    pub max_spectral_distance_millionths: u32,
    pub min_exact_right_tail_samples: u64,
}

impl Default for EvidencePolicy {
    fn default() -> Self {
        Self {
            profile: "strict-cut-seam-v0.1".into(),
            window_samples: 256,
            max_boundary_delta_millionths: 150_000,
            max_rms_delta_millidb: 2_000,
            min_window_correlation_millionths: 800_000,
            max_spectral_distance_millionths: 200_000,
            min_exact_right_tail_samples: 16,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompileReport {
    pub schema: String,
    pub edl: String,
    pub edl_sha256: String,
    pub edl_contract_sha256: String,
    pub segments: usize,
    pub cuts: usize,
    pub source_samples_per_channel: u64,
    pub output_samples_per_channel: u64,
    pub removed_samples_per_channel: u64,
    pub adapter: String,
    pub shareable: bool,
    pub verified: bool,
}
