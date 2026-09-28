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

fn check_role_clock(
    parallel: bool,
    previous_end: f64,
    role: Option<&str>,
    start: f64,
    end: f64,
    prior: &[(String, f64, f64)],
) -> Result<()> {
    if !parallel {
        ensure!(start >= previous_end, "assembly passages overlap");
        return Ok(());
    }
    let role = role.context("parallel passage has no role")?;
    ensure!(
        matches!(role, "male" | "female" | "chorus"),
        "invalid parallel role"
    );
    ensure!(
        prior.iter().all(|(other_role, other_start, other_end)| {
            other_role != role || end <= *other_start || start >= *other_end
        }),
        "parallel passages overlap within the same role"
    );
    Ok(())
}

fn check_role_notes(score: &Value, role: &str) -> Result<()> {
    ensure!(
        field(score, "schema")? == "perform.performance-score.v1",
        "parallel passage has wrong score schema"
    );
    let notes = score["notes"]
        .as_array()
        .context("parallel score has no notes")?;
    ensure!(!notes.is_empty(), "parallel score has no notes");
    ensure!(
        notes.iter().all(|note| note["lane"] == role),
        "parallel passage score lane differs from declared role"
    );
    Ok(())
}

fn verify_passages(job: &Value, full: &Value, cache: &Path) -> Result<(Vec<Passage>, Vec<Value>)> {
    let parallel = field(job, "schema")? == "perform.song-assembly-job.v2";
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
    let mut prior_roles: Vec<(String, f64, f64)> = Vec::new();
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
            start >= full_start && end <= full_end,
            "assembly passage leaves song clock"
        );
        let role = if parallel {
            Some(field(item, "role")?)
        } else {
            None
        };
        check_role_clock(parallel, previous_end, role, start, end, &prior_roles)?;
        previous_end = end;
        if let Some(role) = role {
            let score_path = asset_path(cache, &mix_job["performance_score"])?;
            let score = read_json(&score_path)?;
            check_role_notes(&score, role)?;
            prior_roles.push((role.to_owned(), start, end));
        }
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
        let mut receipt_row = json!({"session":item["session"],"mix_job":item["mix_job"],
            "mix_receipt":item["mix_receipt"],"source_event_ids":ids,
            "start":start,"end":end,"dry_vocal":mix_job["dry_vocal"],
            "gain":mix_job["vocal_gain"]});
        if let Some(role) = role {
            receipt_row["role"] = json!(role);
        }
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
        matches!(
            field(&job, "schema")?,
            "perform.song-assembly-job.v1" | "perform.song-assembly-job.v2"
        ) && field(&job, "selection_state")? == "unselected-audition"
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
    let parallel = field(&job, "schema")? == "perform.song-assembly-job.v2";
    let mut receipt = json!({"schema":if parallel {"perform.song-assembly-receipt.v2"} else {"perform.song-assembly-receipt.v1"}, "job_id":id,
        "job_sha256":digest(job_path)?, "selection_state":"unselected-audition",
        "language":job["language"], "song_session":job["song_session"],
        "backing":full["sources"]["backing"],
        "source_event_count":full["events"].as_array().context("song events missing")?.len(),
        "passages":passages.iter().map(|p| p.receipt_row.clone()).collect::<Vec<_>>(),
        "source_phrase_id_differences":phrase_differences,
        "sample_rate":backing.rate,"channels":backing.channels,"frames":backing.frames,
        "prelimit_peak":peak,"scale":scale,"output":output,
        "processing":"float32 sum of exact backing and pinned dry vocals; one global peak scale to at most 0.98; PCM24 output"});
    if parallel {
        receipt["assembly_mode"] = json!("parallel-role-passes");
    }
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

    #[test]
    fn parallel_roles_allow_cross_role_overlap_only() {
        let prior = vec![("male".to_owned(), 1.0, 2.0)];
        assert!(check_role_clock(true, 2.0, Some("female"), 1.5, 2.5, &prior).is_ok());
        assert!(check_role_clock(true, 2.0, Some("male"), 1.5, 2.5, &prior).is_err());
        assert!(check_role_clock(false, 2.0, None, 1.5, 2.5, &prior).is_err());
        assert!(check_role_clock(true, 2.0, Some("unknown"), 2.0, 2.5, &prior).is_err());
        assert!(check_role_clock(true, 2.0, Some("male"), 2.0, 2.5, &prior).is_ok());
    }

    #[test]
    fn parallel_role_requires_matching_score_lanes() {
        let score = json!({"schema":"perform.performance-score.v1","notes":[
            {"lane":"male"},{"lane":"male"}]});
        assert!(check_role_notes(&score, "male").is_ok());
        assert!(check_role_notes(&score, "female").is_err());
        assert!(
            check_role_notes(
                &json!({"schema":"perform.performance-score.v1","notes":[]}),
                "male"
            )
            .is_err()
        );
    }

    #[test]
    fn parallel_role_dry_stems_sum_on_one_backing_clock() {
        let root = std::env::temp_dir().join(format!(
            "perform-parallel-assembly-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let dry_path = root.join("dry.wav");
        mix::write_pcm24(&dry_path, 1000, 1, &vec![0.2; 1000]).unwrap();
        let passage = |start: f64| Passage {
            session: json!({"passage":{"start":start,"end":start+1.0}}),
            job: json!({"vocal_gain":1.0}),
            dry_path: dry_path.clone(),
            receipt_row: json!({}),
        };
        let backing = mix::Pcm {
            rate: 1000,
            channels: 1,
            frames: 3000,
            samples: vec![0.1; 3000],
        };
        let (samples, peak, scale) = mix_song(&backing, &[passage(0.5), passage(1.0)]).unwrap();
        assert!((samples[250] - 0.1).abs() < 0.0001);
        assert!((samples[750] - 0.3).abs() < 0.0001);
        assert!((samples[1250] - 0.5).abs() < 0.0001);
        assert!((samples[1750] - 0.3).abs() < 0.0001);
        assert!((peak - 0.5).abs() < 0.0001 && scale == 1.0);
        fs::remove_file(&dry_path).unwrap();
        fs::remove_dir(&root).unwrap();
    }

    #[test]
    fn parallel_job_verifies_two_role_mix_chains_and_rejects_bad_role() {
        let root = std::env::temp_dir().join(format!(
            "perform-parallel-job-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let cache = root.join("cache");
        let write_asset = |name: &str, bytes: &[u8]| -> Value {
            let path = root.join(name);
            fs::write(&path, bytes).unwrap();
            let mut asset = cache_output(&cache, &path).unwrap();
            asset["logical_id"] = json!(name);
            asset
        };
        let write_json = |name: &str, value: &Value| -> Value {
            write_asset(
                name,
                format!("{}\n", serde_json::to_string_pretty(value).unwrap()).as_bytes(),
            )
        };
        let source_score = write_asset("source-score.txt", b"synthetic score");
        let model = write_asset("model.txt", b"synthetic fixture engine");
        let backing_path = root.join("backing.wav");
        mix::write_pcm24(&backing_path, 1000, 1, &vec![0.1; 3000]).unwrap();
        let backing = cache_output(&cache, &backing_path).unwrap();
        let dry_path = root.join("dry.wav");
        mix::write_pcm24(&dry_path, 1000, 1, &vec![0.2; 1000]).unwrap();
        let dry = cache_output(&cache, &dry_path).unwrap();
        let sources =
            json!({"score":source_score,"original":backing,"vocal":dry,"backing":backing});
        let male_event = json!({"id":"male-e1","start":0.7,"end":1.3,"spanish":"la","lane":"male"});
        let female_event =
            json!({"id":"female-e1","start":0.8,"end":1.4,"spanish":"lo","lane":"female"});
        let full = json!({"schema":"perform.song-session.v1","session_id":"whole-synthetic",
            "passage":{"start":0.0,"end":3.0},"sources":sources,
            "events":[male_event,female_event]});
        let full_asset = write_json("full.json", &full);
        let mut passages = Vec::new();
        for (index, (role, event)) in [("male", &male_event), ("female", &female_event)]
            .into_iter()
            .enumerate()
        {
            let n = index + 1;
            let session = json!({"schema":"perform.song-session.v1","session_id":format!("part-{n}"),
                "passage":{"start":0.5,"end":1.5},"sources":sources,"events":[event]});
            let session_asset = write_json(&format!("session-{n}.json"), &session);
            let candidate = json!({"schema":"perform.candidate.v1","session_id":format!("part-{n}"),
                "source_sha256":source_score["sha256"],"edits":{}});
            let candidate_asset = write_json(&format!("candidate-{n}.json"), &candidate);
            let score = json!({"schema":"perform.performance-score.v1","session_id":format!("part-{n}"),
                "source_score_sha256":source_score["sha256"],"selection_state":"unselected-draft",
                "language":"es","passage":session["passage"],"import_source":source_score,
                "notes":[{"id":format!("note-{n}"),"source_event_ids":[event["id"]],
                    "start":event["start"],"end":event["end"],"pitch":60,"lyric":"la","lane":role}],
                "unmapped_source_event_ids":[]});
            let score_asset = write_json(&format!("score-{n}.json"), &score);
            let mix_job = json!({"schema":"perform.mix-job.v1","job_id":format!("mix-{n}"),
                "session_id":format!("part-{n}"),"candidate_sha256":candidate_asset["sha256"],
                "backing_sha256":backing["sha256"],"language":"es",
                "selection_state":"unselected-audition","vocal_gain":1.0,
                "dry_vocal":dry,"performance_score":score_asset,
                "engine":{"engine_id":"synthetic-fixture","voice_kind":"synthetic","model":model}});
            let mix_job_asset = write_json(&format!("mix-job-{n}.json"), &mix_job);
            mix::mix_passage(&[
                "mix-passage".to_owned(),
                root.join(format!("session-{n}.json")).display().to_string(),
                root.join(format!("candidate-{n}.json"))
                    .display()
                    .to_string(),
                root.join(format!("mix-job-{n}.json")).display().to_string(),
                cache.display().to_string(),
                root.join(format!("mix-output-{n}")).display().to_string(),
            ])
            .unwrap();
            let receipt_path = root.join(format!("mix-output-{n}/mix-{n}-receipt.json"));
            let mut receipt_asset = cache_output(&cache, &receipt_path).unwrap();
            receipt_asset["logical_id"] = json!(format!("mix-receipt-{n}"));
            passages.push(
                json!({"role":role,"session":session_asset,"candidate":candidate_asset,
                "mix_job":mix_job_asset,"mix_receipt":receipt_asset}),
            );
        }
        let job = json!({"schema":"perform.song-assembly-job.v2","job_id":"two-role-fixture",
            "selection_state":"unselected-audition","language":"es","song_session":full_asset,
            "backing_sha256":backing["sha256"],"passages":passages});
        let job_path = root.join("assembly-job.json");
        fs::write(
            &job_path,
            format!("{}\n", serde_json::to_string_pretty(&job).unwrap()),
        )
        .unwrap();
        let output = root.join("assembled");
        assemble_song(&[
            "assemble-song".to_owned(),
            job_path.display().to_string(),
            cache.display().to_string(),
            output.display().to_string(),
        ])
        .unwrap();
        let result = mix::read_pcm(&output.join("two-role-fixture-mix.wav")).unwrap();
        assert_eq!(result.frames, 3000);
        assert!((result.samples[1000] - 0.5).abs() < 0.0001);
        let receipt = read_json(&output.join("two-role-fixture-receipt.json")).unwrap();
        assert_eq!(receipt["schema"], "perform.song-assembly-receipt.v2");
        assert_eq!(receipt["assembly_mode"], "parallel-role-passes");
        assert_eq!(receipt["source_event_count"], 2);

        let mut wrong_role = job.clone();
        wrong_role["passages"][1]["role"] = json!("male");
        let wrong_path = root.join("wrong-role.json");
        fs::write(&wrong_path, serde_json::to_vec(&wrong_role).unwrap()).unwrap();
        let rejected_output = root.join("rejected");
        assert!(
            assemble_song(&[
                "assemble-song".to_owned(),
                wrong_path.display().to_string(),
                cache.display().to_string(),
                rejected_output.display().to_string(),
            ])
            .is_err()
        );
        assert!(!rejected_output.exists());
        let mut wrong_receipt = job.clone();
        wrong_receipt["passages"][1]["mix_receipt"] = job["passages"][0]["mix_receipt"].clone();
        let wrong_receipt_path = root.join("wrong-receipt.json");
        fs::write(
            &wrong_receipt_path,
            serde_json::to_vec(&wrong_receipt).unwrap(),
        )
        .unwrap();
        let rejected_receipt_output = root.join("rejected-receipt");
        assert!(
            assemble_song(&[
                "assemble-song".to_owned(),
                wrong_receipt_path.display().to_string(),
                cache.display().to_string(),
                rejected_receipt_output.display().to_string(),
            ])
            .is_err()
        );
        assert!(!rejected_receipt_output.exists());
        let mut wrong_backing = job.clone();
        wrong_backing["backing_sha256"] = json!("0".repeat(64));
        let wrong_backing_path = root.join("wrong-backing.json");
        fs::write(
            &wrong_backing_path,
            serde_json::to_vec(&wrong_backing).unwrap(),
        )
        .unwrap();
        let rejected_backing_output = root.join("rejected-backing");
        assert!(
            assemble_song(&[
                "assemble-song".to_owned(),
                wrong_backing_path.display().to_string(),
                cache.display().to_string(),
                rejected_backing_output.display().to_string(),
            ])
            .is_err()
        );
        assert!(!rejected_backing_output.exists());
        assert!(root.starts_with(std::env::temp_dir()));
        fs::remove_dir_all(root).unwrap();
    }
}
