use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

use anyhow::{Context, Result, anyhow, bail};
use reel_hash_kit::canonical_sha256;
use reel_music::export;
use reel_music_contract::{
    export::ScoreExportPlan,
    model::{LyricLayerKind, MusicModel, PartRole},
};
use serde::{Deserialize, Serialize};
use tempfile::Builder;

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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    ppq: u32,
    duration: u64,
    tempos: Vec<(u64, u32)>,
    meters: Vec<(u64, u8, u8)>,
    form: Vec<(u64, String, String)>,
    notes: Vec<NoteSnapshot>,
    lyrics: Vec<(String, String, String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct NoteSnapshot {
    part_id: String,
    voice: u8,
    start: u64,
    duration: u64,
    pitch: u8,
    velocity: u8,
}

pub(crate) struct NativeNoteClock {
    pub part_id: String,
    pub voice: u8,
    pub pitch: u8,
    pub velocity: u8,
    pub start: u64,
    pub release: u64,
}

/// Native REEL score MIDI only, not an external sound-renderer round trip.
pub(crate) fn native_note_clock(bytes: &[u8], rate: u32) -> Result<Vec<NativeNoteClock>> {
    if bytes.len() > 1024 * 1024
        || bytes.get(8..10) != Some(&[0, 1])
        || !(8000..=192000).contains(&rate)
    {
        bail!("native score MIDI format or byte budget");
    }
    let s = parse_midi_limited(bytes, 16_384, 4096)?;
    if s.ppq == 0
        || s.ppq >= 32768
        || s.notes.is_empty()
        || s.notes.len() > 16_384
        || s.tempos.first().map(|t| t.0) != Some(0)
        || s.tempos.iter().any(|t| t.1 == 0)
        || s.tempos.windows(2).any(|t| t[0].0 >= t[1].0)
    {
        bail!("native score MIDI clock contract");
    }
    let frame = |tick: u64| -> Result<u64> {
        let mut weighted = 0u128;
        for (i, &(start, tempo)) in s.tempos.iter().enumerate() {
            if tick <= start {
                break;
            }
            let end = s.tempos.get(i + 1).map(|t| t.0).unwrap_or(tick).min(tick);
            weighted = weighted
                .checked_add((end - start) as u128 * tempo as u128)
                .ok_or_else(|| anyhow!("native clock overflow"))?;
        }
        let numerator = weighted
            .checked_mul(rate as u128)
            .ok_or_else(|| anyhow!("native clock overflow"))?;
        let denominator = s.ppq as u128 * 1_000_000;
        Ok(((numerator + denominator / 2) / denominator).try_into()?)
    };
    s.notes
        .iter()
        .map(|n| {
            if n.pitch > 127 || n.velocity == 0 || n.velocity > 127 || n.duration == 0 {
                bail!("invalid native score note");
            }
            Ok(NativeNoteClock {
                part_id: n.part_id.clone(),
                voice: n.voice,
                pitch: n.pitch,
                velocity: n.velocity,
                start: frame(n.start)?,
                release: frame(
                    n.start
                        .checked_add(n.duration)
                        .ok_or_else(|| anyhow!("note overflow"))?,
                )?,
            })
        })
        .collect()
}

pub fn render(plan_path: &Path, model_path: &Path, output_dir: &Path) -> Result<ExportReport> {
    if output_dir.exists() {
        bail!(
            "score export output directory already exists: {}",
            output_dir.display()
        );
    }
    export::validate(plan_path, model_path)?;
    let plan = export::load(plan_path)?;
    let model = reel_music::model::load(model_path)?;
    let parent = output_dir.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let temporary = Builder::new()
        .prefix(".reel-score-export-")
        .tempdir_in(parent)?;
    let midi = write_midi(&model)?;
    let xml = write_musicxml(&model)?;
    let wav = write_guide_wav(&model, &plan)?;
    write_bytes(&temporary.path().join("score.mid"), &midi)?;
    write_bytes(&temporary.path().join("score.musicxml"), xml.as_bytes())?;
    write_bytes(&temporary.path().join("rehearsal-guide.wav"), &wav)?;
    if model.lead_sheet.is_some() {
        let lead_sheet = write_lead_sheet_svg(model_path, &model)?;
        write_bytes(
            &temporary.path().join("lead-sheet.svg"),
            lead_sheet.as_bytes(),
        )?;
    }
    if model.piano_vocal_score.is_some() {
        let score = write_piano_vocal_musicxml(model_path, &model)?;
        write_bytes(
            &temporary.path().join("piano-vocal.musicxml"),
            score.as_bytes(),
        )?;
    }
    if model.instrumental_score.is_some() {
        let score = write_instrumental_musicxml(&model)?;
        write_bytes(
            &temporary.path().join("instrumental-score.musicxml"),
            score.as_bytes(),
        )?;
    }

    let receipt = build_receipt(plan_path, model_path, temporary.path(), &plan, &model)?;
    let receipt_path = temporary.path().join("receipt.json");
    write_bytes(&receipt_path, &serde_json::to_vec_pretty(&receipt)?)?;
    let temporary_path = temporary.keep();
    fs::rename(&temporary_path, output_dir).with_context(|| {
        format!(
            "failed to publish score export {} from {}",
            output_dir.display(),
            temporary_path.display()
        )
    })?;
    report(output_dir, &receipt)
}

pub fn check(
    receipt_path: &Path,
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
) -> Result<ExportReport> {
    check_with_inputs(
        receipt_path,
        plan_path,
        model_path,
        output_dir,
        &mut reel_music::validation_inputs::ValidationInputs::filesystem(),
    )
}
pub fn check_with_inputs(
    receipt_path: &Path,
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
    inputs: &mut reel_music::validation_inputs::ValidationInputs<'_>,
) -> Result<ExportReport> {
    export::validate_with_inputs(plan_path, model_path, inputs)?;
    let bytes = inputs
        .read(receipt_path)
        .with_context(|| format!("failed to read {}", receipt_path.display()))?;
    let actual: ExportReceipt = serde_json::from_slice(&bytes)
        .with_context(|| format!("invalid score export receipt: {}", receipt_path.display()))?;
    let plan = export::load_with_inputs(plan_path, inputs)?;
    let model = reel_music::model::load_with_inputs(model_path, inputs)?;
    let expected =
        build_receipt_with_inputs(plan_path, model_path, output_dir, &plan, &model, inputs)?;
    if actual != expected {
        bail!("score export receipt or exported artifacts do not match current inputs");
    }
    report_with_inputs(output_dir, &actual, inputs)
}

fn build_receipt(
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
    plan: &ScoreExportPlan,
    model: &MusicModel,
) -> Result<ExportReceipt> {
    build_receipt_with_inputs(
        plan_path,
        model_path,
        output_dir,
        plan,
        model,
        &mut reel_music::validation_inputs::ValidationInputs::filesystem(),
    )
}
fn build_receipt_with_inputs(
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
    plan: &ScoreExportPlan,
    model: &MusicModel,
    inputs: &mut reel_music::validation_inputs::ValidationInputs<'_>,
) -> Result<ExportReceipt> {
    let expected = snapshot(model);
    let midi_path = output_dir.join("score.mid");
    let xml_path = output_dir.join("score.musicxml");
    let wav_path = output_dir.join("rehearsal-guide.wav");
    let midi_snapshot = parse_midi(&inputs.read(&midi_path)?)?;
    let xml_snapshot = parse_musicxml(&inputs.text(&xml_path)?)?;
    let midi_comparison = compare(&expected, &midi_snapshot);
    let xml_comparison = compare(&expected, &xml_snapshot);
    if !midi_comparison.passed || !xml_comparison.passed {
        bail!("score export failed independent round-trip comparison");
    }
    let guide = inspect_wav(
        &inputs.read(&wav_path)?,
        expected_guide_samples(model, plan)?,
    )?;
    if !guide.passed {
        bail!("rehearsal guide WAV validation failed");
    }
    let requests = plan
        .artifacts
        .iter()
        .map(|request| (request.filename.as_str(), request))
        .collect::<BTreeMap<_, _>>();
    let lead_sheet = if let Some(sheet) = &model.lead_sheet {
        let path = output_dir.join("lead-sheet.svg");
        let actual = inputs.text(&path)?;
        let expected_svg = write_lead_sheet_svg(model_path, model)?;
        let melody = model
            .parts
            .iter()
            .find(|part| part.id == sheet.melody_part_id)
            .expect("validated lead-sheet melody");
        let comparison = LeadSheetComparison {
            deterministic_svg_equal: actual == expected_svg,
            treble_clef: actual.contains("data-clef=\"treble\""),
            melody_notes: melody.notes.len(),
            harmony_symbols: model.harmony.len(),
            lyric_syllables: sheet.underlay.len(),
            passed: actual == expected_svg && actual.contains("data-clef=\"treble\""),
        };
        if !comparison.passed {
            bail!("lead-sheet SVG validation failed");
        }
        Some(comparison)
    } else {
        None
    };
    let piano_vocal_score = if let Some(score) = &model.piano_vocal_score {
        let path = output_dir.join("piano-vocal.musicxml");
        let actual = inputs.text(&path)?;
        let expected_xml = write_piano_vocal_musicxml(model_path, model)?;
        let measures = measure_spans(model, score.pickup_ticks)?.len();
        let part = |id: &str| {
            model
                .parts
                .iter()
                .find(|part| part.id == id)
                .expect("validated piano-vocal part")
        };
        let comparison = PianoVocalComparison {
            deterministic_musicxml_equal: actual == expected_xml,
            measured: actual.contains("reel:layout=\"piano-vocal\"")
                && actual.contains("<measure number=\"1\""),
            grand_staff: actual.contains("<staves>2</staves>")
                && actual.contains("<staff>1</staff>")
                && actual.contains("<staff>2</staff>"),
            measures,
            vocal_notes: part(&score.vocal_part_id).notes.len(),
            piano_right_hand_notes: part(&score.piano_right_hand_part_id).notes.len(),
            piano_left_hand_notes: part(&score.piano_left_hand_part_id).notes.len(),
            passed: actual == expected_xml
                && actual.contains("reel:layout=\"piano-vocal\"")
                && actual.contains("<staves>2</staves>"),
        };
        if !comparison.passed {
            bail!("piano-vocal MusicXML validation failed");
        }
        Some(comparison)
    } else {
        None
    };
    let instrumental_score = if let Some(score) = &model.instrumental_score {
        let actual = inputs.text(&output_dir.join("instrumental-score.musicxml"))?;
        let expected_xml = write_instrumental_musicxml(model)?;
        let fragments = verify_instrumental_fragments(&actual, model)?;
        let comparison = InstrumentalScoreComparison {
            deterministic_musicxml_equal: actual == expected_xml,
            measures: measure_spans(model, score.pickup_ticks)?.len(),
            score_parts: score.parts.len(),
            source_notes: model.parts.iter().map(|part| part.notes.len()).sum(),
            written_fragments: fragments,
            all_source_pitches_and_intervals_equal: true,
            passed: actual == expected_xml,
        };
        if !comparison.passed {
            bail!("instrumental MusicXML validation failed");
        }
        Some(comparison)
    } else {
        None
    };
    let mut expected_artifacts = vec![
        ("midi-smf", "score.mid"),
        ("musicxml-score-partwise", "score.musicxml"),
        ("rehearsal-guide-wav", "rehearsal-guide.wav"),
    ];
    if lead_sheet.is_some() {
        expected_artifacts.push(("printable-lead-sheet-svg", "lead-sheet.svg"));
    }
    if piano_vocal_score.is_some() {
        expected_artifacts.push(("piano-vocal-musicxml", "piano-vocal.musicxml"));
    }
    if instrumental_score.is_some() {
        expected_artifacts.push(("instrumental-score-musicxml", "instrumental-score.musicxml"));
    }
    let mut artifacts = Vec::new();
    for (kind, filename) in expected_artifacts {
        let request = requests
            .get(filename)
            .ok_or_else(|| anyhow!("plan does not request {filename}"))?;
        if request.kind != kind {
            bail!("plan artifact kind mismatch for {filename}");
        }
        let path = output_dir.join(filename);
        artifacts.push(ArtifactReceipt {
            kind: kind.into(),
            filename: filename.into(),
            sha256: inputs.sha256(&path)?,
            bytes: inputs.len(&path)?,
            adapter: request.adapter.clone(),
            adapter_version: request.adapter_version.clone(),
        });
    }
    let mut limitations = vec![
        "round-trip proves the declared structural fields, not notation layout or playability".into(),
        "the square-wave guide is for pitch and timing rehearsal, not creative scoring or mastering".into(),
        "technical verification is not human approval, rights clearance, or publication authorization".into(),
    ];
    if lead_sheet.is_some() {
        limitations.push("lead-sheet SVG is deterministic rehearsal engraving; a musician must review spacing, page turns, enharmonic spelling, and playability".into());
    } else {
        limitations.push("lyric bindings preserve layer identities and hashes; no lead-sheet underlay was declared".into());
    }
    if piano_vocal_score.is_some() {
        limitations.push("piano-vocal MusicXML preserves declared notes in measured vocal and grand-staff layout; an external notation application and a human musician must review engraving, page turns, fingering, and playability".into());
    }
    if instrumental_score.is_some() {
        limitations.push("measured instrumental MusicXML preserves every declared part, source note, bar-crossing tie and interval; external engraving and musical playability still require review".into());
    }
    Ok(ExportReceipt {
        schema: RECEIPT_SCHEMA.into(),
        export_id: plan.export_id.clone(),
        plan_sha256: inputs.sha256(plan_path)?,
        plan_contract_sha256: canonical_sha256(plan)?,
        model_manifest_sha256: inputs.sha256(model_path)?,
        model_contract_sha256: canonical_sha256(model)?,
        artifacts,
        round_trip: RoundTripReceipt {
            midi: midi_comparison,
            musicxml: xml_comparison,
            rehearsal_guide: guide,
            lead_sheet,
            piano_vocal_score,
            instrumental_score,
        },
        limitations,
        shareable: false,
        verified: true,
    })
}

fn report(output_dir: &Path, receipt: &ExportReceipt) -> Result<ExportReport> {
    report_with_inputs(
        output_dir,
        receipt,
        &mut reel_music::validation_inputs::ValidationInputs::filesystem(),
    )
}
fn report_with_inputs(
    output_dir: &Path,
    receipt: &ExportReceipt,
    inputs: &mut reel_music::validation_inputs::ValidationInputs<'_>,
) -> Result<ExportReport> {
    let receipt_path = output_dir.join("receipt.json");
    Ok(ExportReport {
        schema: RECEIPT_SCHEMA.into(),
        output_dir: output_dir.display().to_string(),
        receipt: receipt_path.display().to_string(),
        receipt_sha256: inputs.sha256(&receipt_path)?,
        artifacts: receipt.artifacts.len(),
        midi_round_trip: receipt.round_trip.midi.passed,
        musicxml_round_trip: receipt.round_trip.musicxml.passed,
        rehearsal_guide_valid: receipt.round_trip.rehearsal_guide.passed,
        lead_sheet_valid: receipt
            .round_trip
            .lead_sheet
            .as_ref()
            .map(|value| value.passed),
        piano_vocal_score_valid: receipt
            .round_trip
            .piano_vocal_score
            .as_ref()
            .map(|value| value.passed),
        instrumental_score_valid: receipt
            .round_trip
            .instrumental_score
            .as_ref()
            .map(|value| value.passed),
        shareable: false,
        verified: true,
    })
}

fn snapshot(model: &MusicModel) -> Snapshot {
    let mut notes = model
        .parts
        .iter()
        .flat_map(|part| {
            part.notes.iter().map(|note| NoteSnapshot {
                part_id: part.id.clone(),
                voice: note.voice,
                start: note.start_tick,
                duration: note.duration_ticks,
                pitch: note.midi_note,
                velocity: note.velocity,
            })
        })
        .collect::<Vec<_>>();
    notes.sort();
    Snapshot {
        ppq: model.musical_timebase.pulses_per_quarter,
        duration: model.duration_ticks,
        tempos: model
            .tempo_map
            .iter()
            .map(|event| (event.tick, event.microseconds_per_quarter))
            .collect(),
        meters: model
            .meter_map
            .iter()
            .map(|event| (event.tick, event.numerator, event.denominator))
            .collect(),
        form: model
            .form
            .iter()
            .map(|section| {
                (
                    section.range.start,
                    section.id.clone(),
                    section.label.clone(),
                )
            })
            .collect(),
        notes,
        lyrics: model
            .lyric_layers
            .iter()
            .map(|layer| {
                (
                    layer.id.clone(),
                    lyric_kind(layer.kind).into(),
                    layer.language.clone(),
                    layer.sha256.clone(),
                )
            })
            .collect(),
    }
}

fn write_lead_sheet_svg(model_path: &Path, model: &MusicModel) -> Result<String> {
    let sheet = model
        .lead_sheet
        .as_ref()
        .ok_or_else(|| anyhow!("music model does not declare a lead sheet"))?;
    let melody = model
        .parts
        .iter()
        .find(|part| part.id == sheet.melody_part_id)
        .ok_or_else(|| anyhow!("validated lead-sheet melody is missing"))?;
    let mut notes = melody.notes.iter().collect::<Vec<_>>();
    notes.sort_by_key(|note| (note.start_tick, note.voice, note.midi_note));
    let lyric_text = if let Some(layer_id) = &sheet.lyric_layer_id {
        let layer = model
            .lyric_layers
            .iter()
            .find(|layer| &layer.id == layer_id)
            .ok_or_else(|| anyhow!("validated lead-sheet lyric layer is missing"))?;
        let path = if layer.path.is_absolute() {
            layer.path.clone()
        } else {
            model_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(&layer.path)
        };
        Some(fs::read_to_string(path)?)
    } else {
        None
    };
    let mut lyrics = BTreeMap::<&str, (String, bool)>::new();
    if let Some(text) = &lyric_text {
        for item in &sheet.underlay {
            let start = usize::try_from(item.text_start_byte)?;
            let end = usize::try_from(item.text_end_byte)?;
            let syllable = text[start..end].to_string();
            for (index, note_id) in item.note_ids.iter().enumerate() {
                lyrics.insert(
                    note_id,
                    (
                        if index == 0 {
                            syllable.clone()
                        } else {
                            String::new()
                        },
                        index > 0,
                    ),
                );
            }
        }
    }
    let per_system = 12usize;
    let systems = notes.len().div_ceil(per_system).max(1);
    let width = 1_100usize;
    let height = 80 + systems * 150;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" role=\"img\" data-clef=\"treble\">\n"
    );
    svg.push_str("<style>text{font-family:serif;fill:#111}.title{font-size:24px;font-weight:bold}.chord{font-size:16px;font-weight:bold}.lyric{font-size:15px}.meta{font-size:11px;fill:#555}.staff{stroke:#222;stroke-width:1}.stem{stroke:#111;stroke-width:1.5}.note{fill:#111}</style>\n");
    svg.push_str(&format!(
        "<text class=\"title\" x=\"40\" y=\"34\">{}</text>\n",
        xml_escape(&sheet.title)
    ));
    for system in 0..systems {
        let staff_y = 80 + system * 150;
        svg.push_str(&format!(
            "<text x=\"42\" y=\"{}\" font-size=\"42\">𝄞</text>\n",
            staff_y + 32
        ));
        for line in 0..5 {
            let y = staff_y + line * 10;
            svg.push_str(&format!(
                "<line class=\"staff\" x1=\"80\" y1=\"{y}\" x2=\"1060\" y2=\"{y}\"/>\n"
            ));
        }
    }
    let mut last_harmony = None::<&str>;
    for (index, note) in notes.iter().enumerate() {
        let system = index / per_system;
        let column = index % per_system;
        let x = 115 + column * 78;
        let staff_y = 80 + system * 150;
        let y = (staff_y as i32 + 20 - (i32::from(note.midi_note) - 71) * 2)
            .clamp(staff_y as i32 - 18, staff_y as i32 + 58);
        if let Some(section) = model
            .form
            .iter()
            .find(|section| section.range.start == note.start_tick)
        {
            svg.push_str(&format!(
                "<text class=\"meta\" x=\"{x}\" y=\"{}\">{}</text>\n",
                staff_y - 34,
                xml_escape(&section.label)
            ));
        }
        if let Some(harmony) = model.harmony.iter().find(|harmony| {
            harmony.range.start <= note.start_tick && note.start_tick < harmony.range.end
        }) {
            if last_harmony != Some(harmony.id.as_str()) {
                svg.push_str(&format!(
                    "<text class=\"chord\" x=\"{x}\" y=\"{}\">{}</text>\n",
                    staff_y - 12,
                    xml_escape(&harmony.symbol)
                ));
                last_harmony = Some(&harmony.id);
            }
        }
        svg.push_str(&format!("<g data-note-id=\"{}\" data-start-tick=\"{}\" data-duration-ticks=\"{}\" data-midi-note=\"{}\"><ellipse class=\"note\" cx=\"{x}\" cy=\"{y}\" rx=\"7\" ry=\"5\" transform=\"rotate(-18 {x} {y})\"/><line class=\"stem\" x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{}\"/></g>\n", xml_escape(&note.id), note.start_tick, note.duration_ticks, note.midi_note, x + 6, x + 6, y - 30));
        if let Some((syllable, melisma)) = lyrics.get(note.id.as_str()) {
            if !syllable.is_empty() {
                svg.push_str(&format!(
                    "<text class=\"lyric\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>\n",
                    staff_y + 82,
                    xml_escape(syllable)
                ));
            }
            if *melisma {
                svg.push_str(&format!(
                    "<line class=\"staff\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>\n",
                    x - 18,
                    staff_y + 76,
                    x + 18,
                    staff_y + 76
                ));
            }
        }
    }
    svg.push_str(&format!("<text class=\"meta\" x=\"40\" y=\"{}\">Deterministic rehearsal lead sheet — musician engraving and playability review required.</text>\n</svg>\n", height - 18));
    Ok(svg)
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn compare(expected: &Snapshot, actual: &Snapshot) -> Comparison {
    let result = Comparison {
        duration_ticks_equal: expected.duration == actual.duration && expected.ppq == actual.ppq,
        tempo_map_equal: expected.tempos == actual.tempos,
        meter_map_equal: expected.meters == actual.meters,
        form_equal: expected.form == actual.form,
        notes_equal: expected.notes == actual.notes,
        lyric_layer_bindings_equal: expected.lyrics == actual.lyrics,
        passed: false,
    };
    Comparison {
        passed: result.duration_ticks_equal
            && result.tempo_map_equal
            && result.meter_map_equal
            && result.form_equal
            && result.notes_equal
            && result.lyric_layer_bindings_equal,
        ..result
    }
}

fn lyric_kind(kind: LyricLayerKind) -> &'static str {
    match kind {
        LyricLayerKind::Canonical => "canonical",
        LyricLayerKind::AsSung => "as-sung",
    }
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.flush()?;
    Ok(())
}

#[derive(Clone)]
struct MidiEvent {
    tick: u64,
    priority: u8,
    bytes: Vec<u8>,
}

fn write_midi(model: &MusicModel) -> Result<Vec<u8>> {
    let mut tracks = Vec::new();
    let mut conductor = Vec::new();
    for tempo in &model.tempo_map {
        let value = tempo.microseconds_per_quarter;
        conductor.push(MidiEvent {
            tick: tempo.tick,
            priority: 10,
            bytes: vec![
                0xff,
                0x51,
                0x03,
                (value >> 16) as u8,
                (value >> 8) as u8,
                value as u8,
            ],
        });
    }
    for meter in &model.meter_map {
        conductor.push(MidiEvent {
            tick: meter.tick,
            priority: 20,
            bytes: vec![
                0xff,
                0x58,
                0x04,
                meter.numerator,
                meter.denominator.trailing_zeros() as u8,
                24,
                8,
            ],
        });
    }
    for section in &model.form {
        meta_text(
            &mut conductor,
            section.range.start,
            30,
            0x06,
            &format!(
                "REEL_FORM:{}",
                serde_json::to_string(&(section.id.as_str(), section.label.as_str()))?
            ),
        )?;
    }
    for lyric in &model.lyric_layers {
        meta_text(
            &mut conductor,
            0,
            40,
            0x01,
            &format!(
                "REEL_LYRIC:{}",
                serde_json::to_string(&(
                    lyric.id.as_str(),
                    lyric_kind(lyric.kind),
                    lyric.language.as_str(),
                    lyric.sha256.as_str()
                ))?
            ),
        )?;
    }
    tracks.push(encode_track(conductor, model.duration_ticks)?);
    for part in &model.parts {
        let mut events = Vec::new();
        meta_text(
            &mut events,
            0,
            0,
            0x03,
            &format!(
                "REEL_PART:{}",
                serde_json::to_string(&(part.id.as_str(), part.name.as_str()))?
            ),
        )?;
        for note in &part.notes {
            let channel = note.voice - 1;
            events.push(MidiEvent {
                tick: note.start_tick,
                priority: 100,
                bytes: vec![0x90 | channel, note.midi_note, note.velocity],
            });
            events.push(MidiEvent {
                tick: note.start_tick + note.duration_ticks,
                priority: 50,
                bytes: vec![0x80 | channel, note.midi_note, 0],
            });
        }
        tracks.push(encode_track(events, model.duration_ticks)?);
    }
    let mut out = b"MThd".to_vec();
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&(tracks.len() as u16).to_be_bytes());
    out.extend_from_slice(&(model.musical_timebase.pulses_per_quarter as u16).to_be_bytes());
    for track in tracks {
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(track.len() as u32).to_be_bytes());
        out.extend_from_slice(&track);
    }
    Ok(out)
}

fn meta_text(
    events: &mut Vec<MidiEvent>,
    tick: u64,
    priority: u8,
    kind: u8,
    text: &str,
) -> Result<()> {
    let mut bytes = vec![0xff, kind];
    vlq(text.len() as u64, &mut bytes)?;
    bytes.extend_from_slice(text.as_bytes());
    events.push(MidiEvent {
        tick,
        priority,
        bytes,
    });
    Ok(())
}

fn encode_track(mut events: Vec<MidiEvent>, duration: u64) -> Result<Vec<u8>> {
    events.sort_by(|a, b| (a.tick, a.priority, &a.bytes).cmp(&(b.tick, b.priority, &b.bytes)));
    let mut out = Vec::new();
    let mut cursor = 0;
    for event in events {
        if event.tick < cursor || event.tick > duration {
            bail!("MIDI event is outside canonical track duration");
        }
        vlq(event.tick - cursor, &mut out)?;
        out.extend_from_slice(&event.bytes);
        cursor = event.tick;
    }
    vlq(duration - cursor, &mut out)?;
    out.extend_from_slice(&[0xff, 0x2f, 0x00]);
    Ok(out)
}

fn vlq(mut value: u64, out: &mut Vec<u8>) -> Result<()> {
    if value > 0x0fff_ffff {
        bail!("MIDI delta exceeds the four-byte VLQ limit");
    }
    let mut buffer = [0u8; 4];
    let mut index = 3;
    buffer[index] = (value & 0x7f) as u8;
    while {
        value >>= 7;
        value != 0
    } {
        index -= 1;
        buffer[index] = ((value & 0x7f) as u8) | 0x80;
    }
    out.extend_from_slice(&buffer[index..]);
    Ok(())
}

fn parse_midi(bytes: &[u8]) -> Result<Snapshot> {
    parse_midi_limited(bytes, usize::MAX, usize::MAX)
}

fn parse_midi_limited(bytes: &[u8], max_notes: usize, max_marker_bytes: usize) -> Result<Snapshot> {
    if bytes.len() < 14
        || &bytes[..4] != b"MThd"
        || u32::from_be_bytes(bytes[4..8].try_into()?) != 6
    {
        bail!("invalid MIDI header");
    }
    let track_count = u16::from_be_bytes(bytes[10..12].try_into()?) as usize;
    if max_notes != usize::MAX && track_count > 65 {
        bail!("native track budget");
    }
    let ppq = u16::from_be_bytes(bytes[12..14].try_into()?) as u32;
    let mut offset: usize = 14;
    let mut tempos = Vec::new();
    let mut meters = Vec::new();
    let mut form = Vec::new();
    let mut lyrics = Vec::new();
    let mut notes = Vec::new();
    let mut duration = None;
    for track_index in 0..track_count {
        let chunk_header_end = offset
            .checked_add(8)
            .ok_or_else(|| anyhow!("MIDI track header offset overflow"))?;
        let chunk_header = bytes
            .get(offset..chunk_header_end)
            .ok_or_else(|| anyhow!("truncated MIDI track header"))?;
        if &chunk_header[..4] != b"MTrk" {
            bail!("missing MIDI track chunk");
        }
        let length = u32::from_be_bytes(chunk_header[4..8].try_into()?) as usize;
        offset = chunk_header_end;
        let track_end = offset
            .checked_add(length)
            .ok_or_else(|| anyhow!("MIDI track length overflow"))?;
        let track = bytes
            .get(offset..track_end)
            .ok_or_else(|| anyhow!("truncated MIDI track"))?;
        offset = track_end;
        let parsed = parse_midi_track(
            track,
            track_index,
            max_notes.saturating_sub(notes.len()),
            max_marker_bytes,
        )?;
        if track_index == 0 {
            if max_notes != usize::MAX && !parsed.notes.is_empty() {
                bail!("native conductor contains notes");
            }
            tempos = parsed.tempos;
            meters = parsed.meters;
            form = parsed.form;
            lyrics = parsed.lyrics;
            duration = Some(parsed.duration);
        } else {
            if duration != Some(parsed.duration) {
                bail!("MIDI track durations disagree");
            }
            notes.extend(parsed.notes);
        }
    }
    if offset != bytes.len() {
        bail!("trailing bytes after MIDI tracks");
    }
    notes.sort();
    Ok(Snapshot {
        ppq,
        duration: duration.ok_or_else(|| anyhow!("MIDI has no conductor track"))?,
        tempos,
        meters,
        form,
        notes,
        lyrics,
    })
}

struct ParsedTrack {
    duration: u64,
    tempos: Vec<(u64, u32)>,
    meters: Vec<(u64, u8, u8)>,
    form: Vec<(u64, String, String)>,
    lyrics: Vec<(String, String, String, String)>,
    notes: Vec<NoteSnapshot>,
}

fn parse_midi_track(
    bytes: &[u8],
    track_index: usize,
    max_notes: usize,
    max_marker_bytes: usize,
) -> Result<ParsedTrack> {
    let mut pos = 0;
    let mut tick = 0u64;
    let mut part_id = None;
    let mut active = BTreeMap::<(u8, u8), (u64, u8)>::new();
    let mut parsed = ParsedTrack {
        duration: 0,
        tempos: vec![],
        meters: vec![],
        form: vec![],
        lyrics: vec![],
        notes: vec![],
    };
    while pos < bytes.len() {
        tick = tick
            .checked_add(read_vlq(bytes, &mut pos)?)
            .ok_or_else(|| anyhow!("MIDI tick overflow"))?;
        let status = *bytes
            .get(pos)
            .ok_or_else(|| anyhow!("truncated MIDI event"))?;
        pos += 1;
        if status == 0xff {
            let kind = *bytes
                .get(pos)
                .ok_or_else(|| anyhow!("truncated MIDI meta event"))?;
            pos += 1;
            let length = read_vlq(bytes, &mut pos)? as usize;
            let data = bytes
                .get(pos..pos + length)
                .ok_or_else(|| anyhow!("truncated MIDI meta payload"))?;
            pos += length;
            match kind {
                0x51 if track_index > 0 && max_notes != usize::MAX => {
                    bail!("external part-track tempo is not native score MIDI");
                }
                0x2f => {
                    if length != 0 {
                        bail!("invalid MIDI end-of-track");
                    }
                    parsed.duration = tick;
                    break;
                }
                0x51 if track_index == 0 && length == 3 => parsed.tempos.push((
                    tick,
                    ((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32,
                )),
                0x58 if track_index == 0 && length == 4 => parsed.meters.push((
                    tick,
                    data[0],
                    1u8.checked_shl(data[1] as u32)
                        .ok_or_else(|| anyhow!("invalid MIDI meter denominator"))?,
                )),
                0x06 if track_index == 0 => {
                    let text = std::str::from_utf8(data)?;
                    let payload = text
                        .strip_prefix("REEL_FORM:")
                        .ok_or_else(|| anyhow!("invalid REEL MIDI form marker"))?;
                    let (id, label): (String, String) = serde_json::from_str(payload)?;
                    parsed.form.push((tick, id, label));
                }
                0x01 if track_index == 0 => {
                    let text = std::str::from_utf8(data)?;
                    let payload = text
                        .strip_prefix("REEL_LYRIC:")
                        .ok_or_else(|| anyhow!("invalid REEL MIDI lyric binding"))?;
                    parsed.lyrics.push(serde_json::from_str(payload)?);
                }
                0x03 if track_index > 0 => {
                    if max_notes != usize::MAX && part_id.is_some() {
                        bail!("duplicate native part marker");
                    }
                    if data.len() > max_marker_bytes {
                        bail!("native part marker budget");
                    }
                    let text = std::str::from_utf8(data)?;
                    let payload = text
                        .strip_prefix("REEL_PART:")
                        .ok_or_else(|| anyhow!("invalid REEL MIDI part marker"))?;
                    let (id, _name): (String, String) = serde_json::from_str(payload)?;
                    part_id = Some(id);
                }
                _ => {}
            }
        } else if status & 0xf0 == 0x90 || status & 0xf0 == 0x80 {
            let pitch = *bytes
                .get(pos)
                .ok_or_else(|| anyhow!("truncated MIDI note"))?;
            let velocity = *bytes
                .get(pos + 1)
                .ok_or_else(|| anyhow!("truncated MIDI note"))?;
            pos += 2;
            let key = (status & 0x0f, pitch);
            if status & 0xf0 == 0x90 && velocity != 0 {
                if active.insert(key, (tick, velocity)).is_some() {
                    bail!("overlapping identical MIDI note/channel pair");
                }
            } else {
                let (start, start_velocity) = active
                    .remove(&key)
                    .ok_or_else(|| anyhow!("MIDI note-off has no note-on"))?;
                if parsed.notes.len() >= max_notes {
                    bail!("native score note budget");
                }
                parsed.notes.push(NoteSnapshot {
                    part_id: part_id
                        .clone()
                        .ok_or_else(|| anyhow!("MIDI note track lacks part marker"))?,
                    voice: key.0 + 1,
                    start,
                    duration: tick - start,
                    pitch,
                    velocity: start_velocity,
                });
            }
        } else {
            bail!("unsupported MIDI event status {status:#x}");
        }
    }
    if parsed.duration == 0 || !active.is_empty() || (max_notes != usize::MAX && pos != bytes.len())
    {
        bail!("incomplete MIDI track");
    }
    Ok(parsed)
}

fn read_vlq(bytes: &[u8], pos: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for _ in 0..4 {
        let byte = *bytes
            .get(*pos)
            .ok_or_else(|| anyhow!("truncated MIDI VLQ"))?;
        *pos += 1;
        value = (value << 7) | (byte & 0x7f) as u64;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    bail!("MIDI VLQ exceeds four bytes")
}

fn bpm_string(microseconds_per_quarter: u32) -> String {
    let denominator = microseconds_per_quarter as u64;
    let scaled = (60_000_000u64 * 1_000_000 + denominator / 2) / denominator;
    format!("{}.{:06}", scaled / 1_000_000, scaled % 1_000_000)
}

#[derive(Debug, Clone, Copy)]
struct MeasureSpan {
    number: usize,
    start: u64,
    end: u64,
    numerator: u8,
    denominator: u8,
    implicit: bool,
}

fn measure_spans(model: &MusicModel, pickup_ticks: u64) -> Result<Vec<MeasureSpan>> {
    let ppq = u64::from(model.musical_timebase.pulses_per_quarter);
    let mut measures = Vec::new();
    let mut start = 0u64;
    let mut number = 1usize;
    let mut meter_index = 0usize;
    while start < model.duration_ticks {
        while meter_index + 1 < model.meter_map.len()
            && model.meter_map[meter_index + 1].tick == start
        {
            meter_index += 1;
        }
        let meter = &model.meter_map[meter_index];
        if meter.tick > start {
            bail!("piano-vocal meter changes must occur at measure boundaries");
        }
        let numerator = ppq
            .checked_mul(4)
            .and_then(|value| value.checked_mul(u64::from(meter.numerator)))
            .ok_or_else(|| anyhow!("piano-vocal measure duration overflow"))?;
        if numerator % u64::from(meter.denominator) != 0 {
            bail!("piano-vocal meter is not integral at the declared PPQ");
        }
        let full = numerator / u64::from(meter.denominator);
        let requested = if number == 1 && pickup_ticks > 0 {
            pickup_ticks
        } else {
            full
        };
        let end = start.saturating_add(requested).min(model.duration_ticks);
        if let Some(next) = model.meter_map.get(meter_index + 1) {
            if next.tick > start && next.tick < end {
                bail!("piano-vocal meter changes must occur at measure boundaries");
            }
        }
        measures.push(MeasureSpan {
            number,
            start,
            end,
            numerator: meter.numerator,
            denominator: meter.denominator,
            implicit: (number == 1 && pickup_ticks > 0) || end - start != full,
        });
        start = end;
        number += 1;
    }
    Ok(measures)
}

fn write_piano_vocal_musicxml(model_path: &Path, model: &MusicModel) -> Result<String> {
    let score = model
        .piano_vocal_score
        .as_ref()
        .ok_or_else(|| anyhow!("music model does not declare a piano-vocal score"))?;
    let part = |id: &str| {
        model
            .parts
            .iter()
            .find(|part| part.id == id)
            .ok_or_else(|| anyhow!("validated piano-vocal part is missing"))
    };
    let vocal = part(&score.vocal_part_id)?;
    let right = part(&score.piano_right_hand_part_id)?;
    let left = part(&score.piano_left_hand_part_id)?;
    let measures = measure_spans(model, score.pickup_ticks)?;
    let lyrics = lead_sheet_lyrics(model_path, model)?;
    let ppq = model.musical_timebase.pulses_per_quarter;
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<score-partwise version=\"4.0\" xmlns:reel=\"https://github.com/giodl73-repo/REEL/ns/music-score/v0.1\" reel:layout=\"piano-vocal\" reel:duration-ticks=\"{}\">\n",
        model.duration_ticks
    ));
    xml.push_str(&format!(
        "  <work><work-title>{}</work-title></work>\n  <identification><encoding><software>REEL Piano/Vocal MusicXML adapter 0.1.0</software></encoding></identification>\n",
        escape(&score.title)
    ));
    xml.push_str("  <part-list>\n");
    xml.push_str(&format!("    <score-part id=\"PV1\" reel:part-id=\"{}\"><part-name>Voice</part-name></score-part>\n", escape(&vocal.id)));
    xml.push_str("    <score-part id=\"PV2\" reel:part-id=\"piano-grand-staff\"><part-name>Piano</part-name></score-part>\n  </part-list>\n");
    xml.push_str(&write_measured_part(
        "PV1",
        vocal,
        None,
        &measures,
        model,
        ppq,
        Some(&lyrics),
        true,
        None,
        None,
        None,
    )?);
    xml.push_str(&write_measured_part(
        "PV2",
        right,
        Some(left),
        &measures,
        model,
        ppq,
        None,
        false,
        None,
        None,
        None,
    )?);
    xml.push_str("</score-partwise>\n");
    Ok(xml)
}

fn write_instrumental_musicxml(model: &MusicModel) -> Result<String> {
    use reel_music_contract::model::InstrumentalClef;
    let score = model
        .instrumental_score
        .as_ref()
        .ok_or_else(|| anyhow!("instrumental score is absent"))?;
    let measures = measure_spans(model, score.pickup_ticks)?;
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<score-partwise version=\"4.0\" xmlns:reel=\"https://github.com/giodl73-repo/REEL/ns/music-score/v0.1\" reel:layout=\"instrumental\" reel:duration-ticks=\"{}\">\n",
        model.duration_ticks
    );
    xml.push_str(&format!("  <work><work-title>{}</work-title></work>\n  <identification><encoding><software>REEL Measured Instrumental MusicXML adapter 0.1.0</software></encoding></identification>\n  <part-list>\n", escape(&score.title)));
    for (i, group) in score.parts.iter().enumerate() {
        xml.push_str(&format!(
            "    <score-part id=\"IS{}\" reel:layout-part-id=\"{}\"><part-name>{}</part-name>",
            i + 1,
            escape(&group.id),
            escape(&group.name)
        ));
        if group.clef == InstrumentalClef::Percussion {
            let part = model
                .parts
                .iter()
                .find(|p| p.id == group.staff_part_ids[0])
                .expect("validated percussion part");
            let pitches = part
                .notes
                .iter()
                .map(|n| n.midi_note)
                .collect::<BTreeSet<_>>();
            for pitch in &pitches {
                xml.push_str(&format!("<score-instrument id=\"IS{}-N{pitch}\"><instrument-name>GM percussion {pitch}</instrument-name></score-instrument>",i+1));
            }
            for pitch in &pitches {
                xml.push_str(&format!("<midi-instrument id=\"IS{}-N{pitch}\"><midi-channel>10</midi-channel><midi-unpitched>{}</midi-unpitched></midi-instrument>",i+1,u16::from(*pitch)+1));
            }
        }
        xml.push_str("</score-part>\n");
    }
    xml.push_str("  </part-list>\n");
    for (i, group) in score.parts.iter().enumerate() {
        let source_part = |id: &str| {
            model
                .parts
                .iter()
                .find(|p| p.id == id)
                .ok_or_else(|| anyhow!("validated instrumental source part is absent"))
        };
        let first = source_part(&group.staff_part_ids[0])?;
        let second = group
            .staff_part_ids
            .get(1)
            .map(|id| source_part(id))
            .transpose()?;
        let clefs = match group.clef {
            InstrumentalClef::Treble => "<clef><sign>G</sign><line>2</line></clef>",
            InstrumentalClef::Bass => "<clef><sign>F</sign><line>4</line></clef>",
            InstrumentalClef::Percussion => "<clef><sign>percussion</sign></clef>",
            InstrumentalClef::Grand => {
                "<staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>F</sign><line>4</line></clef>"
            }
        };
        xml.push_str(&write_measured_part(
            &format!("IS{}", i + 1),
            first,
            second,
            &measures,
            model,
            model.musical_timebase.pulses_per_quarter,
            None,
            i == 0,
            Some(clefs),
            score.key_fifths,
            (group.clef == InstrumentalClef::Percussion)
                .then_some(format!("IS{}", i + 1))
                .as_deref(),
        )?);
    }
    xml.push_str("</score-partwise>\n");
    Ok(xml)
}

fn verify_instrumental_fragments(xml: &str, model: &MusicModel) -> Result<usize> {
    let score = model
        .instrumental_score
        .as_ref()
        .ok_or_else(|| anyhow!("instrumental score absent"))?;
    let expected = model
        .parts
        .iter()
        .flat_map(|part| {
            part.notes
                .iter()
                .map(move |note| (note.id.clone(), (part.id.clone(), note)))
        })
        .collect::<BTreeMap<_, _>>();
    let layout = score
        .parts
        .iter()
        .enumerate()
        .flat_map(|(i, group)| {
            group
                .staff_part_ids
                .iter()
                .enumerate()
                .map(move |(staff, id)| (id.clone(), (format!("IS{}", i + 1), staff + 1)))
        })
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeMap::<String, Vec<(u64, u64)>>::new();
    let mut part_cursor = 0;
    let mut fragments = 0;
    while let Some(offset) = xml[part_cursor..].find("<part ") {
        let (body, open, end) = element(xml, "part", part_cursor + offset)?;
        let part_id = attr(open, "id")?;
        let mut note_cursor = 0;
        while let Some(offset) = body[note_cursor..].find("<note ") {
            let (content, open, end) = element(body, "note", note_cursor + offset)?;
            let id = unescape(attr(open, "reel:note-id")?);
            let (source_id, note) = expected
                .get(&id)
                .ok_or_else(|| anyhow!("unknown instrumental note identity"))?;
            let (group_id, staff) = &layout[source_id];
            let actual_staff: usize = text_between(content, "staff", 0)?.0.parse()?;
            let actual_voice: u8 = text_between(content, "voice", 0)?.0.parse()?;
            let source_start: u64 = attr(open, "reel:source-start-tick")?.parse()?;
            let source_duration: u64 = attr(open, "reel:source-duration-ticks")?.parse()?;
            let alter: i8 = if content.contains("<alter>") {
                text_between(content, "alter", 0)?.0.parse()?
            } else {
                0
            };
            let pitch = if content.contains("<unpitched>") {
                attr(open, "reel:midi-note")?.parse()?
            } else {
                let octave: i8 = text_between(content, "octave", 0)?.0.parse()?;
                xml_pitch(&text_between(content, "step", 0)?.0, alter, octave)?
            };
            if part_id != group_id
                || actual_staff != *staff
                || actual_voice != note.voice
                || source_start != note.start_tick
                || source_duration != note.duration_ticks
                || pitch != note.midi_note
            {
                bail!("instrumental note pitch, source clock, voice or staff differs");
            }
            let start: u64 = attr(open, "reel:start-tick")?.parse()?;
            let duration: u64 = text_between(content, "duration", 0)?.0.parse()?;
            let end_tick = start
                .checked_add(duration)
                .ok_or_else(|| anyhow!("instrumental fragment overflow"))?;
            if duration == 0
                || start < note.start_tick
                || end_tick > note.start_tick + note.duration_ticks
            {
                bail!("instrumental fragment exceeds source note");
            }
            seen.entry(id).or_default().push((start, end_tick));
            fragments += 1;
            note_cursor = end;
        }
        part_cursor = end;
    }
    if seen.len() != expected.len() {
        bail!("instrumental score lost source notes");
    }
    for (id, mut spans) in seen {
        spans.sort();
        let note = expected[&id].1;
        let mut cursor = note.start_tick;
        for (start, end) in spans {
            if start != cursor {
                bail!("instrumental tied fragments overlap or leave a gap");
            }
            cursor = end;
        }
        if cursor != note.start_tick + note.duration_ticks {
            bail!("instrumental tied fragments lost duration");
        }
    }
    Ok(fragments)
}

fn lead_sheet_lyrics(
    model_path: &Path,
    model: &MusicModel,
) -> Result<BTreeMap<String, (String, String, bool)>> {
    let mut output = BTreeMap::new();
    let Some(sheet) = &model.lead_sheet else {
        return Ok(output);
    };
    let Some(layer_id) = &sheet.lyric_layer_id else {
        return Ok(output);
    };
    let layer = model
        .lyric_layers
        .iter()
        .find(|layer| &layer.id == layer_id)
        .ok_or_else(|| anyhow!("validated lyric layer is missing"))?;
    let path = if layer.path.is_absolute() {
        layer.path.clone()
    } else {
        model_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&layer.path)
    };
    let text = fs::read_to_string(path)?;
    for item in &sheet.underlay {
        let syllable = text
            [usize::try_from(item.text_start_byte)?..usize::try_from(item.text_end_byte)?]
            .to_string();
        let syllabic = serde_json::to_value(item.syllabic)?
            .as_str()
            .expect("syllabic serializes as string")
            .to_string();
        for (index, note_id) in item.note_ids.iter().enumerate() {
            output.insert(
                note_id.clone(),
                (
                    if index == 0 {
                        syllable.clone()
                    } else {
                        String::new()
                    },
                    syllabic.clone(),
                    index > 0,
                ),
            );
        }
    }
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
fn write_measured_part(
    xml_id: &str,
    first: &reel_music_contract::model::Part,
    second: Option<&reel_music_contract::model::Part>,
    measures: &[MeasureSpan],
    model: &MusicModel,
    ppq: u32,
    lyrics: Option<&BTreeMap<String, (String, String, bool)>>,
    vocal: bool,
    attributes_override: Option<&str>,
    key_fifths: Option<i8>,
    percussion_id: Option<&str>,
) -> Result<String> {
    let mut xml = format!("  <part id=\"{xml_id}\">\n");
    for measure in measures {
        xml.push_str(&format!(
            "    <measure number=\"{}\"{} reel:start-tick=\"{}\">\n",
            measure.number,
            if measure.implicit {
                " implicit=\"yes\""
            } else {
                ""
            },
            measure.start
        ));
        xml.push_str(&format!(
            "      <attributes reel:tick=\"{}\"><divisions>{}</divisions>{}<time><beats>{}</beats><beat-type>{}</beat-type></time>{}</attributes>\n",
            measure.start,
            ppq,
            key_fifths.map(|value|format!("<key><fifths>{value}</fifths></key>")).unwrap_or_default(),
            measure.numerator,
            measure.denominator,
            attributes_override.unwrap_or(if vocal {
                "<clef><sign>G</sign><line>2</line></clef>"
            } else {
                "<staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>F</sign><line>4</line></clef>"
            })
        ));
        if vocal {
            for tempo in model
                .tempo_map
                .iter()
                .filter(|item| measure.start <= item.tick && item.tick < measure.end)
            {
                xml.push_str(&format!("      <direction reel:kind=\"tempo\" reel:tick=\"{}\" reel:microseconds-per-quarter=\"{}\"><offset>{}</offset><sound tempo=\"{}\"/></direction>\n", tempo.tick, tempo.microseconds_per_quarter, tempo.tick - measure.start, bpm_string(tempo.microseconds_per_quarter)));
            }
            for section in model
                .form
                .iter()
                .filter(|item| measure.start <= item.range.start && item.range.start < measure.end)
            {
                xml.push_str(&format!("      <direction reel:kind=\"form\" reel:tick=\"{}\" reel:id=\"{}\"><direction-type><rehearsal>{}</rehearsal></direction-type><offset>{}</offset></direction>\n", section.range.start, escape(&section.id), escape(&section.label), section.range.start - measure.start));
            }
            for harmony in model
                .harmony
                .iter()
                .filter(|item| measure.start <= item.range.start && item.range.start < measure.end)
            {
                xml.push_str(&format!("      <harmony reel:id=\"{}\" reel:tick=\"{}\"><kind text=\"{}\">other</kind><offset>{}</offset></harmony>\n", escape(&harmony.id), harmony.range.start, escape(&harmony.symbol), harmony.range.start - measure.start));
            }
        }
        let mut streams = vec![(first, 1u8)];
        if let Some(part) = second {
            streams.push((part, 2u8));
        }
        let mut written_stream = false;
        for (part, staff) in streams {
            let mut voices = part
                .notes
                .iter()
                .map(|note| note.voice)
                .collect::<BTreeSet<_>>();
            if voices.is_empty() {
                voices.insert(1);
            }
            for voice in voices {
                if written_stream {
                    xml.push_str(&format!(
                        "      <backup><duration>{}</duration></backup>\n",
                        measure.end - measure.start
                    ));
                }
                written_stream = true;
                xml.push_str(&write_measure_voice(
                    part,
                    voice,
                    staff,
                    measure,
                    ppq,
                    lyrics,
                    percussion_id,
                    attributes_override.is_some(),
                )?);
            }
        }
        xml.push_str("    </measure>\n");
    }
    xml.push_str("  </part>\n");
    Ok(xml)
}

#[allow(clippy::too_many_arguments)]
fn write_measure_voice(
    part: &reel_music_contract::model::Part,
    voice: u8,
    staff: u8,
    measure: &MeasureSpan,
    ppq: u32,
    lyrics: Option<&BTreeMap<String, (String, String, bool)>>,
    percussion_id: Option<&str>,
    strict_note_order: bool,
) -> Result<String> {
    let mut xml = String::new();
    let mut cursor = measure.start;
    let mut previous_interval = None;
    for note in part.notes.iter().filter(|note| {
        note.voice == voice
            && note.start_tick < measure.end
            && note.start_tick + note.duration_ticks > measure.start
    }) {
        let fragment_start = note.start_tick.max(measure.start);
        let fragment_end = (note.start_tick + note.duration_ticks).min(measure.end);
        let chord = previous_interval == Some((note.start_tick, note.duration_ticks));
        if strict_note_order && !chord && fragment_start < cursor {
            bail!("instrumental voice overlaps without a declared same-interval chord");
        }
        previous_interval = Some((note.start_tick, note.duration_ticks));
        if fragment_start > cursor {
            xml.push_str(&write_rest(fragment_start - cursor, voice, staff, ppq));
        }
        let (step, alter, octave) = midi_pitch(note.midi_note);
        let tie_stop = fragment_start > note.start_tick;
        let tie_start = fragment_end < note.start_tick + note.duration_ticks;
        let unpitched_attribute = percussion_id
            .map(|_| format!(" reel:midi-note=\"{}\"", note.midi_note))
            .unwrap_or_default();
        xml.push_str(&format!("      <note reel:note-id=\"{}\" reel:start-tick=\"{}\" reel:source-start-tick=\"{}\" reel:source-duration-ticks=\"{}\" reel:velocity=\"{}\"{unpitched_attribute}>", escape(&note.id), fragment_start, note.start_tick, note.duration_ticks, note.velocity));
        if chord {
            xml.push_str("<chord/>");
        }
        if percussion_id.is_some() {
            xml.push_str(&format!("<unpitched><display-step>B</display-step><display-octave>4</display-octave></unpitched><duration>{}</duration>",fragment_end-fragment_start));
        } else {
            xml.push_str(&format!("<pitch><step>{step}</step>{}<octave>{octave}</octave></pitch><duration>{}</duration>", if alter == 0 { String::new() } else { format!("<alter>{alter}</alter>") }, fragment_end - fragment_start));
        }
        // The instrumental projection follows MusicXML's duration/tie/instrument/
        // voice/type sequence. Legacy piano/vocal bytes stay unchanged.
        let ties = format!(
            "{}{}",
            if tie_stop { "<tie type=\"stop\"/>" } else { "" },
            if tie_start {
                "<tie type=\"start\"/>"
            } else {
                ""
            }
        );
        if strict_note_order {
            xml.push_str(&ties);
        }
        if let Some(part_id) = percussion_id {
            xml.push_str(&format!(
                "<instrument id=\"{part_id}-N{}\"/>",
                note.midi_note
            ));
        }
        xml.push_str(&format!("<voice>{voice}</voice>"));
        if let Some(kind) = note_type(fragment_end - fragment_start, ppq) {
            xml.push_str(&format!("<type>{kind}</type>"));
        }
        if !strict_note_order {
            xml.push_str(&ties);
        }
        xml.push_str(&format!("<staff>{staff}</staff>"));
        if fragment_start == note.start_tick {
            if let Some((text, syllabic, melisma)) = lyrics.and_then(|map| map.get(&note.id)) {
                if !text.is_empty() {
                    xml.push_str(&format!(
                        "<lyric><syllabic>{}</syllabic><text>{}</text>{}</lyric>",
                        escape(syllabic),
                        escape(text),
                        if *melisma { "<extend/>" } else { "" }
                    ));
                } else if *melisma {
                    xml.push_str("<lyric><extend/></lyric>");
                }
            }
        }
        if tie_stop || tie_start {
            xml.push_str("<notations>");
            if tie_stop {
                xml.push_str("<tied type=\"stop\"/>");
            }
            if tie_start {
                xml.push_str("<tied type=\"start\"/>");
            }
            xml.push_str("</notations>");
        }
        xml.push_str("</note>\n");
        cursor = fragment_end;
    }
    if cursor < measure.end {
        xml.push_str(&write_rest(measure.end - cursor, voice, staff, ppq));
    }
    Ok(xml)
}

fn write_rest(duration: u64, voice: u8, staff: u8, ppq: u32) -> String {
    let kind = note_type(duration, ppq)
        .map(|value| format!("<type>{value}</type>"))
        .unwrap_or_default();
    format!(
        "      <note><rest/><duration>{duration}</duration><voice>{voice}</voice>{kind}<staff>{staff}</staff></note>\n"
    )
}

fn note_type(duration: u64, ppq: u32) -> Option<&'static str> {
    let ppq = u64::from(ppq);
    [
        (ppq * 4, "whole"),
        (ppq * 2, "half"),
        (ppq, "quarter"),
        (ppq / 2, "eighth"),
        (ppq / 4, "16th"),
        (ppq / 8, "32nd"),
    ]
    .into_iter()
    .find_map(|(ticks, kind)| (ticks > 0 && duration == ticks).then_some(kind))
}

fn write_musicxml(model: &MusicModel) -> Result<String> {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<score-partwise version=\"4.0\" xmlns:reel=\"https://github.com/giodl73-repo/REEL/ns/music-score/v0.1\" reel:duration-ticks=\"");
    xml.push_str(&model.duration_ticks.to_string());
    xml.push_str("\">\n  <identification><encoding><software>REEL MusicXML adapter 0.1.0</software></encoding></identification>\n  <miscellaneous>\n");
    for lyric in &model.lyric_layers {
        let binding = serde_json::to_string(&(
            lyric.id.as_str(),
            lyric_kind(lyric.kind),
            lyric.language.as_str(),
            lyric.sha256.as_str(),
        ))?;
        xml.push_str(&format!(
            "    <miscellaneous-field name=\"reel:lyric-layer\">{}</miscellaneous-field>\n",
            escape(&binding)
        ));
    }
    xml.push_str("  </miscellaneous>\n  <part-list>\n");
    for (index, part) in model.parts.iter().enumerate() {
        xml.push_str(&format!("    <score-part id=\"P{}\" reel:part-id=\"{}\"><part-name>{}</part-name></score-part>\n", index + 1, escape(&part.id), escape(&part.name)));
    }
    xml.push_str("  </part-list>\n");
    for (index, part) in model.parts.iter().enumerate() {
        xml.push_str(&format!("  <part id=\"P{}\" reel:part-id=\"{}\">\n    <measure number=\"1\" implicit=\"yes\" non-controlling=\"yes\">\n", index + 1, escape(&part.id)));
        xml.push_str(&format!("      <attributes reel:tick=\"0\"><divisions>{}</divisions><time><beats>{}</beats><beat-type>{}</beat-type></time></attributes>\n", model.musical_timebase.pulses_per_quarter, model.meter_map[0].numerator, model.meter_map[0].denominator));
        if index == 0 {
            for tempo in &model.tempo_map {
                xml.push_str(&format!("      <direction reel:kind=\"tempo\" reel:tick=\"{}\" reel:microseconds-per-quarter=\"{}\"><offset>{}</offset><sound tempo=\"{}\"/></direction>\n", tempo.tick, tempo.microseconds_per_quarter, tempo.tick, bpm_string(tempo.microseconds_per_quarter)));
            }
            for meter in &model.meter_map {
                if meter.tick != 0 {
                    xml.push_str(&format!("      <attributes reel:tick=\"{}\"><time><beats>{}</beats><beat-type>{}</beat-type></time></attributes>\n", meter.tick, meter.numerator, meter.denominator));
                }
            }
            for section in &model.form {
                xml.push_str(&format!("      <direction reel:kind=\"form\" reel:tick=\"{}\" reel:id=\"{}\"><direction-type><rehearsal>{}</rehearsal></direction-type><offset>{}</offset></direction>\n", section.range.start, escape(&section.id), escape(&section.label), section.range.start));
            }
        }
        let voices = part
            .notes
            .iter()
            .map(|note| note.voice)
            .collect::<BTreeSet<_>>();
        for (voice_index, voice) in voices.iter().enumerate() {
            if voice_index > 0 {
                xml.push_str(&format!(
                    "      <backup><duration>{}</duration></backup>\n",
                    model.duration_ticks
                ));
            }
            let mut cursor = 0;
            let mut previous_interval = None;
            for note in part.notes.iter().filter(|note| note.voice == *voice) {
                let chord = previous_interval == Some((note.start_tick, note.duration_ticks));
                previous_interval = Some((note.start_tick, note.duration_ticks));
                if note.start_tick > cursor {
                    xml.push_str(&format!(
                        "      <forward><duration>{}</duration></forward>\n",
                        note.start_tick - cursor
                    ));
                }
                let (step, alter, octave) = midi_pitch(note.midi_note);
                xml.push_str(&format!("      <note reel:start-tick=\"{}\" reel:velocity=\"{}\">{}<pitch><step>{}</step>{}<octave>{}</octave></pitch><duration>{}</duration><voice>{}</voice></note>\n", note.start_tick, note.velocity, if chord { "<chord/>" } else { "" }, step, if alter == 0 { String::new() } else { format!("<alter>{alter}</alter>") }, octave, note.duration_ticks, note.voice));
                cursor = note.start_tick + note.duration_ticks;
            }
            if cursor < model.duration_ticks {
                xml.push_str(&format!(
                    "      <forward><duration>{}</duration></forward>\n",
                    model.duration_ticks - cursor
                ));
            }
        }
        xml.push_str("    </measure>\n  </part>\n");
    }
    xml.push_str("</score-partwise>\n");
    Ok(xml)
}

fn parse_musicxml(xml: &str) -> Result<Snapshot> {
    if !xml.starts_with("<?xml") || !xml.contains("<score-partwise") {
        bail!("invalid REEL MusicXML document");
    }
    let root = tag_open(xml, "score-partwise", 0)?.1;
    let ppq = text_between(xml, "divisions", 0)?.0.parse()?;
    let duration = attr(root, "reel:duration-ticks")?.parse()?;
    let mut tempos = Vec::new();
    let mut meters = Vec::new();
    let mut form = Vec::new();
    let mut notes = Vec::new();
    let mut lyrics = Vec::new();
    let mut cursor = 0;
    while let Some(start) = xml[cursor..].find("<miscellaneous-field") {
        let at = cursor + start;
        let (body, open, end) = element(xml, "miscellaneous-field", at)?;
        if attr(open, "name")? == "reel:lyric-layer" {
            lyrics.push(serde_json::from_str(&unescape(body))?);
        }
        cursor = end;
    }
    cursor = 0;
    while let Some(start) = xml[cursor..].find("<attributes") {
        let at = cursor + start;
        let (body, open, end) = element(xml, "attributes", at)?;
        if body.contains("<time>") {
            let tick = attr(open, "reel:tick")?.parse()?;
            let numerator = text_between(body, "beats", 0)?.0.parse()?;
            let denominator = text_between(body, "beat-type", 0)?.0.parse()?;
            if !meters.contains(&(tick, numerator, denominator)) {
                meters.push((tick, numerator, denominator));
            }
        }
        cursor = end;
    }
    cursor = 0;
    while let Some(start) = xml[cursor..].find("<direction ") {
        let at = cursor + start;
        let (body, open, end) = element(xml, "direction", at)?;
        match attr(open, "reel:kind")? {
            "tempo" => tempos.push((
                attr(open, "reel:tick")?.parse()?,
                attr(open, "reel:microseconds-per-quarter")?.parse()?,
            )),
            "form" => form.push((
                attr(open, "reel:tick")?.parse()?,
                unescape(attr(open, "reel:id")?),
                unescape(&text_between(body, "rehearsal", 0)?.0),
            )),
            other => bail!("unsupported REEL MusicXML direction {other}"),
        }
        cursor = end;
    }
    cursor = 0;
    while let Some(start) = xml[cursor..].find("<part ") {
        let at = cursor + start;
        let (body, open, end) = element(xml, "part", at)?;
        let part_id = unescape(attr(open, "reel:part-id")?);
        let mut note_cursor = 0;
        while let Some(note_start) = body[note_cursor..].find("<note ") {
            let note_at = note_cursor + note_start;
            let (note_body, note_open, note_end) = element(body, "note", note_at)?;
            let step = text_between(note_body, "step", 0)?.0;
            let alter: i8 = if note_body.contains("<alter>") {
                text_between(note_body, "alter", 0)?.0.parse()?
            } else {
                0
            };
            let octave: i8 = text_between(note_body, "octave", 0)?.0.parse()?;
            notes.push(NoteSnapshot {
                part_id: part_id.clone(),
                voice: text_between(note_body, "voice", 0)?.0.parse()?,
                start: attr(note_open, "reel:start-tick")?.parse()?,
                duration: text_between(note_body, "duration", 0)?.0.parse()?,
                pitch: xml_pitch(&step, alter, octave)?,
                velocity: attr(note_open, "reel:velocity")?.parse()?,
            });
            note_cursor = note_end;
        }
        cursor = end;
    }
    tempos.sort();
    meters.sort();
    form.sort_by_key(|entry| entry.0);
    notes.sort();
    Ok(Snapshot {
        ppq,
        duration,
        tempos,
        meters,
        form,
        notes,
        lyrics,
    })
}

fn tag_open<'a>(xml: &'a str, tag: &str, from: usize) -> Result<(usize, &'a str)> {
    let start = xml[from..]
        .find(&format!("<{tag}"))
        .map(|value| from + value)
        .ok_or_else(|| anyhow!("missing <{tag}>"))?;
    let end = xml[start..]
        .find('>')
        .map(|value| start + value)
        .ok_or_else(|| anyhow!("unterminated <{tag}>"))?;
    Ok((start, &xml[start..=end]))
}

fn element<'a>(xml: &'a str, tag: &str, from: usize) -> Result<(&'a str, &'a str, usize)> {
    let (start, open) = tag_open(xml, tag, from)?;
    let body_start = start + open.len();
    let close = format!("</{tag}>");
    let body_end = xml[body_start..]
        .find(&close)
        .map(|value| body_start + value)
        .ok_or_else(|| anyhow!("missing {close}"))?;
    Ok((&xml[body_start..body_end], open, body_end + close.len()))
}

fn text_between(xml: &str, tag: &str, from: usize) -> Result<(String, usize)> {
    let (body, _, end) = element(xml, tag, from)?;
    Ok((unescape(body), end))
}

fn attr<'a>(open: &'a str, name: &str) -> Result<&'a str> {
    let needle = format!("{name}=\"");
    let start = open
        .find(&needle)
        .map(|value| value + needle.len())
        .ok_or_else(|| anyhow!("missing XML attribute {name}"))?;
    let end = open[start..]
        .find('"')
        .map(|value| start + value)
        .ok_or_else(|| anyhow!("unterminated XML attribute {name}"))?;
    Ok(&open[start..end])
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn unescape(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

fn midi_pitch(note: u8) -> (&'static str, i8, i8) {
    const PITCHES: [(&str, i8); 12] = [
        ("C", 0),
        ("C", 1),
        ("D", 0),
        ("D", 1),
        ("E", 0),
        ("F", 0),
        ("F", 1),
        ("G", 0),
        ("G", 1),
        ("A", 0),
        ("A", 1),
        ("B", 0),
    ];
    let (step, alter) = PITCHES[(note % 12) as usize];
    (step, alter, (note / 12) as i8 - 1)
}

fn xml_pitch(step: &str, alter: i8, octave: i8) -> Result<u8> {
    let base = match step {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => bail!("invalid MusicXML pitch step"),
    };
    let value = (octave as i16 + 1) * 12 + base + alter as i16;
    if !(0..=127).contains(&value) {
        bail!("MusicXML pitch outside MIDI range");
    }
    Ok(value as u8)
}

fn selected_part(model: &MusicModel) -> &reel_music_contract::model::Part {
    model
        .parts
        .iter()
        .find(|part| matches!(part.role, PartRole::Melody | PartRole::Vocal))
        .unwrap_or(&model.parts[0])
}

pub(crate) fn tick_to_sample(tick: u64, model: &MusicModel, sample_rate: u32) -> Result<u64> {
    let mut weighted_ticks = 0u128;
    for (index, tempo) in model.tempo_map.iter().enumerate() {
        if tick <= tempo.tick {
            break;
        }
        let end = model
            .tempo_map
            .get(index + 1)
            .map(|next| next.tick)
            .unwrap_or(tick)
            .min(tick);
        let span = end - tempo.tick;
        weighted_ticks = weighted_ticks
            .checked_add(span as u128 * tempo.microseconds_per_quarter as u128)
            .ok_or_else(|| anyhow!("guide duration overflow"))?;
    }
    let numerator = weighted_ticks * sample_rate as u128;
    let denominator = model.musical_timebase.pulses_per_quarter as u128 * 1_000_000u128;
    Ok(((numerator + denominator / 2) / denominator).try_into()?)
}

fn expected_guide_samples(model: &MusicModel, plan: &ScoreExportPlan) -> Result<u64> {
    tick_to_sample(
        model.duration_ticks,
        model,
        plan.rehearsal_guide.sample_rate_hz,
    )
}

fn write_guide_wav(model: &MusicModel, plan: &ScoreExportPlan) -> Result<Vec<u8>> {
    let rate = plan.rehearsal_guide.sample_rate_hz;
    let samples = expected_guide_samples(model, plan)? as usize;
    let mut pcm = vec![0i32; samples];
    for note in &selected_part(model).notes {
        let start = tick_to_sample(note.start_tick, model, rate)? as usize;
        let end = tick_to_sample(note.start_tick + note.duration_ticks, model, rate)? as usize;
        const OCTAVE_ZERO_MILLIHERTZ: [u64; 12] = [
            8_176, 8_662, 9_177, 9_723, 10_301, 10_913, 11_562, 12_250, 12_978, 13_750, 14_568,
            15_434,
        ];
        let frequency_millihertz =
            OCTAVE_ZERO_MILLIHERTZ[(note.midi_note % 12) as usize] << (note.midi_note / 12);
        let increment = (((frequency_millihertz as u128) << 32) / (rate as u128 * 1000)) as u64;
        let amplitude = 1500 + note.velocity as i32 * 90;
        let mut phase = 0u64;
        for sample in pcm
            .iter_mut()
            .take(end.min(samples))
            .skip(start.min(samples))
        {
            let value = if phase & 0x8000_0000 != 0 {
                amplitude
            } else {
                -amplitude
            };
            *sample = (*sample + value).clamp(i16::MIN as i32, i16::MAX as i32);
            phase = phase.wrapping_add(increment);
        }
    }
    let data_bytes = (pcm.len() * 2) as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in pcm {
        wav.extend_from_slice(&(sample as i16).to_le_bytes());
    }
    Ok(wav)
}

fn inspect_wav(bytes: &[u8], expected_samples: u64) -> Result<GuideComparison> {
    let valid = bytes.len() >= 44
        && &bytes[0..4] == b"RIFF"
        && &bytes[8..12] == b"WAVE"
        && &bytes[12..16] == b"fmt "
        && &bytes[36..40] == b"data";
    if !valid {
        bail!("invalid rehearsal guide RIFF/WAVE header");
    }
    let channels = u16::from_le_bytes(bytes[22..24].try_into()?);
    let rate = u32::from_le_bytes(bytes[24..28].try_into()?);
    let bits = u16::from_le_bytes(bytes[34..36].try_into()?);
    let data = u32::from_le_bytes(bytes[40..44].try_into()?) as usize;
    let audio_format = u16::from_le_bytes(bytes[20..22].try_into()?);
    if audio_format != 1
        || channels == 0
        || bits != 16
        || data.checked_add(44) != Some(bytes.len())
        || data % (channels as usize * 2) != 0
    {
        bail!("unsupported or inconsistent rehearsal guide WAV");
    }
    let samples = (data / (channels as usize * 2)) as u64;
    Ok(GuideComparison {
        riff_wave_header_valid: true,
        sample_rate_hz: rate,
        channels,
        samples_per_channel: samples,
        expected_samples_per_channel: expected_samples,
        passed: rate == 48_000 && channels == 1 && samples == expected_samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::production::sha256_bytes;
    use std::path::PathBuf;

    fn fixture() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("manifests/fixtures/music-model-corrected/model.yaml")
    }

    #[test]
    fn midi_and_musicxml_round_trip_the_corrected_model() {
        let model = reel_music::model::load(&fixture()).unwrap();
        assert_eq!(
            snapshot(&model),
            parse_midi(&write_midi(&model).unwrap()).unwrap()
        );
        assert_eq!(
            snapshot(&model),
            parse_musicxml(&write_musicxml(&model).unwrap()).unwrap()
        );
    }

    #[test]
    fn reimport_detects_pitch_tampering() {
        let model = reel_music::model::load(&fixture()).unwrap();
        let mut midi = write_midi(&model).unwrap();
        let position = midi
            .windows(3)
            .position(|window| window == [0x90, 60, 80])
            .unwrap();
        midi[position + 1] = 61;
        assert!(parse_midi(&midi).is_err());
        let xml = write_musicxml(&model)
            .unwrap()
            .replacen("<step>C</step>", "<step>D</step>", 1);
        assert!(!compare(&snapshot(&model), &parse_musicxml(&xml).unwrap()).notes_equal);
    }

    #[test]
    fn guide_is_deterministic_and_has_expected_duration() {
        let model = reel_music::model::load(&fixture()).unwrap();
        let plan = export::build(&fixture()).unwrap();
        let first = write_guide_wav(&model, &plan).unwrap();
        let second = write_guide_wav(&model, &plan).unwrap();
        assert_eq!(sha256_bytes(&first), sha256_bytes(&second));
        assert!(
            inspect_wav(&first, expected_guide_samples(&model, &plan).unwrap())
                .unwrap()
                .passed
        );
    }

    #[test]
    fn malformed_export_bytes_fail_without_panicking() {
        let model = reel_music::model::load(&fixture()).unwrap();
        let midi = write_midi(&model).unwrap();
        assert!(parse_midi(&midi[..15]).is_err());

        let plan = export::build(&fixture()).unwrap();
        let mut wav = write_guide_wav(&model, &plan).unwrap();
        wav[22..24].copy_from_slice(&0u16.to_le_bytes());
        assert!(inspect_wav(&wav, expected_guide_samples(&model, &plan).unwrap()).is_err());
    }
}
