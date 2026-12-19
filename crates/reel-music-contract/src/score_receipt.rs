//! Score export receipts and round-trip verification records.

use serde::{Deserialize, Serialize};

pub const RECEIPT_SCHEMA: &str = "reel.music-score-export-receipt.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExportReceipt {
    pub schema: String,
    pub export_id: String,
    pub plan_sha256: String,
    pub plan_contract_sha256: String,
    pub model_manifest_sha256: String,
    pub model_contract_sha256: String,
    pub artifacts: Vec<ArtifactReceipt>,
    pub round_trip: RoundTripReceipt,
    pub limitations: Vec<String>,
    pub shareable: bool,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactReceipt {
    pub kind: String,
    pub filename: String,
    pub sha256: String,
    pub bytes: u64,
    pub adapter: String,
    pub adapter_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoundTripReceipt {
    pub midi: Comparison,
    pub musicxml: Comparison,
    pub rehearsal_guide: GuideComparison,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_sheet: Option<LeadSheetComparison>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piano_vocal_score: Option<PianoVocalComparison>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrumental_score: Option<InstrumentalScoreComparison>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentalScoreComparison {
    pub deterministic_musicxml_equal: bool,
    pub measures: usize,
    pub score_parts: usize,
    pub source_notes: usize,
    pub written_fragments: usize,
    pub all_source_pitches_and_intervals_equal: bool,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LeadSheetComparison {
    pub deterministic_svg_equal: bool,
    pub treble_clef: bool,
    pub melody_notes: usize,
    pub harmony_symbols: usize,
    pub lyric_syllables: usize,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PianoVocalComparison {
    pub deterministic_musicxml_equal: bool,
    pub measured: bool,
    pub grand_staff: bool,
    pub measures: usize,
    pub vocal_notes: usize,
    pub piano_right_hand_notes: usize,
    pub piano_left_hand_notes: usize,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub duration_ticks_equal: bool,
    pub tempo_map_equal: bool,
    pub meter_map_equal: bool,
    pub form_equal: bool,
    pub notes_equal: bool,
    pub lyric_layer_bindings_equal: bool,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuideComparison {
    pub riff_wave_header_valid: bool,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub samples_per_channel: u64,
    pub expected_samples_per_channel: u64,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportReport {
    pub schema: String,
    pub output_dir: String,
    pub receipt: String,
    pub receipt_sha256: String,
    pub artifacts: usize,
    pub midi_round_trip: bool,
    pub musicxml_round_trip: bool,
    pub rehearsal_guide_valid: bool,
    pub lead_sheet_valid: Option<bool>,
    pub piano_vocal_score_valid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrumental_score_valid: Option<bool>,
    pub shareable: bool,
    pub verified: bool,
}
