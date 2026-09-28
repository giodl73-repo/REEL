//! Assemble verified passage vocals over one immutable song backing clock.

use crate::{asset_path, cache_output, digest, field, mix, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

fn source_matches(song: &Value, passage: &Value) -> bool {
    let Some(source) = song.as_object() else {
        return false;
    };
    let Some(current) = passage.as_object() else {
        return false;
    };
    source.iter().all(|(key, value)| match key.as_str() {
        "english" | "phrase_id" => true,
        "evidence" => value.as_str().is_some_and(|prefix| {
            current
                .get(key)
                .and_then(Value::as_str)
                .is_some_and(|s| s.starts_with(prefix))
        }),
        _ => current.get(key).map_or(
            !matches!(
                key.as_str(),
                "id" | "start" | "end" | "spanish" | "pitch_candidate"
            ),
            |seen| seen == value,
        ),
    })
}

fn passage_clock(session: &Value) -> Result<(f64, f64)> {
    let start = session["passage"]["start"]
        .as_f64()
        .context("missing passage start")?;
    let end = session["passage"]["end"]
        .as_f64()
        .context("missing passage end")?;
    ensure!(
        start.is_finite() && end.is_finite() && start >= 0.0 && end > start,
        "invalid passage clock"
    );
    Ok((start, end))
}

struct Passage {
    session: Value,
    job: Value,
    dry_path: std::path::PathBuf,
    receipt_row: Value,
}

fn verify_passages(job: &Value, full: &Value, cache: &Path) -> Result<(Vec<Passage>, Vec<Value>)> {
    let full_events = full["events"]
        .as_array()
        .context("full song has no events")?;
    let mut source_events = HashMap::new();
    for event in full_events {
        ensure!(
            source_events
                .insert(field(event, "id")?.to_owned(), event)
                .is_none(),
            "duplicate full-song event ID"
        );
    }
    let items = job["passages"]
        .as_array()
        .context("missing assembly passages")?;
    ensure!(!items.is_empty(), "assembly has no passages");
    let mut used = HashSet::new();
    let mut previous_end = f64::NEG_INFINITY;
    let mut verified = Vec::new();
    let mut phrase_differences = Vec::new();
    let (full_start, full_end) = passage_clock(full)?;
    for (index, item) in items.iter().enumerate() {
        let session_path = asset_path(cache, &item["session"])?;
        let candidate_path = asset_path(cache, &item["candidate"])?;
        let job_path = asset_path(cache, &item["mix_job"])?;
        let receipt_path = asset_path(cache, &item["mix_receipt"])?;
        // This validates the source score, performance underlay, candidate, model,
        // USTX, render receipt, dry vocal and use scope before any output is made.
        crate::dry::verify_for_mix(&session_path, &candidate_path, &job_path, cache)?;
        let session = read_json(&session_path)?;
        let mix_job = read_json(&job_path)?;
        let receipt = read_json(&receipt_path)?;
        let (start, end) = passage_clock(&session)?;
        ensure!(
            start >= previous_end && start >= full_start && end <= full_end,
            "assembly passages overlap or leave song clock"
        );
        previous_end = end;
        for key in ["original", "score", "backing"] {
            ensure!(
                session["sources"][key]["sha256"] == full["sources"][key]["sha256"],
                "passage {index} {key} source differs from song"
            );
        }
        let events = session["events"]
            .as_array()
            .context("passage has no events")?;
        let mut ids = Vec::new();
        for event in events {
            let id = field(event, "id")?;
            ensure!(used.insert(id.to_owned()), "duplicate assembly event {id}");
            let source = source_events
                .get(id)
                .context("passage event absent from song")?;
            ensure!(
                source_matches(source, event),
                "passage event differs from song: {id}"
            );
            if source["phrase_id"] != event["phrase_id"] {
                phrase_differences.push(json!({"event_id":id,
                    "song_phrase_id":source["phrase_id"],
                    "passage_phrase_id":event["phrase_id"]}));
            }
            ids.push(id.to_owned());
        }
        let expected = [
            ("job_id", mix_job["job_id"].clone()),
            ("session_id", session["session_id"].clone()),
            ("session_sha256", json!(digest(&session_path)?)),
            ("candidate_sha256", json!(digest(&candidate_path)?)),
            ("backing", full["sources"]["backing"].clone()),
            ("dry_vocal", mix_job["dry_vocal"].clone()),
            ("performance_score", mix_job["performance_score"].clone()),
            ("engine", mix_job["engine"].clone()),
            ("vocal_gain", mix_job["vocal_gain"].clone()),
            ("passage", session["passage"].clone()),
            ("language", job["language"].clone()),
        ];
        ensure!(
            field(&receipt, "schema")? == "perform.mix-receipt.v1"
                && field(&receipt, "selection_state")? == "unselected-audition"
                && expected.iter().all(|(key, value)| receipt[*key] == *value)
                && mix_job["backing_sha256"] == full["sources"]["backing"]["sha256"],
            "assembly mix receipt differs from pinned job"
        );
        asset_path(cache, &receipt["output"])?;
        let dry_path = asset_path(cache, &mix_job["dry_vocal"])?;
        let receipt_row = json!({"session":item["session"],"mix_job":item["mix_job"],
            "mix_receipt":item["mix_receipt"],"source_event_ids":ids,
            "start":start,"end":end,"dry_vocal":mix_job["dry_vocal"],
            "gain":mix_job["vocal_gain"]});
        verified.push(Passage {
            session,
            job: mix_job,
            dry_path,
            receipt_row,
        });
    }
    ensure!(
        used.len() == source_events.len(),
        "assembly leaves {} source events uncovered",
        source_events.len() - used.len()
    );
    Ok((verified, phrase_differences))
}

fn mix_song(backing: &mix::Pcm, passages: &[Passage]) -> Result<(Vec<f32>, f32, f32)> {
    let mut samples = backing.samples.clone();
    let channels = backing.channels as usize;
    for passage in passages {
        let vocal = mix::read_pcm(&passage.dry_path)?;
        ensure!(
            vocal.rate == backing.rate
                && (vocal.channels == 1 || vocal.channels == backing.channels),
            "assembly dry format differs from backing"
        );
        let (start, end) = passage_clock(&passage.session)?;
        let first = (start * backing.rate as f64).round() as usize;
        let last = (end * backing.rate as f64).round() as usize;
        ensure!(
            last <= backing.frames && first <= last && vocal.frames <= last - first,
            "assembly dry vocal exceeds passage"
        );
        let gain = passage.job["vocal_gain"]
            .as_f64()
            .context("missing vocal gain")? as f32;
        ensure!(
            gain.is_finite() && (0.0..=4.0).contains(&gain),
            "invalid vocal gain"
        );
        for frame in 0..vocal.frames {
            for channel in 0..channels {
                let vocal_channel = channel.min(vocal.channels as usize - 1);
                samples[(first + frame) * channels + channel] +=
                    gain * vocal.samples[frame * vocal.channels as usize + vocal_channel];
            }
        }
    }
    ensure!(
        samples.iter().all(|v| v.is_finite()),
        "non-finite assembly audio"
    );
    let peak = samples
        .iter()
        .fold(0.0_f32, |max, sample| max.max(sample.abs()));
    let scale = if peak > 0.98 { 0.98 / peak } else { 1.0 };
    for sample in &mut samples {
        *sample *= scale;
    }
    Ok((samples, peak, scale))
}

pub(crate) fn assemble_song(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform assemble-song JOB CACHE OUTPUT_DIR"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output_dir = Path::new(&args[3]);
    let job = read_json(job_path)?;
    ensure!(
        field(&job, "schema")? == "perform.song-assembly-job.v1"
            && field(&job, "selection_state")? == "unselected-audition"
            && matches!(field(&job, "language")?, "es" | "en"),
        "invalid assembly job state"
    );
    let id = field(&job, "job_id")?;
    ensure!(
        !id.is_empty()
            && id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)),
        "invalid assembly job ID"
    );
    let wav_path = output_dir.join(format!("{id}-mix.wav"));
    let receipt_path = output_dir.join(format!("{id}-receipt.json"));
    ensure!(
        !wav_path.exists() && !receipt_path.exists(),
        "refusing to overwrite assembly output"
    );
    let song_path = asset_path(cache, &job["song_session"])?;
    let full = read_json(&song_path)?;
    ensure!(
        field(&full, "schema")? == "perform.song-session.v1"
            && job["backing_sha256"] == full["sources"]["backing"]["sha256"],
        "assembly song session/backing mismatch"
    );
    let backing_path = asset_path(cache, &full["sources"]["backing"])?;
    let (passages, phrase_differences) = verify_passages(&job, &full, cache)?;
    let backing = mix::read_pcm(&backing_path)?;
    ensure!(
        backing.frames >= (passage_clock(&full)?.1 * backing.rate as f64).round() as usize,
        "backing shorter than full song clock"
    );
    let (samples, peak, scale) = mix_song(&backing, &passages)?;
    fs::create_dir_all(output_dir)?;
    mix::write_pcm24(&wav_path, backing.rate, backing.channels, &samples)?;
    let output = cache_output(cache, &wav_path)?;
    let receipt = json!({"schema":"perform.song-assembly-receipt.v1", "job_id":id,
        "job_sha256":digest(job_path)?, "selection_state":"unselected-audition",
        "language":job["language"], "song_session":job["song_session"],
        "backing":full["sources"]["backing"],
        "source_event_count":full["events"].as_array().context("song events missing")?.len(),
        "passages":passages.iter().map(|p| p.receipt_row.clone()).collect::<Vec<_>>(),
        "source_phrase_id_differences":phrase_differences,
        "sample_rate":backing.rate,"channels":backing.channels,"frames":backing.frames,
        "prelimit_peak":peak,"scale":scale,"output":output,
        "processing":"float32 sum of exact backing and pinned dry vocals; one global peak scale to at most 0.98; PCM24 output"});
    fs::write(
        &receipt_path,
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    let receipt_asset = cache_output(cache, &receipt_path)?;
    println!(
        "{}",
        json!({"output":output,"receipt":receipt_asset,
        "frames":backing.frames,"prelimit_peak":peak,"scale":scale})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_match_allows_language_and_phrase_label_but_not_clock() {
        let source = json!({"id":"e1","start":1.0,"end":2.0,
            "spanish":"sol","english":"sun","phrase_id":"one","evidence":"take"});
        let mut passage = json!({"id":"e1","start":1.0,"end":2.0,
            "spanish":"sol","english":"light","phrase_id":"two","evidence":"take 2"});
        assert!(source_matches(&source, &passage));
        passage["end"] = json!(2.1);
        assert!(!source_matches(&source, &passage));
    }
}
