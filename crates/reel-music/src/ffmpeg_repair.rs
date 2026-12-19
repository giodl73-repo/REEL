//! Filesystem operations for the FFmpeg repair renderer.

use std::path::Path;

use anyhow::Result;
use reel_music_contract::{
    edl::EditDecisionList, evidence::WriteReport, ffmpeg_repair::RepairOperations,
};

use crate::{edl, evidence};

pub fn filesystem_operations() -> RepairOperations {
    RepairOperations {
        load_validated_edl,
        write_candidate_evidence,
        check_candidate_evidence: evidence::check,
    }
}

fn load_validated_edl(edl_path: &Path, repair_path: &Path) -> Result<EditDecisionList> {
    edl::validate(edl_path, repair_path)?;
    edl::load(edl_path)
}

fn write_candidate_evidence(
    evidence_path: &Path,
    edl_path: &Path,
    repair_path: &Path,
    candidate_pcm: &Path,
    adapter_version: &str,
) -> Result<WriteReport> {
    let report = evidence::analyze(
        edl_path,
        repair_path,
        candidate_pcm,
        "ffmpeg",
        adapter_version,
    )?;
    evidence::write(evidence_path, &report)
}
