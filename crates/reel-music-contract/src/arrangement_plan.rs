//! Records for the music arrangement plan and its bound model draft.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{AuthorityRef, DecisionRef, review::Review};

pub const SCHEMA: &str = "reel.music-arrangement-plan.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArrangementPlan {
    pub schema: String,
    pub arrangement_id: String,
    pub model_draft: DraftBinding,
    pub direction: Direction,
    pub ensemble: Ensemble,
    pub element_dispositions: Vec<ElementDisposition>,
    pub part_assignments: Vec<PartAssignment>,
    pub note_mappings: Vec<NoteMapping>,
    pub candidate_gate: CandidateGate,
    pub authority: AuthorityRef,
    pub review: Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Direction {
    pub label: String,
    pub objective: String,
    pub constraints: Vec<String>,
    pub decision: DecisionRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ensemble {
    pub maximum_instruments: u16,
    pub instruments: Vec<Instrument>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    pub id: String,
    pub family: String,
    pub function: String,
    pub midi_low: u8,
    pub midi_high: u8,
    pub maximum_simultaneous_notes: u16,
    pub techniques: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ElementDisposition {
    pub model_target_id: String,
    pub action: TransformAction,
    pub rationale: String,
    pub decision: Option<DecisionRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TransformAction {
    Preserve,
    Develop,
    Replace,
    Omit,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PartAssignment {
    pub source_part_id: String,
    pub action: TransformAction,
    pub instrument_ids: Vec<String>,
    pub rationale: String,
    pub decision: Option<DecisionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NoteMapping {
    pub id: String,
    pub source_note_id: String,
    pub instrument_id: String,
    pub action: TransformAction,
    pub start_tick: u64,
    pub duration_ticks: u64,
    pub midi_note: u8,
    pub velocity: u8,
    pub rationale: String,
    pub decision: Option<DecisionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateGate {
    pub required_checks: Vec<CandidateCheck>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CandidateCheck {
    ExactPlanBinding,
    ModelInheritance,
    RangeAndPolyphony,
    EditableScoreRoundTrip,
    AudibleComparison,
    HumanRecognition,
    HumanSelection,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DraftBinding {
    pub manifest: PathBuf,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub draft_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationReport {
    pub schema: String,
    pub arrangement_id: String,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub model_contract_sha256: String,
    pub model_targets: usize,
    pub preserved_targets: usize,
    pub developed_targets: usize,
    pub replaced_targets: usize,
    pub omitted_targets: usize,
    pub source_parts: usize,
    pub instruments: usize,
    pub mapped_notes: usize,
    pub candidate_checks: usize,
    pub complete_element_coverage: bool,
    pub complete_part_coverage: bool,
    pub playable_ranges: bool,
    pub polyphony_within_limits: bool,
    pub shareable: bool,
    pub verified: bool,
}
