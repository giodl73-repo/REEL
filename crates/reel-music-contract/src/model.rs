//! Serialized model records shared by music tools and renderers.
use std::path::PathBuf;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::{AuthorityRef, DecisionRef, time::MusicalTimebase};

pub const SCHEMA: &str = "reel.music-model.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MusicModel {
    pub schema: String,
    pub model_id: String,
    pub source: SourceBinding,
    pub analyses: Vec<AnalysisBinding>,
    pub authority: AuthorityRef,
    pub musical_timebase: MusicalTimebase,
    pub duration_ticks: u64,
    pub tempo_map: Vec<TempoEvent>,
    pub meter_map: Vec<MeterEvent>,
    pub form: Vec<FormSection>,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub harmony: Vec<HarmonyEvent>,
    #[serde(default)]
    pub rhythm_cells: Vec<RhythmCell>,
    #[serde(default)]
    pub hooks: Vec<Hook>,
    #[serde(default)]
    pub lyric_layers: Vec<LyricLayer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_sheet: Option<LeadSheet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piano_vocal_score: Option<PianoVocalScore>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrumental_score: Option<InstrumentalScore>,
    #[serde(default)]
    pub expressive_timing: Vec<ExpressiveTiming>,
    pub unknowns: Vec<String>,
    pub review: Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceBinding {
    pub manifest: PathBuf,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub decoded_pcm_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisBinding {
    pub manifest: PathBuf,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub analysis_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TickRange {
    pub start: u64,
    pub end: u64,
}

impl TickRange {
    pub fn validate(&self, duration: u64, field: &str) -> Result<()> {
        if self.is_empty() || self.end > duration {
            bail!("{field} must be a non-empty half-open range within model duration");
        }
        Ok(())
    }

    pub fn len(&self) -> u64 {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TempoEvent {
    pub tick: u64,
    pub microseconds_per_quarter: u32,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MeterEvent {
    pub tick: u64,
    pub numerator: u8,
    pub denominator: u8,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FormSection {
    pub id: String,
    pub label: String,
    pub range: TickRange,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub id: String,
    pub role: PartRole,
    pub name: String,
    pub notes: Vec<Note>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartRole {
    Melody,
    Vocal,
    Bass,
    Harmony,
    Rhythm,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub id: String,
    pub voice: u8,
    pub start_tick: u64,
    pub duration_ticks: u64,
    pub midi_note: u8,
    pub velocity: u8,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HarmonyEvent {
    pub id: String,
    pub range: TickRange,
    pub symbol: String,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RhythmCell {
    pub id: String,
    pub range: TickRange,
    pub onset_offsets_ticks: Vec<u64>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub id: String,
    pub label: String,
    pub range: TickRange,
    pub element_refs: Vec<String>,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LyricLayer {
    pub id: String,
    pub kind: LyricLayerKind,
    pub language: String,
    pub path: PathBuf,
    pub sha256: String,
    pub authority: AuthorityRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LyricLayerKind {
    Canonical,
    AsSung,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LeadSheet {
    pub title: String,
    pub melody_part_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lyric_layer_id: Option<String>,
    #[serde(default)]
    pub underlay: Vec<LyricUnderlay>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PianoVocalScore {
    pub title: String,
    pub vocal_part_id: String,
    pub piano_right_hand_part_id: String,
    pub piano_left_hand_part_id: String,
    #[serde(default)]
    pub pickup_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentalScore {
    pub title: String,
    pub parts: Vec<InstrumentalScorePart>,
    #[serde(default)]
    pub pickup_ticks: u64,
    pub key_fifths: Option<i8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentalScorePart {
    pub id: String,
    pub name: String,
    pub staff_part_ids: Vec<String>,
    pub clef: InstrumentalClef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InstrumentalClef {
    Treble,
    Bass,
    Percussion,
    Grand,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LyricUnderlay {
    pub id: String,
    pub note_ids: Vec<String>,
    pub text_start_byte: u64,
    pub text_end_byte: u64,
    pub syllabic: Syllabic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Syllabic {
    Single,
    Begin,
    Middle,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExpressiveTiming {
    pub note_id: String,
    pub onset_offset_ticks: i32,
    pub duration_offset_ticks: i32,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProvenanceState {
    Observed,
    Inferred,
    HumanCorrected,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub state: ProvenanceState,
    #[serde(default)]
    pub evidence_refs: Vec<EvidenceRef>,
    pub rationale: String,
    pub correction_ref: Option<DecisionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRef {
    pub analysis_id: String,
    pub observation_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub status: String,
    pub required_roles: Vec<String>,
    #[serde(default)]
    pub decision_refs: Vec<DecisionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationReport {
    pub schema: String,
    pub model_id: String,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub source_contract_sha256: String,
    pub analysis_contract_sha256s: Vec<String>,
    pub duration_ticks: u64,
    pub tempo_events: usize,
    pub meter_events: usize,
    pub form_sections: usize,
    pub parts: usize,
    pub notes: usize,
    pub harmony_events: usize,
    pub rhythm_cells: usize,
    pub hooks: usize,
    pub lyric_layers: usize,
    pub human_corrected_events: usize,
    pub shareable: bool,
    pub verified: bool,
}
