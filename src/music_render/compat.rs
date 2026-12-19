use std::path::Path;

use anyhow::Result;
use reel_music::ffmpeg_repair::filesystem_operations;
use reel_music_contract::evidence::WriteReport;

use super::{check_with_operations, render_with_operations};

pub fn render(
    edl_path: &Path,
    repair_path: &Path,
    output_pcm: &Path,
    evidence_path: &Path,
) -> Result<WriteReport> {
    render_with_operations(
        &filesystem_operations(),
        edl_path,
        repair_path,
        output_pcm,
        evidence_path,
    )
}

pub fn check(
    evidence_path: &Path,
    edl_path: &Path,
    repair_path: &Path,
    candidate_pcm: &Path,
) -> Result<WriteReport> {
    check_with_operations(
        &filesystem_operations(),
        evidence_path,
        edl_path,
        repair_path,
        candidate_pcm,
    )
}
