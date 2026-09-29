//! Compare the same recorded word occurrences under two verified clock methods.

use crate::{asset_path, cache_output, digest, field, read_json, word_clock};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn comparison<'a>(report: &'a Value, word_id: &str) -> Result<&'a Value> {
    let matches = report["comparisons"]
        .as_array()
        .context("comparison report has no rows")?
        .iter()
        .filter(|row| row["target_word_id"] == word_id)
        .collect::<Vec<_>>();
    ensure!(matches.len() == 1, "target word missing or duplicated");
    Ok(matches[0])
}

fn occurrence_identity(row: &Value) -> Result<Value> {
    let sources = row["reference_occurrences"]
        .as_object()
        .context("comparison has no reference occurrences")?;
    let mut result = serde_json::Map::new();
    for (song, occurrences) in sources {
        result.insert(
            song.clone(),
            Value::Array(
                occurrences
                    .as_array()
                    .context("reference occurrences are not an array")?
                    .iter()
                    .map(|word| json!({"word_id":word["word_id"],"event_ids":word["event_ids"]}))
                    .collect(),
            ),
        );
    }
    Ok(Value::Object(result))
}

fn audio_by_song(report: &Value) -> Result<HashMap<String, Value>> {
    let mut audio = HashMap::new();
    for source in report["reference_songs"]
        .as_array()
        .context("missing reference source identities")?
    {
        let song = field(source, "song")?;
        ensure!(
            !source["source_audio"].is_null(),
            "method comparison requires recorded reference songs"
        );
        ensure!(
            audio
                .insert(song.to_owned(), source["source_audio"].clone())
                .is_none(),
            "duplicate reference song"
        );
    }
    Ok(audio)
}

fn checked_report(job_ref: &Value, cache: &Path) -> Result<Value> {
    let path = asset_path(cache, job_ref).context("verify comparison job")?;
    word_clock::report(&read_json(&path)?, cache, &digest(&path)?)
}

fn overlap_share(first: &Value, second: &Value, prefix: &str) -> Result<f64> {
    let start_key = format!("{prefix}start");
    let end_key = format!("{prefix}end");
    let a_start = first[&start_key]
        .as_f64()
        .context("primary word start missing")?;
    let a_end = first[&end_key]
        .as_f64()
        .context("primary word end missing")?;
    let b_start = second[&start_key]
        .as_f64()
        .context("alternate word start missing")?;
    let b_end = second[&end_key]
        .as_f64()
        .context("alternate word end missing")?;
    ensure!(a_end > a_start && b_end > b_start, "invalid word span");
    let overlap = (a_end.min(b_end) - a_start.max(b_start)).max(0.0);
    Ok(overlap / (a_end - a_start).min(b_end - b_start))
}

fn method_report(job: &Value, cache: &Path) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.word-clock-method-comparison-job.v1",
        "wrong method comparison job schema"
    );
    let word_id = field(job, "target_word_id")?;
    ensure!(!word_id.is_empty(), "empty target word ID");
    let primary = checked_report(&job["primary_job"], cache)?;
    let alternate = checked_report(&job["alternate_job"], cache)?;
    let a = comparison(&primary, word_id)?;
    let b = comparison(&alternate, word_id)?;
    ensure!(
        primary["target_song"] == alternate["target_song"]
            && primary["target_source_audio"] == alternate["target_source_audio"]
            && !primary["target_source_audio"].is_null(),
        "target song or source audio changed"
    );
    ensure!(
        audio_by_song(&primary)? == audio_by_song(&alternate)?,
        "reference source audio changed"
    );
    for key in [
        "target_word_id",
        "target_event_ids",
        "lexical_key",
        "syllable_count",
        "stress_index",
        "reference_song_count",
    ] {
        ensure!(
            a[key] == b[key],
            "word identity or reference coverage changed: {key}"
        );
    }
    ensure!(
        occurrence_identity(a)? == occurrence_identity(b)?,
        "reference word occurrences changed"
    );
    let target_overlap = overlap_share(a, b, "target_")?;
    ensure!(
        target_overlap >= 0.25,
        "target word spans do not locate the same recorded occurrence"
    );
    let mut reference_overlaps = serde_json::Map::new();
    for (song, first_words) in a["reference_occurrences"].as_object().unwrap() {
        let second_words = b["reference_occurrences"][song].as_array().unwrap();
        let ratios = first_words
            .as_array()
            .unwrap()
            .iter()
            .zip(second_words)
            .map(|(first, second)| {
                let ratio = overlap_share(first, second, "")?;
                ensure!(
                    ratio >= 0.25,
                    "reference word spans do not locate the same recorded occurrence: {song}"
                );
                Ok(ratio)
            })
            .collect::<Result<Vec<f64>>>()?;
        reference_overlaps.insert(song.clone(), json!(ratios));
    }
    let first = a["signed_difference"]
        .as_f64()
        .context("primary difference missing")?;
    let second = b["signed_difference"]
        .as_f64()
        .context("alternate difference missing")?;
    let direction_stable = first.signum() == second.signum() && first != 0.0 && second != 0.0;
    let prompt_stable = a["review_prompt"] == b["review_prompt"];
    let review_state = if !direction_stable || !prompt_stable {
        "boundary-method-review"
    } else if a["review_prompt"] == true {
        "method-stable-listening"
    } else {
        "below-threshold"
    };
    Ok(
        json!({"schema":"perform.word-clock-method-comparison-report.v1",
        "selection_state":"read-only-review-evidence",
        "target_song":primary["target_song"],"target_word_id":word_id,
        "target_event_ids":a["target_event_ids"],"lexical_key":a["lexical_key"],
        "source_audio":primary["target_source_audio"],
        "minimum_word_span_overlap_share":0.25,
        "target_word_span_overlap_share":target_overlap,
        "reference_word_span_overlap_shares":reference_overlaps,
        "reference_occurrence_identity":occurrence_identity(a)?,
        "primary_job":job["primary_job"],"alternate_job":job["alternate_job"],
        "primary":{"timing_method":primary["target_timing_method"],
            "target_stress_share":a["target_stress_share"],
            "reference_median_stress_share":a["reference_median_stress_share"],
            "signed_difference":first,"review_prompt":a["review_prompt"],
            "reference_song_medians":a["reference_song_medians"]},
        "alternate":{"timing_method":alternate["target_timing_method"],
            "target_stress_share":b["target_stress_share"],
            "reference_median_stress_share":b["reference_median_stress_share"],
            "signed_difference":second,"review_prompt":b["review_prompt"],
            "reference_song_medians":b["reference_song_medians"]},
        "difference_shift":second-first,"direction_stable":direction_stable,
        "prompt_stable":prompt_stable,"review_state":review_state,
        "claim_boundary":"Both methods use the same source recordings and exact word occurrences. A stable direction is a listening cue, not a score correction; a changed direction requires boundary-method review."}),
    )
}

pub fn compare_word_clock_methods(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform compare-word-clock-methods JOB CACHE OUTPUT"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "output already exists");
    let job_sha = digest(job_path)?;
    asset_path(
        cache,
        &json!({"sha256":job_sha,"bytes":fs::metadata(job_path)?.len(),
        "cache_uri":format!("cache://sha256/{job_sha}")}),
    )
    .context("method comparison job must be cached")?;
    let mut result = method_report(&read_json(job_path)?, cache)?;
    result["job_sha256"] = json!(job_sha);
    fs::write(output, serde_json::to_vec_pretty(&result)?)?;
    println!(
        "{}",
        serde_json::to_string(&json!({"report":cache_output(cache, output)?}))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture(cache: &Path, bytes: &[u8]) -> Value {
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = cache.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    fn set(cache: &Path, song: &str, method: &str, first: f64) -> Value {
        let audio = fixture(cache, format!("selected audio {song}").as_bytes());
        let evidence = json!({"events":[{"id":"a","start":0.0,"end":first},
            {"id":"b","start":first,"end":1.0}]});
        let timing = fixture(cache, &serde_json::to_vec(&evidence).unwrap());
        let value = json!({"schema":"perform.word-clock-set.v1","song":song,
            "timing_method":method,"source_audio":audio,"timing_evidence":timing,
            "words":[{"id":"w1","lexical_key":"para","syllable_count":2,
                "stress_index":0,"syllable_seconds":[first,1.0-first],"event_ids":["a","b"]}]});
        fixture(cache, &serde_json::to_vec(&value).unwrap())
    }

    fn comparison_job(target: Value, a: Value, b: Value) -> Value {
        json!({"schema":"perform.word-clock-comparison-job.v1",
            "minimum_reference_songs":2,"review_share_difference":0.2,
            "sources":[{"id":"target","role":"target","set":target},
                {"id":"a","role":"reference","set":a},
                {"id":"b","role":"reference","set":b}]})
    }

    #[test]
    fn identifies_direction_reversal_and_rejects_changed_identity() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-methods-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let primary = comparison_job(
            set(&cache, "target", "candidate-score-clock", 0.2),
            set(&cache, "a", "candidate-score-clock", 0.6),
            set(&cache, "b", "candidate-score-clock", 0.6),
        );
        let alternate = comparison_job(
            set(&cache, "target", "recording-alignment-clock", 0.8),
            set(&cache, "a", "recording-alignment-clock", 0.5),
            set(&cache, "b", "recording-alignment-clock", 0.5),
        );
        let job = json!({"schema":"perform.word-clock-method-comparison-job.v1",
            "target_word_id":"w1","primary_job":fixture(&cache,&serde_json::to_vec(&primary).unwrap()),
            "alternate_job":fixture(&cache,&serde_json::to_vec(&alternate).unwrap())});
        let result = method_report(&job, &cache).unwrap();
        assert_eq!(result["direction_stable"], false);
        assert_eq!(result["review_state"], "boundary-method-review");
        assert!((result["primary"]["signed_difference"].as_f64().unwrap() + 0.4).abs() < 1e-9);
        assert!((result["alternate"]["signed_difference"].as_f64().unwrap() - 0.3).abs() < 1e-9);
        let mut changed_audio = alternate.clone();
        let target_path = asset_path(&cache, &changed_audio["sources"][0]["set"]).unwrap();
        let mut target = read_json(&target_path).unwrap();
        target["source_audio"] = fixture(&cache, b"different selected audio");
        changed_audio["sources"][0]["set"] = fixture(&cache, &serde_json::to_vec(&target).unwrap());
        let mut wrong = job.clone();
        wrong["alternate_job"] = fixture(&cache, &serde_json::to_vec(&changed_audio).unwrap());
        assert!(method_report(&wrong, &cache).is_err());
        let mut shifted = alternate.clone();
        let target_path = asset_path(&cache, &shifted["sources"][0]["set"]).unwrap();
        let mut target = read_json(&target_path).unwrap();
        let evidence = json!({"events":[{"id":"a","start":4.0,"end":4.8},
            {"id":"b","start":4.8,"end":5.0}]});
        target["timing_evidence"] = fixture(&cache, &serde_json::to_vec(&evidence).unwrap());
        shifted["sources"][0]["set"] = fixture(&cache, &serde_json::to_vec(&target).unwrap());
        wrong["alternate_job"] = fixture(&cache, &serde_json::to_vec(&shifted).unwrap());
        assert!(method_report(&wrong, &cache).is_err());
        let mut changed_id = alternate;
        let reference_path = asset_path(&cache, &changed_id["sources"][1]["set"]).unwrap();
        let mut reference = read_json(&reference_path).unwrap();
        reference["words"][0]["id"] = json!("other-word");
        changed_id["sources"][1]["set"] = fixture(&cache, &serde_json::to_vec(&reference).unwrap());
        wrong["alternate_job"] = fixture(&cache, &serde_json::to_vec(&changed_id).unwrap());
        assert!(method_report(&wrong, &cache).is_err());
    }
}
