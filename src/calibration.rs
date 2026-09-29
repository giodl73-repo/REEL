//! Compare a source-bound score word set to a recording word/phone clock.

use crate::{asset_path, cache_output, digest, field, read_json, word_clock};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn number(value: &Value, name: &str) -> Result<f64> {
    let result = value[name]
        .as_f64()
        .with_context(|| format!("missing numeric {name}"))?;
    ensure!(result.is_finite(), "non-finite {name}");
    Ok(result)
}

fn median(values: &mut [f64]) -> Result<f64> {
    ensure!(!values.is_empty(), "no eligible recording words");
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    Ok(if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

fn validated_ledger(ledger: &Value, score: &Value, cache: &Path) -> Result<()> {
    ensure!(
        field(ledger, "schema")? == "perform.recording-word-ledger.v1"
            && field(ledger, "song")? == field(score, "song")?
            && matches!(
                field(ledger, "clock_method")?,
                "recording-alignment-clock" | "vocal-phone-clock"
            )
            && matches!(
                field(ledger, "word_identity_status")?,
                "candidate" | "reviewed"
            ),
        "recording ledger identity or method differs"
    );
    ensure!(
        ledger["source_audio"] == score["source_audio"],
        "recording ledger and score set use different source audio"
    );
    asset_path(cache, &ledger["source_audio"])?;
    let words = ledger["words"]
        .as_array()
        .context("recording ledger has no words")?;
    ensure!(!words.is_empty(), "empty recording word ledger");
    let mut seen = HashSet::new();
    let mut previous_end = 0.0_f64;
    for word in words {
        let id = field(word, "id")?;
        let key = field(word, "lexical_key")?;
        ensure!(
            !id.is_empty()
                && seen.insert(id.to_owned())
                && !key.is_empty()
                && key.chars().all(char::is_alphabetic),
            "invalid recording word identity"
        );
        let start = number(word, "start")?;
        let end = number(word, "end")?;
        ensure!(
            start >= previous_end - 0.001 && end > start,
            "recording word clocks overlap or run backward"
        );
        previous_end = end;
        let phones = word["phones"].as_array().context("missing word phones")?;
        ensure!(!phones.is_empty(), "empty word phones");
        let mut cursor = start;
        for phone in phones {
            let label = field(phone, "label")?;
            let p_start = number(phone, "start")?;
            let p_end = number(phone, "end")?;
            ensure!(
                !label.is_empty()
                    && p_start >= cursor - 0.015
                    && p_start <= cursor + 0.015
                    && p_end > p_start
                    && p_end <= end + 0.015,
                "phone intervals differ from word clock: {id}"
            );
            cursor = p_end;
        }
        ensure!(
            (cursor - end).abs() <= 0.015,
            "phone intervals do not cover word: {id}"
        );
    }
    Ok(())
}

fn compare(score: &Value, ledger: &Value, lower: f64, upper: f64, basis: &str) -> Result<Value> {
    ensure!(
        lower.is_finite() && upper.is_finite() && lower > 0.0 && upper > lower,
        "invalid duration ratio thresholds"
    );
    let method = field(score, "timing_method")?;
    ensure!(
        matches!(method, "selected-notation-clock" | "candidate-score-clock"),
        "calibration requires a score clock"
    );
    ensure!(
        matches!(basis, "independent-notation" | "shared-recording-derived"),
        "invalid comparison basis"
    );
    ensure!(
        basis != "independent-notation" || method == "selected-notation-clock",
        "only selected notation may claim independent score timing"
    );
    let independent = basis == "independent-notation";
    let score_words = score["words"].as_array().context("missing score words")?;
    let recording = ledger["words"]
        .as_array()
        .context("missing recording words")?;
    let mut cursor = 0_usize;
    let mut rows = Vec::new();
    let mut ratios = Vec::new();
    for word in score_words {
        let key = field(word, "lexical_key")?;
        let (index, matched) = recording
            .iter()
            .enumerate()
            .skip(cursor)
            .find(|(_, item)| item["lexical_key"] == key)
            .with_context(|| {
                format!(
                    "score word has no monotonic recording match: {}",
                    field(word, "id").unwrap_or("?")
                )
            })?;
        cursor = index + 1;
        let durations = word["syllable_seconds"]
            .as_array()
            .context("missing score syllable seconds")?;
        let score_seconds = durations.iter().try_fold(0.0, |sum, item| -> Result<f64> {
            let value = item.as_f64().context("non-numeric score syllable")?;
            ensure!(value.is_finite() && value > 0.0, "invalid score syllable");
            Ok(sum + value)
        })?;
        let recording_seconds = number(matched, "end")? - number(matched, "start")?;
        let ratio = recording_seconds / score_seconds;
        let phones = matched["phones"].as_array().unwrap();
        let unresolved = phones
            .iter()
            .any(|phone| matches!(phone["label"].as_str(), Some("spn" | "SPN" | "<unk>")));
        let dominant = phones
            .iter()
            .max_by(|a, b| {
                let a_length = a["end"].as_f64().unwrap() - a["start"].as_f64().unwrap();
                let b_length = b["end"].as_f64().unwrap() - b["start"].as_f64().unwrap();
                a_length.total_cmp(&b_length)
            })
            .unwrap();
        let dominant_share =
            (number(dominant, "end")? - number(dominant, "start")?) / recording_seconds;
        let last = phones.last().unwrap();
        let last_label = field(last, "label")?;
        let last_share = (number(last, "end")? - number(last, "start")?) / recording_seconds;
        let terminal_consonant_review = !unresolved
            && !matches!(last_label, "a" | "e" | "i" | "o" | "u")
            && number(last, "end")? - number(last, "start")? > 0.5
            && last_share > 0.5;
        if !unresolved {
            ratios.push(ratio);
        }
        rows.push(json!({"score_word_id":word["id"],"recording_word_id":matched["id"],
            "recording_word_index":index,"lexical_key":key,"score_event_ids":word["event_ids"],
            "score_seconds":score_seconds,"recording_start":matched["start"],
            "recording_end":matched["end"],"recording_seconds":recording_seconds,
            "recording_to_score_ratio":ratio,"phone_labels":phones.iter().map(|phone| &phone["label"]).collect::<Vec<_>>(),
            "dominant_phone":dominant["label"],"dominant_phone_share":dominant_share,
            "contains_unresolved_phone":unresolved,"quantitative_eligible":!unresolved,
            "terminal_consonant_boundary_review":terminal_consonant_review,
            "duration_prompt":independent && !unresolved && (ratio <= lower || ratio >= upper)}));
    }
    let median = median(&mut ratios)?;
    let prompt_count = rows
        .iter()
        .filter(|row| row["duration_prompt"] == true)
        .count();
    Ok(
        json!({"schema":"perform.score-recording-word-calibration.v1",
        "song":score["song"],"score_timing_method":score["timing_method"],
        "recording_clock_method":ledger["clock_method"],
        "comparison_basis":basis,"independent_comparison":independent,
        "score_word_count":score_words.len(),"recording_word_count":recording.len(),
        "monotonic_match_count":rows.len(),"quantitative_eligible_word_count":ratios.len(),
        "median_recording_to_score_ratio":median,"duration_prompt_count":prompt_count,
        "thresholds":{"lower":lower,"upper":upper},"rows":rows,
        "claim_boundary":if independent {"Independent selected notation and recording clocks yield listening prompts, not score corrections. Word identity and phone boundaries retain their input review status."} else {"Shared recording-derived clocks are a technical join only; duration agreement cannot validate the score and no correction prompts are emitted."}}),
    )
}

pub fn calibrate_word_clocks(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform calibrate-word-clocks JOB CACHE OUTPUT"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "refusing to overwrite calibration report");
    let job_sha = digest(job_path)?;
    let job = read_json(job_path)?;
    ensure!(
        field(&job, "schema")? == "perform.score-recording-calibration-job.v1",
        "wrong calibration job schema"
    );
    asset_path(cache, &json!({"sha256":job_sha,"bytes":fs::metadata(job_path)?.len(),"cache_uri":format!("cache://sha256/{job_sha}")}))
        .context("calibration job must be cached")?;
    let score = word_clock::clock_set(&json!({"set":job["score_set"]}), cache)?;
    let ledger_path = asset_path(cache, &job["recording_ledger"])?;
    let ledger = read_json(&ledger_path)?;
    validated_ledger(&ledger, &score, cache)?;
    let mut report = compare(
        &score,
        &ledger,
        number(&job, "ratio_lower")?,
        number(&job, "ratio_upper")?,
        field(&job, "comparison_basis")?,
    )?;
    report["job_sha256"] = json!(job_sha);
    report["score_set"] = job["score_set"].clone();
    report["recording_ledger"] = job["recording_ledger"].clone();
    report["source_audio"] = score["source_audio"].clone();
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    cache_output(cache, output)?;
    println!("{}", output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cached(root: &Path, data: &[u8]) -> Value {
        let sha = format!("{:x}", Sha256::digest(data));
        let path = root.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, data).unwrap();
        json!({"sha256":sha,"bytes":data.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn repeated_word_match_preserves_order_and_spn_cannot_prompt() {
        let score = json!({"song":"Synthetic","timing_method":"selected-notation-clock",
            "words":[{"id":"a","lexical_key":"canto","event_ids":["e1","e2"],"syllable_seconds":[0.2,0.3]},
                     {"id":"b","lexical_key":"canto","event_ids":["e3","e4"],"syllable_seconds":[0.2,0.3]}]});
        let ledger = json!({"clock_method":"recording-alignment-clock","words":[
            {"id":"r1","lexical_key":"canto","start":0.0,"end":1.0,"phones":[{"label":"a","start":0.0,"end":1.0}]},
            {"id":"r2","lexical_key":"canto","start":1.0,"end":2.0,"phones":[{"label":"spn","start":1.0,"end":2.0}]}]});
        let report = compare(&score, &ledger, 0.7, 1.4, "independent-notation").unwrap();
        assert_eq!(report["monotonic_match_count"], 2);
        assert_eq!(report["quantitative_eligible_word_count"], 1);
        assert_eq!(report["duration_prompt_count"], 1);
        assert_eq!(report["rows"][0]["recording_word_id"], "r1");
        assert_eq!(report["rows"][1]["recording_word_id"], "r2");
        assert_eq!(report["rows"][1]["duration_prompt"], false);
        let shared = compare(&score, &ledger, 0.7, 1.4, "shared-recording-derived").unwrap();
        assert_eq!(shared["duration_prompt_count"], 0);
        let candidate = json!({"timing_method":"candidate-score-clock","words":score["words"]});
        assert!(compare(&candidate, &ledger, 0.7, 1.4, "independent-notation").is_err());
    }

    #[test]
    fn source_audio_binding_rejects_a_different_recording() {
        let root = std::env::temp_dir();
        let score = json!({"song":"Synthetic","source_audio":{"sha256":"a"}});
        let ledger = json!({"schema":"perform.recording-word-ledger.v1","song":"Synthetic",
            "clock_method":"recording-alignment-clock","word_identity_status":"candidate",
            "source_audio":{"sha256":"b"},"words":[]});
        assert!(validated_ledger(&ledger, &score, &root).is_err());
    }

    #[test]
    fn cached_command_rejects_changed_job_and_emits_bound_report() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "perform-calibration-{}-{nonce}",
            std::process::id()
        ));
        let cache = root.join("cache");
        fs::create_dir_all(&root).unwrap();
        let audio = cached(&cache, b"synthetic recording");
        let evidence = json!({"events":[{"id":"e1","start":0.0,"end":0.2},
                                        {"id":"e2","start":0.2,"end":0.5}]});
        let evidence_ref = cached(&cache, &serde_json::to_vec(&evidence).unwrap());
        let score = json!({"schema":"perform.word-clock-set.v1","song":"Synthetic",
            "timing_method":"candidate-score-clock","source_audio":audio,
            "timing_evidence":evidence_ref,
            "words":[{"id":"w1","lexical_key":"canto","syllable_count":2,"stress_index":0,
                      "syllable_seconds":[0.2,0.3],"event_ids":["e1","e2"]}]});
        let score_ref = cached(&cache, &serde_json::to_vec(&score).unwrap());
        let ledger = json!({"schema":"perform.recording-word-ledger.v1","song":"Synthetic",
            "clock_method":"recording-alignment-clock","word_identity_status":"candidate",
            "source_audio":score["source_audio"],
            "words":[{"id":"r1","lexical_key":"canto","start":0.0,"end":1.0,
                      "phones":[{"label":"a","start":0.0,"end":1.0}]}]});
        let ledger_ref = cached(&cache, &serde_json::to_vec(&ledger).unwrap());
        let job = json!({"schema":"perform.score-recording-calibration-job.v1",
            "score_set":score_ref,"recording_ledger":ledger_ref,
            "ratio_lower":0.7,"ratio_upper":1.4,"comparison_basis":"shared-recording-derived"});
        let job_path = root.join("job.json");
        let original = serde_json::to_vec(&job).unwrap();
        fs::write(&job_path, &original).unwrap();
        cached(&cache, &original);
        let output = root.join("report.json");
        let args = vec![
            "calibrate-word-clocks".to_owned(),
            job_path.display().to_string(),
            cache.display().to_string(),
            output.display().to_string(),
        ];
        calibrate_word_clocks(&args).unwrap();
        let report = read_json(&output).unwrap();
        assert_eq!(report["duration_prompt_count"], 0);
        assert_eq!(report["independent_comparison"], false);
        assert_eq!(report["score_set"], score_ref);
        assert!(calibrate_word_clocks(&args).is_err());
        let altered = root.join("altered.json");
        fs::write(
            &altered,
            b"{\"schema\":\"perform.score-recording-calibration-job.v1\"}",
        )
        .unwrap();
        let altered_args = vec![
            args[0].clone(),
            altered.display().to_string(),
            args[2].clone(),
            root.join("other.json").display().to_string(),
        ];
        assert!(calibrate_word_clocks(&altered_args).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
