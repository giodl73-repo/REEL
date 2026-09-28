//! Cache-bound dry vocal signal prompts. No score or take is selected here.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn number(value: &Value, key: &str) -> Result<f64> {
    let result = value[key]
        .as_f64()
        .with_context(|| format!("missing {key}"))?;
    ensure!(result.is_finite(), "non-finite {key}");
    Ok(result)
}

fn round9(value: f64) -> f64 {
    (value * 1_000_000_000.0).round() / 1_000_000_000.0
}

fn median(values: &[f64]) -> Result<f64> {
    ensure!(!values.is_empty(), "dry vocal has no reference note");
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    Ok(if sorted.len() % 2 == 0 {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    } else {
        sorted[mid]
    })
}

struct Wave {
    rate: u32,
    channels: u16,
    energy: Vec<f64>,
    peak: Vec<f64>,
}

fn read_wave(path: &Path) -> Result<Wave> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    ensure!(
        spec.sample_rate > 0 && (1..=2).contains(&spec.channels),
        "unsupported dry WAV rate/channels"
    );
    let samples = match spec.sample_format {
        hound::SampleFormat::Float if spec.bits_per_sample == 32 => reader
            .samples::<f32>()
            .map(|sample| Ok(sample? as f64))
            .collect::<Result<Vec<_>>>()?,
        hound::SampleFormat::Int if spec.bits_per_sample <= 16 => {
            let scale = 2_f64.powi(spec.bits_per_sample as i32 - 1);
            reader
                .samples::<i16>()
                .map(|sample| Ok(sample? as f64 / scale))
                .collect::<Result<Vec<_>>>()?
        }
        hound::SampleFormat::Int if spec.bits_per_sample <= 32 => {
            let scale = 2_f64.powi(spec.bits_per_sample as i32 - 1);
            reader
                .samples::<i32>()
                .map(|sample| Ok(sample? as f64 / scale))
                .collect::<Result<Vec<_>>>()?
        }
        _ => anyhow::bail!("unsupported dry WAV encoding"),
    };
    ensure!(
        !samples.is_empty() && samples.len() % spec.channels as usize == 0,
        "empty or incomplete dry WAV"
    );
    ensure!(
        samples.iter().all(|sample| sample.is_finite()),
        "non-finite dry WAV sample"
    );
    let mut energy = Vec::with_capacity(samples.len() / spec.channels as usize);
    let mut peak = Vec::with_capacity(energy.capacity());
    for frame in samples.chunks_exact(spec.channels as usize) {
        energy.push(frame.iter().map(|v| v * v).sum::<f64>() / frame.len() as f64);
        peak.push(frame.iter().map(|v| v.abs()).fold(0.0_f64, f64::max));
    }
    Ok(Wave {
        rate: spec.sample_rate,
        channels: spec.channels,
        energy,
        peak,
    })
}

fn score_links(session: &Value, score: &Value) -> Result<()> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1",
        "wrong session schema"
    );
    ensure!(
        field(score, "schema")? == "perform.performance-score.v1",
        "wrong performance-score schema"
    );
    ensure!(
        field(session, "session_id")? == field(score, "session_id")?,
        "session/score mismatch"
    );
    ensure!(
        field(score, "source_score_sha256")? == field(&session["sources"]["score"], "sha256")?,
        "score source differs"
    );
    ensure!(
        field(score, "selection_state")? == "unselected-draft",
        "score is not an unselected draft"
    );
    ensure!(
        score["passage"] == session["passage"],
        "score/session passage differs"
    );
    let events = session["events"]
        .as_array()
        .context("session events missing")?;
    let known = events
        .iter()
        .map(|event| field(event, "id"))
        .collect::<Result<HashSet<_>>>()?;
    ensure!(known.len() == events.len(), "duplicate session event ID");
    let notes = score["notes"].as_array().context("score notes missing")?;
    ensure!(!notes.is_empty(), "score has no notes");
    let mut seen_notes = HashSet::new();
    let mut linked = HashSet::new();
    for note in notes {
        ensure!(seen_notes.insert(field(note, "id")?), "duplicate note ID");
        let sources = note["source_event_ids"]
            .as_array()
            .context("note source links missing")?;
        ensure!(!sources.is_empty(), "note has no source event");
        for source in sources {
            let id = source.as_str().context("invalid source event ID")?;
            ensure!(known.contains(id), "note references unknown source event");
            linked.insert(id);
        }
    }
    let unmapped = score["unmapped_source_event_ids"]
        .as_array()
        .context("unmapped source list missing")?;
    for source in unmapped {
        let id = source.as_str().context("invalid unmapped event ID")?;
        ensure!(
            known.contains(id) && !linked.contains(id),
            "invalid unmapped event"
        );
        linked.insert(id);
    }
    ensure!(
        linked == known,
        "score does not account for every source event"
    );
    Ok(())
}

fn ticks_seconds(tick: i64, tempos: &[(i64, f64)]) -> Result<f64> {
    ensure!(tick >= 0, "negative USTX tick");
    let mut total = 0.0;
    for (index, &(position, bpm)) in tempos.iter().enumerate() {
        let stop = tick.min(tempos.get(index + 1).map_or(tick, |next| next.0));
        if stop > position {
            total += (stop - position) as f64 * 60.0 / (480.0 * bpm);
        }
        if tick <= stop {
            break;
        }
    }
    Ok(total)
}

fn verify_ustx(cache: &Path, job: &Value, score: &Value, origin: f64) -> Result<()> {
    let path = asset_path(cache, &job["ustx"])?;
    let project: Value = serde_yaml::from_slice(&fs::read(path)?).context("parse cached USTX")?;
    let tempos = if let Some(rows) = project["tempos"].as_array() {
        rows.iter()
            .map(|row| {
                Ok((
                    row["position"].as_i64().context("tempo tick missing")?,
                    number(row, "bpm")?,
                ))
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![(0, number(&project, "bpm")?)]
    };
    ensure!(
        !tempos.is_empty()
            && tempos[0].0 == 0
            && tempos.windows(2).all(|pair| pair[1].0 > pair[0].0)
            && tempos.iter().all(|(_, bpm)| *bpm > 0.0),
        "invalid USTX tempo map"
    );
    let parts = project["voice_parts"]
        .as_array()
        .context("USTX voice parts missing")?;
    let mut rendered = Vec::new();
    for part in parts {
        let offset = part["position"].as_i64().unwrap_or(0);
        for note in part["notes"].as_array().context("USTX notes missing")? {
            let tick = offset
                + note["position"]
                    .as_i64()
                    .context("USTX note tick missing")?;
            let duration = note["duration"]
                .as_i64()
                .context("USTX note duration missing")?;
            ensure!(duration > 0, "invalid USTX note duration");
            rendered.push((
                origin + ticks_seconds(tick, &tempos)?,
                origin + ticks_seconds(tick + duration, &tempos)?,
                note["tone"].as_i64().context("USTX pitch missing")?,
                field(note, "lyric")?.to_owned(),
            ));
        }
    }
    rendered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let notes = score["notes"].as_array().context("score notes missing")?;
    ensure!(
        rendered.len() == notes.len(),
        "USTX/score note count differs"
    );
    for (rendered, source) in rendered.iter().zip(notes) {
        ensure!(
            (rendered.0 - number(source, "start")?).abs() <= 0.002
                && (rendered.1 - number(source, "end")?).abs() <= 0.002
                && rendered.2 == source["pitch"].as_i64().context("score pitch missing")?
                && rendered.3 == field(source, "lyric")?,
            "USTX notes differ from pinned performance score"
        );
    }
    Ok(())
}

fn verify_engine(cache: &Path, job: &Value, score: &Value, origin: f64, wave: &Wave) -> Result<()> {
    let engine = &job["engine"];
    let model_path = asset_path(cache, &engine["model"])?;
    match field(engine, "voice_kind")? {
        "synthetic" => {}
        "human" => {
            let permission = &engine["permission"];
            let path = asset_path(cache, &permission["receipt"])?;
            let record = read_json(&path)?;
            ensure!(
                field(&record, "schema")? == "perform.voice-permission.v1"
                    && field(&record, "decision")? == "approved"
                    && record["speaker_id"] == engine["speaker_id"]
                    && record["model_sha256"] == engine["model"]["sha256"]
                    && record["mode"] == "synthesized-singing"
                    && record["use"] == "private-audition"
                    && record["languages"]
                        .as_array()
                        .is_some_and(|langs| langs.contains(&job["language"]))
                    && record["recorded_by"]
                        .as_str()
                        .is_some_and(|name| !name.trim().is_empty()),
                "voice permission does not cover this job"
            );
        }
        _ => anyhow::bail!("unsupported voice kind"),
    }
    if field(engine, "engine_id")? != "openutau-diffsinger" {
        return Ok(());
    }
    ensure!(
        field(engine, "voice_kind")? == "synthetic",
        "OpenUtau human model unsupported"
    );
    let bundle = read_json(&model_path)?;
    ensure!(
        field(&bundle, "schema")? == "perform.model-bundle.v1"
            && field(&bundle, "component_kind")? == "singer"
            && field(&bundle, "voice_kind")? == "synthetic"
            && field(&bundle, "selection_state")? == "technical-audition-only",
        "invalid singer bundle"
    );
    let render_job = read_json(&asset_path(cache, &engine["render_job"])?)?;
    let receipt = read_json(&asset_path(cache, &engine["render_receipt"])?)?;
    ensure!(
        field(&render_job, "schema")? == "perform.openutau-job.v1"
            && field(&receipt, "schema")? == "perform.openutau-receipt.v1"
            && field(&render_job, "selection_state")? == "technical-audition-only"
            && field(&receipt, "selection_state")? == "technical-audition-only"
            && field(&receipt, "job_sha256")? == field(&engine["render_job"], "sha256")?
            && render_job["job_id"] == receipt["job_id"]
            && render_job["language"] == job["language"]
            && receipt["language"] == job["language"]
            && render_job["singer_id"] == engine["singer_id"]
            && receipt["singer_id"] == engine["singer_id"]
            && render_job["voice_color"] == engine["voice_color"]
            && receipt["voice_color"] == engine["voice_color"]
            && render_job["singer_model_id"] == bundle["model_id"]
            && receipt["singer_model_id"] == bundle["model_id"]
            && render_job["singer_bundle_sha256"] == engine["model"]["sha256"]
            && receipt["singer_bundle_sha256"] == engine["model"]["sha256"]
            && render_job["vocoder_model_id"] == receipt["vocoder_model_id"]
            && render_job["vocoder_bundle_sha256"] == receipt["vocoder_bundle_sha256"]
            && render_job["ustx"] == receipt["ustx"]
            && render_job["runtime_core"] == receipt["runtime_core"]
            && receipt["dry_vocal"]["sha256"] == job["dry_vocal"]["sha256"]
            && receipt["dry_vocal"]["bytes"] == job["dry_vocal"]["bytes"]
            && receipt["dry_vocal"]["cache_uri"] == job["dry_vocal"]["cache_uri"],
        "OpenUtau render chain differs"
    );
    asset_path(cache, &render_job["runtime_core"])?;
    ensure!(
        receipt["sample_rate"].as_u64() == Some(wave.rate as u64)
            && receipt["channels"].as_u64() == Some(wave.channels as u64)
            && receipt["frames"].as_u64() == Some(wave.energy.len() as u64),
        "render receipt WAV format differs"
    );
    verify_ustx(cache, &render_job, score, origin)?;
    Ok(())
}

fn apply_prompts(rows: &mut [Value], reference: f64) -> Result<(usize, usize)> {
    let mut short = 0;
    let mut quiet = 0;
    for index in 0..rows.len() {
        let duration = number(&rows[index], "duration_seconds")?;
        if rows[index]["lyric"] != "+" && duration < 0.12 {
            rows[index]["prompts"]
                .as_array_mut()
                .context("prompts missing")?
                .push(json!("short-word-onset-review"));
            short += 1;
        }
        if index == 0 || index + 1 == rows.len() || duration < 0.06 {
            continue;
        }
        let before = &rows[index - 1];
        let after = &rows[index + 1];
        let touching = number(&rows[index], "start")? - number(before, "end")? <= 0.02
            && number(after, "start")? - number(&rows[index], "end")? <= 0.02;
        let neighbor_floor = number(before, "rms")?.min(number(after, "rms")?);
        if touching
            && neighbor_floor >= reference / 4.0
            && number(&rows[index], "rms")? <= 0.15 * neighbor_floor
        {
            rows[index]["prompts"]
                .as_array_mut()
                .context("prompts missing")?
                .push(json!("isolated-low-energy-slot-review"));
            quiet += 1;
        }
    }
    Ok((short, quiet))
}

fn make_report(
    session_path: &Path,
    candidate_path: &Path,
    job_path: &Path,
    cache: &Path,
) -> Result<Value> {
    let session = read_json(session_path)?;
    let candidate = read_json(candidate_path)?;
    let job = read_json(job_path)?;
    let session_sha = digest(session_path)?;
    let candidate_sha = digest(candidate_path)?;
    let job_sha = digest(job_path)?;
    ensure!(
        field(&candidate, "schema")? == "perform.candidate.v1"
            && candidate["session_id"] == session["session_id"]
            && candidate["source_sha256"] == session["sources"]["score"]["sha256"],
        "candidate/source mismatch"
    );
    ensure!(
        field(&job, "schema")? == "perform.mix-job.v1"
            && job["session_id"] == session["session_id"]
            && field(&job, "candidate_sha256")? == candidate_sha
            && job["backing_sha256"] == session["sources"]["backing"]["sha256"]
            && field(&job, "selection_state")? == "unselected-audition"
            && (job["language"] == "es" || job["language"] == "en"),
        "mix job/session mismatch"
    );
    for name in ["score", "original", "vocal", "backing"] {
        asset_path(cache, &session["sources"][name])?;
    }
    let score = read_json(&asset_path(cache, &job["performance_score"])?)?;
    score_links(&session, &score)?;
    ensure!(
        score["language"] == job["language"],
        "score/job language differs"
    );
    asset_path(cache, &score["import_source"])?;
    let dry_path = asset_path(cache, &job["dry_vocal"])?;
    let wave = read_wave(&dry_path)?;
    let origin = number(&session["passage"], "start")?;
    verify_engine(cache, &job, &score, origin, &wave)?;
    let mut rows = Vec::new();
    let mut reference_values = Vec::new();
    for note in score["notes"].as_array().context("score notes missing")? {
        let start = number(note, "start")?;
        let end = number(note, "end")?;
        let first = ((start - origin) * wave.rate as f64).round() as isize;
        let last = ((end - origin) * wave.rate as f64).round() as isize;
        ensure!(
            first >= 0 && last > first && last as usize <= wave.energy.len(),
            "note outside dry vocal"
        );
        let range = first as usize..last as usize;
        let rms = (wave.energy[range.clone()].iter().sum::<f64>() / range.len() as f64).sqrt();
        let peak = wave.peak[range].iter().copied().fold(0.0_f64, f64::max);
        if end - start >= 0.12 {
            reference_values.push(rms);
        }
        rows.push(json!({"note_id": field(note, "id")?, "source_event_ids": note["source_event_ids"],
            "lyric": field(note, "lyric")?, "start": start, "end": end,
            "duration_seconds": round9(end-start), "rms": round9(rms), "peak": round9(peak), "prompts": []}));
    }
    let reference = median(&reference_values)?;
    ensure!(
        reference > 0.0,
        "dry vocal has no measurable reference signal"
    );
    let (short, quiet) = apply_prompts(&mut rows, reference)?;
    Ok(
        json!({"schema":"perform.dry-render-audit.v1", "session_id":session["session_id"],
        "mix_job_id":job["job_id"], "language":job["language"], "selection_state":"unselected-audition",
        "session_sha256":session_sha, "candidate_sha256":candidate_sha, "mix_job_sha256":job_sha,
        "performance_score":job["performance_score"], "dry_vocal":job["dry_vocal"], "engine":job["engine"],
        "sample_rate":wave.rate, "frames":wave.energy.len(), "channels":wave.channels,
        "reference_note_rms":round9(reference),
        "thresholds":{"short_word_onset_seconds":0.12,"isolated_low_energy_ratio_to_quieter_neighbor":0.15,
            "maximum_neighbor_gap_seconds":0.02,"minimum_neighbor_rms_ratio_to_reference":0.25},
        "summary":{"notes":rows.len(),"short_word_onsets":short,"isolated_low_energy_slots":quiet},
        "notes":rows,"claim_boundary":"Signal and slot-length prompts only. Quiet consonants, rests and phrasing may be intentional. No note, word, score or take is corrected or selected."}),
    )
}

pub(crate) fn verify_for_mix(
    session_path: &Path,
    candidate_path: &Path,
    job_path: &Path,
    cache: &Path,
) -> Result<()> {
    make_report(session_path, candidate_path, job_path, cache).map(|_| ())
}

pub(crate) fn audit_dry(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 6,
        "usage: perform audit-dry SESSION CANDIDATE MIX_JOB CACHE OUTPUT"
    );
    let output = Path::new(&args[5]);
    ensure!(!output.exists(), "refusing to overwrite dry audit");
    let report = make_report(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        Path::new(&args[4]),
    )?;
    fs::create_dir_all(output.parent().context("audit output has no parent")?)?;
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    let cached = cache_output(Path::new(&args[4]), output)?;
    println!("{}", json!({"report":cached,"summary":report["summary"]}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts_distinguish_silent_slot_and_short_word_onset() {
        let mut rows = vec![
            json!({"lyric":"one","start":1.0,"end":1.2,"duration_seconds":0.2,"rms":0.2,"prompts":[]}),
            json!({"lyric":"two","start":1.2,"end":1.4,"duration_seconds":0.2,"rms":0.0,"prompts":[]}),
            json!({"lyric":"three","start":1.4,"end":1.6,"duration_seconds":0.2,"rms":0.25,"prompts":[]}),
            json!({"lyric":"four","start":1.6,"end":1.67,"duration_seconds":0.07,"rms":0.2,"prompts":[]}),
        ];
        let reference = median(&[0.2, 0.0, 0.25]).unwrap();
        assert_eq!(apply_prompts(&mut rows, reference).unwrap(), (1, 1));
        assert_eq!(
            rows[1]["prompts"],
            json!(["isolated-low-energy-slot-review"])
        );
        assert_eq!(rows[3]["prompts"], json!(["short-word-onset-review"]));
    }

    #[test]
    fn rejects_an_interior_word_boundary_without_score_links() {
        let session = json!({"schema":"perform.song-session.v1","session_id":"s",
            "sources":{"score":{"sha256":"abc"}},"events":[{"id":"a"}],
            "passage":{"start":0,"end":1}});
        let score = json!({"schema":"perform.performance-score.v1","session_id":"s",
            "source_score_sha256":"abc","selection_state":"unselected-draft",
            "passage":{"start":0,"end":1},"notes":[{"id":"n","source_event_ids":["other"]}],
            "unmapped_source_event_ids":[]});
        assert!(score_links(&session, &score).is_err());
    }
}
