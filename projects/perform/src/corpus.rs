//! Cache-bound, read-only score rhythm inventory. No score correction is inferred here.

use crate::{asset_path, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node, ParsingOptions};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Default)]
struct Inventory {
    first_notes: Vec<f64>,
    spans: Vec<usize>,
    lyric_events: usize,
    continuations: usize,
    ties: usize,
    rest_quarters: f64,
    word_ids: HashSet<String>,
    word_id_count: usize,
    rows: Vec<SyllableRow>,
}

struct SyllableRow {
    location: String,
    lyric: String,
    source_word_id: Option<String>,
    syllabic: Option<String>,
    first_quarters: f64,
    total_quarters: f64,
    note_count: usize,
    verse_gap_before: bool,
}

fn child_text<'a>(node: Node<'a, 'a>, name: &str) -> Option<&'a str> {
    node.children()
        .find(|n| n.is_element() && n.tag_name().name() == name)?
        .text()
}

fn child(node: Node<'_, '_>, name: &str) -> bool {
    node.children()
        .any(|n| n.is_element() && n.tag_name().name() == name)
}

#[cfg(test)]
fn score_xml(
    bytes: &str,
    part_id: Option<&str>,
    lyric_verse: Option<&str>,
) -> Result<(Inventory, String, Option<f64>, Option<String>)> {
    score_xml_voice(bytes, part_id, lyric_verse, None)
}

fn score_xml_voice(
    bytes: &str,
    part_id: Option<&str>,
    lyric_verse: Option<&str>,
    voice_id: Option<&str>,
) -> Result<(Inventory, String, Option<f64>, Option<String>)> {
    // Engravers commonly include a MusicXML PUBLIC DTD. roxmltree does not fetch it.
    let doc = Document::parse_with_options(
        bytes,
        ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        },
    )
    .context("parse MusicXML")?;
    let root = doc.root_element();
    let title = child_text(root, "movement-title")
        .or_else(|| {
            root.children()
                .find(|n| n.has_tag_name("work"))
                .and_then(|n| child_text(n, "work-title"))
        })
        .map(str::trim)
        .map(str::to_owned);
    ensure!(
        root.tag_name().name() == "score-partwise",
        "MusicXML must be score-partwise"
    );
    let parts: Vec<_> = root.children().filter(|n| n.has_tag_name("part")).collect();
    let part = match part_id {
        Some(id) => {
            ensure!(
                parts
                    .iter()
                    .filter(|p| p.attribute("id") == Some(id))
                    .count()
                    == 1,
                "vocal part ID must identify exactly one part"
            );
            *parts
                .iter()
                .find(|p| p.attribute("id") == Some(id))
                .unwrap()
        }
        None => {
            ensure!(
                parts.len() == 1,
                "name vocal part ID for multipart MusicXML"
            );
            parts[0]
        }
    };
    if lyric_verse.is_none() {
        let verse_numbers = part
            .descendants()
            .filter(|node| node.has_tag_name("lyric"))
            .filter(|node| child_text(*node, "text").is_some_and(|s| !s.trim().is_empty()))
            .map(|node| node.attribute("number"))
            .collect::<HashSet<_>>();
        ensure!(
            verse_numbers.len() <= 1,
            "multiple lyric verses need an explicit lyric_verse selector"
        );
    }
    let mut divisions = 0.0;
    let mut meter: Option<String> = None;
    let mut qpm: Option<f64> = None;
    let mut inventory = Inventory::default();
    let mut active_span: Option<usize> = None;
    let mut verse_gap = false;
    if let Some(verse) = lyric_verse {
        ensure!(!verse.trim().is_empty(), "empty lyric verse selector");
    }
    if let Some(voice) = voice_id {
        ensure!(!voice.trim().is_empty(), "empty MusicXML voice selector");
    }
    let mut selected_voice_seen = false;
    for measure in part.children().filter(|n| n.has_tag_name("measure")) {
        let mut cursor_shift = 0.0_f64;
        let mut voice_cursor = 0.0_f64;
        let mut selected_voice_end = 0.0_f64;
        for item in measure.children().filter(|n| n.is_element()) {
            if item.has_tag_name("backup") || item.has_tag_name("forward") {
                let duration = child_text(item, "duration")
                    .context("MusicXML cursor movement has no duration")?
                    .parse::<f64>()?;
                ensure!(
                    duration.is_finite() && duration > 0.0,
                    "invalid MusicXML cursor movement"
                );
                cursor_shift += if item.has_tag_name("backup") {
                    -duration
                } else {
                    duration
                };
                if voice_id.is_some() {
                    voice_cursor += if item.has_tag_name("backup") {
                        -duration
                    } else {
                        duration
                    };
                    ensure!(
                        voice_cursor >= -0.0001,
                        "MusicXML voice cursor before measure"
                    );
                }
                continue;
            }
            if item.has_tag_name("attributes") {
                if let Some(value) = child_text(item, "divisions") {
                    divisions = value.parse::<f64>()?;
                    ensure!(divisions > 0.0, "invalid divisions");
                }
                if let Some(time) = item.children().find(|n| n.has_tag_name("time")) {
                    let value = format!(
                        "{}/{}",
                        child_text(time, "beats").context("missing beats")?,
                        child_text(time, "beat-type").context("missing beat-type")?
                    );
                    if let Some(previous) = &meter {
                        ensure!(
                            previous == &value,
                            "meter changes need separate corpus segments"
                        );
                    }
                    meter = Some(value);
                }
            }
            if item.has_tag_name("direction") {
                for sound in item.descendants().filter(|n| n.has_tag_name("sound")) {
                    if let Some(value) = sound.attribute("tempo") {
                        let tempo = value.parse::<f64>()?;
                        ensure!(tempo.is_finite() && tempo > 0.0, "invalid tempo");
                        if let Some(previous) = qpm {
                            ensure!(
                                (previous - tempo).abs() < 0.0001,
                                "tempo changes need separate corpus segments"
                            );
                        }
                        qpm = Some(tempo);
                    }
                }
            }
            if !item.has_tag_name("note") {
                continue;
            }
            if let Some(voice) = voice_id {
                let duration = child_text(item, "duration")
                    .context("MusicXML voice note has no duration")?
                    .parse::<f64>()?;
                ensure!(
                    duration.is_finite() && duration > 0.0,
                    "invalid voice note duration"
                );
                if child_text(item, "voice") != Some(voice) {
                    ensure!(
                        !item.descendants().any(|node| node.has_tag_name("lyric")
                            && child_text(node, "text")
                                .is_some_and(|text| !text.trim().is_empty())),
                        "unselected MusicXML voice contains lyrics"
                    );
                    if !child(item, "chord") {
                        voice_cursor += duration;
                    }
                    continue;
                }
                selected_voice_seen = true;
                ensure!(
                    voice_cursor + 0.0001 >= selected_voice_end,
                    "selected MusicXML voice overlaps or moves backward"
                );
                if !child(item, "chord") {
                    selected_voice_end = voice_cursor + duration;
                    voice_cursor += duration;
                }
            }
            if voice_id.is_none() {
                ensure!(
                    cursor_shift.abs() < 0.0001,
                    "polyphonic or displaced MusicXML note unsupported"
                );
            }
            if child(item, "chord") {
                continue;
            }
            let Some(duration) = child_text(item, "duration") else {
                continue;
            };
            ensure!(divisions > 0.0, "missing MusicXML divisions");
            let quarters = duration.parse::<f64>()? / divisions;
            ensure!(
                quarters.is_finite() && quarters > 0.0,
                "invalid note duration"
            );
            if child(item, "rest") {
                inventory.rest_quarters += quarters;
                active_span = None;
                continue;
            }
            if child(item, "tie") {
                inventory.ties += 1;
            }
            let lyric_nodes = item
                .children()
                .filter(|n| n.has_tag_name("lyric"))
                .filter(|n| child_text(*n, "text").is_some_and(|s| !s.trim().is_empty()))
                .collect::<Vec<_>>();
            let lyric_node = if let Some(verse) = lyric_verse {
                let matches = lyric_nodes
                    .iter()
                    .filter(|n| n.attribute("number") == Some(verse))
                    .collect::<Vec<_>>();
                ensure!(matches.len() <= 1, "duplicate selected lyric verse on note");
                matches.first().copied().copied()
            } else {
                ensure!(
                    lyric_nodes.len() <= 1,
                    "multiple lyric verses need an explicit lyric_verse selector"
                );
                lyric_nodes.first().copied()
            };
            if let Some(lyric_node) = lyric_node {
                let lyric = child_text(lyric_node, "text").unwrap().trim();
                inventory.lyric_events += 1;
                inventory.first_notes.push(quarters);
                inventory.spans.push(1);
                inventory.rows.push(SyllableRow {
                    location: format!(
                        "measure:{}:lyric:{}",
                        measure.attribute("number").unwrap_or("?"),
                        inventory.lyric_events
                    ),
                    lyric: lyric.to_owned(),
                    source_word_id: None,
                    syllabic: child_text(lyric_node, "syllabic").map(str::to_owned),
                    first_quarters: quarters,
                    total_quarters: quarters,
                    note_count: 1,
                    verse_gap_before: std::mem::take(&mut verse_gap),
                });
                active_span = Some(inventory.spans.len() - 1);
            } else if !lyric_nodes.is_empty() {
                // A different verse's word is not a melisma in the selected verse.
                active_span = None;
                verse_gap = true;
            } else if let Some(index) = active_span {
                inventory.spans[index] += 1;
                inventory.continuations += 1;
                inventory.rows[index].total_quarters += quarters;
                inventory.rows[index].note_count += 1;
            }
        }
        if voice_id.is_none() {
            ensure!(
                cursor_shift.abs() < 0.0001,
                "unbalanced MusicXML cursor movement"
            );
        }
    }
    ensure!(
        voice_id.is_none() || selected_voice_seen,
        "selected MusicXML voice missing"
    );
    ensure!(!inventory.first_notes.is_empty(), "no lyric-bearing notes");
    Ok((
        inventory,
        meter.context("missing MusicXML meter")?,
        qpm,
        title,
    ))
}

fn score_json(
    score: &Value,
    declared_qpm: f64,
    declared_meter: &str,
) -> Result<(Inventory, String, f64)> {
    ensure!(
        field(score, "schema")? == "perform.performance-score.v1",
        "wrong performance score schema"
    );
    let notes = score["notes"].as_array().context("missing notes")?;
    ensure!(!notes.is_empty(), "empty performance score");
    let mut inventory = Inventory::default();
    let mut previous_start = f64::NEG_INFINITY;
    for (index, note) in notes.iter().enumerate() {
        let start = note["start"].as_f64().context("missing note start")?;
        let end = note["end"].as_f64().context("missing note end")?;
        ensure!(
            start.is_finite() && end.is_finite() && start >= previous_start && end > start,
            "invalid or unordered note clock"
        );
        previous_start = start;
        if !field(note, "lyric")?.trim().is_empty() {
            let lyric = field(note, "lyric")?.trim();
            inventory.lyric_events += 1;
            let quarters = (end - start) * declared_qpm / 60.0;
            inventory.first_notes.push(quarters);
            inventory.spans.push(1);
            inventory.rows.push(SyllableRow {
                location: note["id"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("note:{}", index + 1)),
                lyric: lyric.to_owned(),
                source_word_id: note["source_word_id"].as_str().map(str::to_owned),
                syllabic: None,
                first_quarters: quarters,
                total_quarters: quarters,
                note_count: 1,
                verse_gap_before: false,
            });
        }
        if let Some(word) = note["source_word_id"].as_str().filter(|s| !s.is_empty()) {
            inventory.word_id_count += 1;
            inventory.word_ids.insert(word.to_owned());
        }
    }
    ensure!(inventory.lyric_events > 0, "no lyric notes");
    Ok((inventory, declared_meter.to_owned(), declared_qpm))
}

fn quantiles(values: &[f64]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index =
        |fraction: f64| -> usize { (fraction * (sorted.len() - 1) as f64).round() as usize };
    json!({"p10":sorted[index(0.1)],"median":sorted[index(0.5)],"p90":sorted[index(0.9)]})
}

fn pulse_quarters(meter: &str, pulse: &str) -> Result<f64> {
    let valid = match (meter, pulse) {
        ("6/8", "dotted-quarter") => 1.5,
        ("6/8", "quarter") | ("2/4", "quarter") | ("3/4", "quarter") | ("4/4", "quarter") => 1.0,
        _ => anyhow::bail!("unsupported meter/pulse pair {meter}/{pulse}"),
    };
    Ok(valid)
}

fn word_candidates(rows: &[SyllableRow], pulse_quarters: f64) -> Value {
    let mut candidates = Vec::new();
    let mut pending: Vec<&SyllableRow> = Vec::new();
    let mut pending_id: Option<&str> = None;
    let emit = |group: &mut Vec<&SyllableRow>, candidates: &mut Vec<Value>, basis: &str| {
        if group.is_empty() {
            return;
        }
        let word = group
            .iter()
            .map(|row| row.lyric.as_str())
            .collect::<String>();
        let normalized = word
            .trim_matches(|c: char| !c.is_alphabetic())
            .to_lowercase();
        if !normalized.is_empty() {
            let first_notes = group
                .iter()
                .map(|row| row.first_quarters / pulse_quarters)
                .collect::<Vec<_>>();
            let spans = group
                .iter()
                .map(|row| row.total_quarters / pulse_quarters)
                .collect::<Vec<_>>();
            candidates.push(json!({"word":word,"normalized_word":normalized,"basis":basis,
                "syllable_count":group.len(),"note_count":group.iter().map(|row| row.note_count).sum::<usize>(),
                "first_note_pulses":first_notes,"syllable_span_pulses":spans,
                "word_span_pulses":group.iter().map(|row| row.total_quarters).sum::<f64>() / pulse_quarters,
                "locations":group.iter().map(|row| row.location.as_str()).collect::<Vec<_>>() }));
        }
        group.clear();
    };
    for row in rows {
        if row.verse_gap_before {
            pending.clear();
            pending_id = None;
        }
        if let Some(id) = row.source_word_id.as_deref() {
            if pending_id != Some(id) {
                emit(&mut pending, &mut candidates, "draft-word-id");
            }
            pending_id = Some(id);
            pending.push(row);
            continue;
        }
        pending_id = None;
        match row.syllabic.as_deref() {
            Some("single") => {
                pending.clear();
                pending.push(row);
                emit(&mut pending, &mut candidates, "engraved-syllabic-tag");
            }
            Some("begin") => {
                pending.clear();
                pending.push(row);
            }
            Some("middle") if !pending.is_empty() => pending.push(row),
            Some("end") if !pending.is_empty() => {
                pending.push(row);
                emit(&mut pending, &mut candidates, "engraved-syllabic-tag");
            }
            _ => pending.clear(),
        }
    }
    if pending_id.is_some() {
        emit(&mut pending, &mut candidates, "draft-word-id");
    }
    let mut grouped: HashMap<String, Vec<f64>> = HashMap::new();
    for candidate in &candidates {
        grouped
            .entry(candidate["normalized_word"].as_str().unwrap().to_owned())
            .or_default()
            .push(candidate["word_span_pulses"].as_f64().unwrap());
    }
    let mut repeated = grouped.into_iter().filter(|(_, spans)| spans.len() >= 2)
        .map(|(word, spans)| json!({"word":word,"count":spans.len(),"word_span_pulses":quantiles(&spans)}))
        .collect::<Vec<_>>();
    repeated.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .cmp(&a["count"].as_u64())
            .then_with(|| a["word"].as_str().cmp(&b["word"].as_str()))
    });
    json!({"candidates":candidates,"repeated_words":repeated,
        "review_status":"unreviewed-notation-candidates"})
}

fn summarize(source: &Value, cache: &Path) -> Result<Value> {
    let id = field(source, "id")?;
    ensure!(!id.is_empty(), "empty source id");
    let role = field(source, "role")?;
    ensure!(
        role == "reference" || role == "target",
        "invalid corpus role"
    );
    let selection = field(source, "selection_state")?;
    ensure!(
        matches!(
            selection,
            "owner-selected" | "research-reference" | "unselected-draft"
        ),
        "invalid selection state"
    );
    if role == "reference" {
        match selection {
            "owner-selected" => {
                asset_path(cache, &source["selection_receipt"])
                    .context("verify selected-score receipt")?;
            }
            "research-reference" => {
                let record_path = asset_path(cache, &source["source_record"])
                    .context("verify external research source record")?;
                let record = read_json(&record_path)?;
                ensure!(
                    field(&record, "schema")? == "perform.external-score-source.v1",
                    "wrong external score source record schema"
                );
                ensure!(
                    field(&record, "score_sha256")? == field(&source["score"], "sha256")?,
                    "external source record score differs"
                );
                ensure!(
                    field(&record, "license")? == "CC0-1.0"
                        && field(&record, "processing_scope")? == "local-score-analysis",
                    "external research source license or scope unsupported"
                );
                ensure!(
                    field(&record, "source_url")?.starts_with("https://"),
                    "external source URL must be HTTPS"
                );
                asset_path(cache, &record["rights_evidence"])
                    .context("verify external rights evidence snapshot")?;
            }
            _ => anyhow::bail!("unselected draft cannot be a reference"),
        }
    }
    let path = asset_path(cache, &source["score"]).context("verify score")?;
    let format = field(source, "format")?;
    let declared_meter = field(source, "meter")?;
    let declared_qpm = source["quarter_qpm"].as_f64();
    if let Some(qpm) = declared_qpm {
        ensure!(qpm.is_finite() && qpm > 0.0, "invalid quarter_qpm");
    }
    let (inv, actual_meter, actual_qpm, score_title) = match format {
        "musicxml" => score_xml_voice(
            &fs::read_to_string(path)?,
            source["part_id"].as_str(),
            source["lyric_verse"].as_str(),
            source["voice_id"].as_str(),
        )?,
        "perform-json" => {
            ensure!(
                source["part_id"].is_null(),
                "part_id applies only to MusicXML"
            );
            ensure!(
                source["lyric_verse"].is_null(),
                "lyric_verse applies only to MusicXML"
            );
            ensure!(
                source["voice_id"].is_null(),
                "voice_id applies only to MusicXML"
            );
            let qpm = declared_qpm.context("timed JSON score needs quarter_qpm")?;
            let (inventory, meter, qpm) = score_json(&read_json(&path)?, qpm, declared_meter)?;
            (inventory, meter, Some(qpm), None)
        }
        _ => anyhow::bail!("unsupported score format"),
    };
    if selection == "research-reference" {
        let record = read_json(&asset_path(cache, &source["source_record"])?)?;
        let expected = field(&record, "title")?.trim();
        ensure!(
            score_title
                .as_deref()
                .is_some_and(|title| title.to_lowercase() == expected.to_lowercase()),
            "external source title differs from score movement title: expected {expected:?}, found {score_title:?}"
        );
    }
    ensure!(
        actual_meter == declared_meter,
        "declared meter differs from score"
    );
    ensure!(
        actual_qpm == declared_qpm
            || actual_qpm
                .zip(declared_qpm)
                .is_some_and(|(actual, declared)| (actual - declared).abs() < 0.0001),
        "declared tempo differs from score or invents an unmarked tempo"
    );
    let pulse = field(source, "pulse")?;
    let quarters_per_pulse = pulse_quarters(&actual_meter, pulse)?;
    let normalized: Vec<_> = inv
        .first_notes
        .iter()
        .map(|value| value / quarters_per_pulse)
        .collect();
    let seconds = actual_qpm.map(|qpm| {
        inv.first_notes
            .iter()
            .map(|value| value * 60.0 / qpm)
            .collect::<Vec<_>>()
    });
    let mut syllable_rows = inv
        .rows
        .iter()
        .map(|row| {
            json!({
                "location":row.location,"lyric":row.lyric,"source_word_id":row.source_word_id,
                "syllabic":row.syllabic,
                "verse_gap_before":row.verse_gap_before,
                "note_count":row.note_count,
                "first_note_quarter_beats":row.first_quarters,
                "first_note_pulses":row.first_quarters / quarters_per_pulse,
                "first_note_seconds":actual_qpm.map(|qpm|row.first_quarters * 60.0 / qpm),
                "span_quarter_beats":row.total_quarters,
                "span_pulses":row.total_quarters / quarters_per_pulse
            })
        })
        .collect::<Vec<_>>();
    let mut stress_statistics = Value::Null;
    if !source["annotations"].is_null() {
        let annotation_path =
            asset_path(cache, &source["annotations"]).context("verify reviewed annotations")?;
        let annotation = read_json(&annotation_path)?;
        ensure!(
            field(&annotation, "schema")? == "perform.rhythm-word-annotations.v1",
            "wrong rhythm annotation schema"
        );
        ensure!(
            field(&annotation, "selection_state")? == "owner-reviewed",
            "unreviewed rhythm annotations"
        );
        ensure!(
            field(&annotation, "score_sha256")? == field(&source["score"], "sha256")?,
            "annotation score differs"
        );
        asset_path(cache, &annotation["review_record"])
            .context("verify annotation review record")?;
        let marked = annotation["syllables"]
            .as_array()
            .context("missing annotated syllables")?;
        ensure!(
            marked.len() == syllable_rows.len(),
            "incomplete lyric annotation coverage"
        );
        let mut by_location = HashMap::new();
        for mark in marked {
            let location = field(mark, "location")?;
            ensure!(
                by_location.insert(location, mark).is_none(),
                "duplicate annotation location"
            );
        }
        let mut by_stress: HashMap<&str, Vec<f64>> = HashMap::new();
        for row in &mut syllable_rows {
            let location = field(row, "location")?;
            let mark = by_location
                .get(location)
                .context("missing lyric annotation")?;
            let word = field(mark, "word_id")?;
            ensure!(!word.is_empty(), "empty annotated word id");
            let stress = field(mark, "stress")?;
            ensure!(
                matches!(stress, "primary" | "secondary" | "unstressed"),
                "invalid stress class"
            );
            let position = field(mark, "syllable_position")?;
            ensure!(
                matches!(position, "single" | "begin" | "middle" | "end"),
                "invalid syllable position"
            );
            row["reviewed_word_id"] = json!(word);
            row["reviewed_stress"] = json!(stress);
            row["reviewed_syllable_position"] = json!(position);
            by_stress
                .entry(stress)
                .or_default()
                .push(row["first_note_pulses"].as_f64().unwrap());
        }
        stress_statistics = json!(
            by_stress
                .iter()
                .map(|(stress, values)| (
                    stress.to_string(),
                    json!({"count":values.len(),"first_note_pulses":quantiles(values)})
                ))
                .collect::<serde_json::Map<String, Value>>()
        );
    }
    let prompts = [
        (format == "perform-json" && inv.spans.iter().all(|&count| count == 1))
            .then_some("No multi-note syllable spans are represented; check source phrasing before treating this as a performance fact."),
        (format == "musicxml" && inv.word_id_count == 0)
            .then_some("MusicXML lyric tags do not provide reviewed word and stress identities; stress comparison is unavailable."),
        (source["annotations"].is_null())
            .then_some("No owner-reviewed word/stress annotation is bound to this exact score; stress statistics are unavailable."),
        (actual_qpm.is_none())
            .then_some("This score has no numeric tempo; compare notation in beats without claiming BPM proximity."),
    ].into_iter().flatten().collect::<Vec<_>>();
    Ok(json!({
        "id":id,"role":role,"selection_state":selection,
        "score":source["score"],"selection_receipt":source.get("selection_receipt"),
        "source_record":source.get("source_record"),
        "format":format,"part_id":source.get("part_id"),"lyric_verse":source.get("lyric_verse"),
        "voice_id":source.get("voice_id"),
        "meter":actual_meter,"quarter_qpm":actual_qpm,
        "pulse":pulse,"pulse_qpm":actual_qpm.map(|qpm|qpm / quarters_per_pulse),
        "lyric_bearing_note_events":inv.lyric_events,
        "continuation_events":inv.continuations,"tied_events":inv.ties,
        "multi_note_syllable_spans":inv.spans.iter().filter(|&&n| n > 1).count(),
        "rest_quarter_beats":inv.rest_quarters,
        "word_ids_present":inv.word_id_count,"distinct_word_ids":inv.word_ids.len(),
        "word_timing_candidates":word_candidates(&inv.rows, quarters_per_pulse),
        "reviewed_stress_statistics":stress_statistics,
        "first_note_duration_pulses":quantiles(&normalized),
        "first_note_duration_seconds":seconds.as_deref().map(quantiles),
        "syllable_rows":syllable_rows,
        "review_prompts":prompts
    }))
}

fn report(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.rhythm-corpus-job.v1",
        "wrong corpus job schema"
    );
    let sources = job["sources"].as_array().context("missing sources")?;
    ensure!(sources.len() >= 2, "need reference and target");
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for source in sources {
        ensure!(
            seen.insert(field(source, "id")?.to_owned()),
            "duplicate source id"
        );
        entries.push(summarize(source, cache)?);
    }
    let refs = entries.iter().filter(|e| e["role"] == "reference").count();
    let selected_refs = entries
        .iter()
        .filter(|e| e["role"] == "reference" && e["selection_state"] == "owner-selected")
        .count();
    let targets = entries.iter().filter(|e| e["role"] == "target").count();
    ensure!(
        refs >= 1 && targets == 1,
        "need references and exactly one target"
    );
    let target = entries.iter().find(|e| e["role"] == "target").unwrap();
    let mut comparisons = entries.iter().filter(|e| e["role"] == "reference")
        .filter_map(|reference| {
            let target_pulse = target["pulse_qpm"].as_f64()?;
            let reference_pulse = reference["pulse_qpm"].as_f64()?;
            Some(json!({"reference_id":reference["id"],"pulse_difference_per_minute":(target_pulse-reference_pulse).abs(),
                "target_first_note_median_pulses":target["first_note_duration_pulses"]["median"],
                "reference_first_note_median_pulses":reference["first_note_duration_pulses"]["median"]}))
        }).collect::<Vec<_>>();
    comparisons.sort_by(|a, b| {
        a["pulse_difference_per_minute"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["pulse_difference_per_minute"].as_f64().unwrap())
    });
    Ok(json!({
        "schema":"perform.rhythm-corpus-report.v1","job_sha256":job_sha,
        "selection_state":"read-only-review-evidence",
        "sources":entries,"pulse_ordered_comparisons":comparisons,
        "tempo_unmarked_references":refs - entries.iter().filter(|e|e["role"]=="reference" && e["pulse_qpm"].is_number()).count(),
        "held_out_evaluation":{"status":if selected_refs >= 3 {"available-for-separate-reviewed-test"} else {"insufficient-selected-references"},
            "owner_selected_reference_count":selected_refs,"research_reference_count":refs-selected_refs},
        "limits":[
            "Pulse proximity alone does not establish felt groove or compatible phrasing.",
            "First engraved note duration is not full sung syllable duration.",
            "No word-stress inference is made without reviewed word and stress annotations.",
            "No score edits, singer choices, or creative approvals are produced."
        ]
    }))
}

pub fn analyze_rhythm_corpus(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform analyze-rhythm-corpus JOB CACHE OUTPUT"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "output already exists");
    let job = read_json(job_path)?;
    let result = report(&job, cache, &digest(job_path)?)?;
    fs::write(output, serde_json::to_vec_pretty(&result)?)?;
    println!(
        "{}",
        serde_json::to_string(&json!({"report":cache_report(cache, output)?}))?
    );
    Ok(())
}

fn cache_report(cache: &Path, output: &Path) -> Result<Value> {
    crate::cache_output(cache, output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_asset(root: &Path, bytes: &[u8]) -> Value {
        use sha2::{Digest, Sha256};
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = root
            .join("objects")
            .join("sha256")
            .join(&sha[..2])
            .join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn musicxml_counts_lyric_spans_and_pulse() {
        let xml = r#"<score-partwise><part><measure><attributes><divisions>4</divisions><time><beats>6</beats><beat-type>8</beat-type></time></attributes><direction><sound tempo="90"/></direction><note><duration>2</duration><lyric><text>la</text></lyric></note><note><duration>4</duration><tie type="start"/></note><note><rest/><duration>2</duration></note></measure></part></score-partwise>"#;
        let (inv, meter, qpm, _) = score_xml(xml, None, None).unwrap();
        assert_eq!((meter.as_str(), qpm), ("6/8", Some(90.0)));
        assert_eq!((inv.lyric_events, inv.continuations, inv.ties), (1, 1, 1));
        assert_eq!(inv.spans, vec![2]);
        assert_eq!(
            inv.first_notes[0] / pulse_quarters(&meter, "dotted-quarter").unwrap(),
            1.0 / 3.0
        );
    }

    #[test]
    fn balanced_layout_cursor_does_not_create_a_second_vocal_line() {
        let xml = r#"<score-partwise><part><measure><attributes><divisions>4</divisions><time><beats>6</beats><beat-type>8</beat-type></time></attributes><direction><sound tempo="55"/></direction><note><duration>2</duration><lyric><text>del</text></lyric></note><backup><duration>2</duration></backup><direction/><forward><duration>2</duration></forward><note><duration>2</duration><lyric><text>ca</text></lyric></note></measure></part></score-partwise>"#;
        let (inv, meter, tempo, _) = score_xml(xml, None, None).unwrap();
        assert_eq!(
            (meter.as_str(), tempo, inv.lyric_events),
            ("6/8", Some(55.0), 2)
        );
        let displaced = xml.replace("<forward><duration>2</duration></forward>", "");
        assert!(score_xml(&displaced, None, None).is_err());
        let overlapping = xml.replace("<direction/><forward><duration>2</duration></forward>",
                                      "<note><duration>2</duration><lyric><text>otro</text></lyric></note><forward><duration>2</duration></forward>");
        assert!(score_xml(&overlapping, None, None).is_err());
    }

    #[test]
    fn rejects_tempo_changes_and_unordered_draft() {
        let xml = r#"<score-partwise><part><measure><attributes><divisions>4</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes><direction><sound tempo="90"/></direction><direction><sound tempo="100"/></direction><note><duration>4</duration><lyric><text>a</text></lyric></note></measure></part></score-partwise>"#;
        assert!(score_xml(xml, None, None).is_err());
        let draft = json!({"schema":"perform.performance-score.v1","notes":[{"start":1.0,"end":2.0,"lyric":"a"},{"start":0.0,"end":0.5,"lyric":"b"}]});
        assert!(score_json(&draft, 90.0, "4/4").is_err());
    }

    #[test]
    fn selects_vocal_part_and_preserves_unmarked_tempo() {
        let xml = r#"<score-partwise><part id="voice"><measure><attributes><divisions>4</divisions><time><beats>3</beats><beat-type>4</beat-type></time></attributes><note><duration>2</duration><lyric><text>la</text></lyric></note></measure></part><part id="piano"><measure><note><duration>4</duration></note></measure></part></score-partwise>"#;
        assert!(score_xml(xml, None, None).is_err());
        let (inv, meter, qpm, _) = score_xml(xml, Some("voice"), None).unwrap();
        assert_eq!((meter.as_str(), qpm, inv.lyric_events), ("3/4", None, 1));
        assert!(score_xml(xml, Some("missing"), None).is_err());
    }

    #[test]
    fn explicit_voice_keeps_lyric_line_and_rejects_skipped_lyrics() {
        let xml = r#"<score-partwise><part id="P1"><measure number="1"><attributes><divisions>4</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes><note><duration>4</duration><voice>1</voice><lyric><text>u</text></lyric></note><note><duration>4</duration><voice>1</voice><lyric><text>na</text></lyric></note><backup><duration>8</duration></backup><note><duration>8</duration><voice>2</voice></note></measure></part></score-partwise>"#;
        assert!(score_xml(xml, Some("P1"), None).is_err());
        let (selected, _, _, _) = score_xml_voice(xml, Some("P1"), None, Some("1")).unwrap();
        assert_eq!(selected.lyric_events, 2);
        assert_eq!(
            selected
                .rows
                .iter()
                .map(|row| row.lyric.as_str())
                .collect::<Vec<_>>(),
            vec!["u", "na"]
        );
        assert!(score_xml_voice(xml, Some("P1"), None, Some("3")).is_err());
        let changed = xml.replace(
            "<voice>2</voice></note>",
            "<voice>2</voice><lyric><text>hidden</text></lyric></note>",
        );
        assert!(score_xml_voice(&changed, Some("P1"), None, Some("1")).is_err());
    }

    #[test]
    fn multiverse_musicxml_requires_selection_and_breaks_skipped_words() {
        let xml = r#"<score-partwise><part id="P1"><measure number="1"><attributes><divisions>4</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes><note><duration>2</duration><lyric number="v1"><syllabic>begin</syllabic><text>ca</text></lyric><lyric number="v2"><syllabic>begin</syllabic><text>la</text></lyric></note><note><duration>2</duration><lyric number="v1"><syllabic>end</syllabic><text>sa</text></lyric></note><note><duration>2</duration><lyric number="v2"><syllabic>end</syllabic><text>to</text></lyric></note></measure></part></score-partwise>"#;
        assert!(score_xml(xml, Some("P1"), None).is_err());
        let (first, meter, qpm, _) = score_xml(xml, Some("P1"), Some("v1")).unwrap();
        assert_eq!((meter.as_str(), qpm), ("2/4", None));
        assert_eq!(pulse_quarters(&meter, "quarter").unwrap(), 1.0);
        assert_eq!(first.lyric_events, 2);
        assert_eq!(
            first
                .rows
                .iter()
                .map(|r| r.lyric.as_str())
                .collect::<Vec<_>>(),
            vec!["ca", "sa"]
        );
        assert_eq!(
            word_candidates(&first.rows, 1.0)["candidates"][0]["word"],
            "casa"
        );
        let (second, _, _, _) = score_xml(xml, Some("P1"), Some("v2")).unwrap();
        assert_eq!(
            second
                .rows
                .iter()
                .map(|r| r.lyric.as_str())
                .collect::<Vec<_>>(),
            vec!["la", "to"]
        );
        assert!(second.rows[1].verse_gap_before);
        assert_eq!(
            word_candidates(&second.rows, 1.0)["candidates"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        assert!(score_xml(xml, Some("P1"), Some("missing")).is_err());
        let duplicated = xml.replace(
            "<lyric number=\"v2\"><syllabic>begin</syllabic><text>la</text></lyric>",
            "<lyric number=\"v2\"><syllabic>begin</syllabic><text>la</text></lyric><lyric number=\"v2\"><syllabic>single</syllabic><text>otra</text></lyric>",
        );
        assert!(score_xml(&duplicated, Some("P1"), Some("v2")).is_err());
        assert!(score_xml(&duplicated, Some("P1"), Some("v1")).is_ok());
        let disjoint = r#"<score-partwise><part id="P1"><measure><attributes><divisions>4</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes><note><duration>2</duration><lyric number="v1"><text>uno</text></lyric></note><note><duration>2</duration><lyric number="v2"><text>dos</text></lyric></note></measure></part></score-partwise>"#;
        assert!(score_xml(disjoint, Some("P1"), None).is_err());
        assert_eq!(
            score_xml(disjoint, Some("P1"), Some("v1"))
                .unwrap()
                .0
                .lyric_events,
            1
        );
    }

    #[test]
    fn engraved_words_keep_each_syllable_duration() {
        let rows = vec![
            SyllableRow {
                location: "n1".into(),
                lyric: "la".into(),
                source_word_id: None,
                syllabic: Some("single".into()),
                first_quarters: 0.5,
                total_quarters: 0.5,
                note_count: 1,
                verse_gap_before: false,
            },
            SyllableRow {
                location: "n2".into(),
                lyric: "cu".into(),
                source_word_id: None,
                syllabic: Some("begin".into()),
                first_quarters: 0.5,
                total_quarters: 0.5,
                note_count: 1,
                verse_gap_before: false,
            },
            SyllableRow {
                location: "n3".into(),
                lyric: "ca".into(),
                source_word_id: None,
                syllabic: Some("end".into()),
                first_quarters: 1.0,
                total_quarters: 1.5,
                note_count: 2,
                verse_gap_before: false,
            },
        ];
        let words = word_candidates(&rows, 1.0);
        assert_eq!(words["candidates"][1]["normalized_word"], "cuca");
        assert_eq!(
            words["candidates"][1]["first_note_pulses"],
            json!([0.5, 1.0])
        );
        assert_eq!(
            words["candidates"][1]["syllable_span_pulses"],
            json!([0.5, 1.5])
        );
        assert_eq!(words["candidates"][1]["note_count"], 3);
    }

    #[test]
    fn cache_bound_corpus_reports_without_accepting_changed_score() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-corpus-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let xml = br#"<score-partwise><movement-title>Synthetic</movement-title><part><measure><attributes><divisions>4</divisions><time><beats>6</beats><beat-type>8</beat-type></time></attributes><direction><sound tempo="90"/></direction><note><duration>2</duration><lyric><text>la</text></lyric></note><note><duration>4</duration></note></measure></part></score-partwise>"#;
        let ref_asset = fixture_asset(&cache, xml);
        let receipt = fixture_asset(&cache, br#"{"status":"selected"}"#);
        let draft = json!({"schema":"perform.performance-score.v1","notes":[{"start":1.0,"end":1.5,"lyric":"la","source_word_id":"w1"}]});
        let target_asset = fixture_asset(&cache, &serde_json::to_vec(&draft).unwrap());
        let job = json!({"schema":"perform.rhythm-corpus-job.v1","sources":[
            {"id":"ref","role":"reference","selection_state":"owner-selected","format":"musicxml",
             "score":ref_asset,"selection_receipt":receipt,"meter":"6/8","quarter_qpm":90.0,"pulse":"dotted-quarter"},
            {"id":"target","role":"target","selection_state":"unselected-draft","format":"perform-json",
             "score":target_asset,"meter":"3/4","quarter_qpm":80.0,"pulse":"quarter"}
        ]});
        let result = report(&job, &cache, "job").unwrap();
        assert_eq!(result["sources"][0]["pulse_qpm"], 60.0);
        assert_eq!(result["sources"][0]["multi_note_syllable_spans"], 1);
        assert_eq!(
            result["held_out_evaluation"]["status"],
            "insufficient-selected-references"
        );
        let mut research = job.clone();
        research["sources"][0]["selection_state"] = json!("research-reference");
        let rights = fixture_asset(&cache, b"CC0 synthetic fixture");
        let source_record = json!({"schema":"perform.external-score-source.v1",
            "title":"Synthetic",
            "score_sha256":job["sources"][0]["score"]["sha256"],
            "license":"CC0-1.0","processing_scope":"local-score-analysis",
            "source_url":"https://example.org/synthetic-score.xml",
            "rights_evidence":rights});
        research["sources"][0]["source_record"] =
            fixture_asset(&cache, &serde_json::to_vec(&source_record).unwrap());
        let research_report = report(&research, &cache, "job").unwrap();
        assert_eq!(
            research_report["held_out_evaluation"]["owner_selected_reference_count"],
            0
        );
        let mut mislabeled = research.clone();
        let bad_record = json!({"schema":"perform.external-score-source.v1",
            "title":"Different song", "score_sha256":job["sources"][0]["score"]["sha256"],
            "license":"CC0-1.0","processing_scope":"local-score-analysis",
            "source_url":"https://example.org/synthetic-score.xml", "rights_evidence":research["sources"][0]["source_record"]});
        mislabeled["sources"][0]["source_record"] =
            fixture_asset(&cache, &serde_json::to_vec(&bad_record).unwrap());
        assert!(report(&mislabeled, &cache, "job").is_err());
        research["sources"][0]["source_record"]["sha256"] = json!("0".repeat(64));
        assert!(report(&research, &cache, "job").is_err());
        let review_record = fixture_asset(&cache, br#"{"review":"synthetic"}"#);
        let annotation = json!({"schema":"perform.rhythm-word-annotations.v1",
            "selection_state":"owner-reviewed",
            "score_sha256":job["sources"][0]["score"]["sha256"],
            "review_record":review_record,
            "syllables":[{"location":"measure:?:lyric:1","word_id":"w1",
                "stress":"primary","syllable_position":"single"}]});
        let annotation_asset = fixture_asset(&cache, &serde_json::to_vec(&annotation).unwrap());
        let mut annotated = job.clone();
        annotated["sources"][0]["annotations"] = annotation_asset;
        let marked_report = report(&annotated, &cache, "job").unwrap();
        assert_eq!(
            marked_report["sources"][0]["reviewed_stress_statistics"]["primary"]["count"],
            1
        );
        assert_eq!(
            marked_report["sources"][0]["syllable_rows"][0]["reviewed_word_id"],
            "w1"
        );
        annotated["sources"][0]["annotations"]["sha256"] = json!("0".repeat(64));
        assert!(report(&annotated, &cache, "job").is_err());
        let mut changed = job.clone();
        changed["sources"][0]["score"]["sha256"] = json!("0".repeat(64));
        assert!(report(&changed, &cache, "job").is_err());
        changed = job.clone();
        changed["sources"][0]["selection_state"] = json!("unselected-draft");
        assert!(report(&changed, &cache, "job").is_err());
        fs::remove_dir_all(cache).unwrap();
    }
}
