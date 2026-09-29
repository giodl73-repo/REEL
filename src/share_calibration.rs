//! Compare notation and recording word shares on one verified lyric event order.

use crate::{asset_path, cache_output, digest, field, read_json, word_clock};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn letters(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect()
}

fn report(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.score-recording-share-job.v1",
        "wrong share job schema"
    );
    let threshold = job["review_share_difference"]
        .as_f64()
        .context("missing share threshold")?;
    ensure!(
        threshold.is_finite() && threshold > 0.0 && threshold < 1.0,
        "invalid share threshold"
    );
    let rhythm = read_json(&asset_path(cache, &job["rhythm_report"])?)?;
    ensure!(
        field(&rhythm, "schema")? == "perform.rhythm-corpus-report.v1",
        "wrong rhythm report schema"
    );
    let source_id = field(job, "source_id")?;
    let sources = rhythm["sources"]
        .as_array()
        .context("rhythm report has no sources")?;
    let chosen = sources
        .iter()
        .filter(|source| source["id"] == source_id)
        .collect::<Vec<_>>();
    ensure!(chosen.len() == 1, "score source missing or duplicated");
    let score = chosen[0];
    ensure!(
        field(score, "role")? == "target",
        "score source must be target"
    );
    ensure!(
        matches!(
            field(score, "selection_state")?,
            "unselected-draft" | "owner-selected"
        ),
        "research notation cannot calibrate a project recording"
    );
    if score["selection_state"] == "owner-selected" {
        asset_path(cache, &score["selection_receipt"]).context("verify selected score receipt")?;
    }
    asset_path(cache, &score["score"])?;
    let source = read_json(&asset_path(cache, &job["score_binding"])?)?;
    ensure!(
        field(&source, "schema")? == "perform.score-source-binding.v1",
        "wrong score binding schema"
    );
    ensure!(
        source["score"] == score["score"] && source["selection_state"] == score["selection_state"],
        "score binding differs from rhythm source"
    );
    asset_path(cache, &source["source_package"])?;
    let set = word_clock::clock_set(&json!({"set":job["recording_set"]}), cache)?;
    ensure!(
        matches!(
            field(&set, "timing_method")?,
            "recording-alignment-clock" | "vocal-phone-clock"
        ),
        "recording set must declare its acoustic timing method"
    );
    ensure!(
        source["song"] == set["song"] && source["source_audio"] == set["source_audio"],
        "score binding song or audio differs from recording set"
    );
    let evidence = read_json(&asset_path(cache, &set["timing_evidence"])?)?;
    let events = evidence["events"]
        .as_array()
        .context("recording evidence has no events")?;
    let rows = score["syllable_rows"]
        .as_array()
        .context("score has no lyric rows")?;
    ensure!(
        events.len() == rows.len(),
        "score and recording event coverage differs"
    );
    let mut positions = HashMap::new();
    for (position, (event, row)) in events.iter().zip(rows).enumerate() {
        let id = event["id"]
            .as_str()
            .or_else(|| event["event_id"].as_str())
            .context("recording event has no ID")?;
        ensure!(
            positions.insert(id.to_owned(), position).is_none(),
            "duplicate recording event ID"
        );
        ensure!(
            letters(field(event, "text")?) == letters(field(row, "lyric")?),
            "score and recording lyric order differs at event {id}"
        );
    }
    let mut comparisons = Vec::new();
    for word in set["words"]
        .as_array()
        .context("recording set has no words")?
    {
        let ids = word["event_ids"]
            .as_array()
            .context("word has no event IDs")?;
        let durations = word["syllable_seconds"]
            .as_array()
            .context("word has no recording durations")?;
        let stress = word["stress_index"]
            .as_u64()
            .context("word has no stress index")? as usize;
        ensure!(
            ids.len() == durations.len() && stress < ids.len(),
            "word span differs"
        );
        let mut score_durations = Vec::new();
        let mut recording_durations = Vec::new();
        let mut locations = Vec::new();
        let mut previous = None;
        let mut text = String::new();
        for (id, value) in ids.iter().zip(durations) {
            let event_id = id.as_str().context("non-string event ID")?;
            let position = *positions
                .get(event_id)
                .context("word event absent from full recording order")?;
            if let Some(prior) = previous {
                ensure!(position == prior + 1, "word skips a score lyric event");
            }
            previous = Some(position);
            let row = &rows[position];
            text.push_str(field(row, "lyric")?);
            let quarters = row["span_quarter_beats"]
                .as_f64()
                .context("score lyric has no beat span")?;
            let seconds = value.as_f64().context("recording word has no seconds")?;
            ensure!(
                quarters.is_finite() && quarters > 0.0 && seconds.is_finite() && seconds > 0.0,
                "invalid score or recording syllable duration"
            );
            score_durations.push(quarters);
            recording_durations.push(seconds);
            locations.push(row["location"].clone());
        }
        ensure!(
            letters(&text) == letters(field(word, "lexical_key")?),
            "word key differs from score lyric syllables"
        );
        let score_share = score_durations[stress] / score_durations.iter().sum::<f64>();
        let recording_share = recording_durations[stress] / recording_durations.iter().sum::<f64>();
        let delta = recording_share - score_share;
        comparisons.push(
            json!({"word_id":word["id"],"lexical_key":word["lexical_key"],
            "event_ids":ids,"score_locations":locations,"stress_index":stress,
            "score_quarter_beats":score_durations,"recording_seconds":recording_durations,
            "score_stress_share":score_share,"recording_stress_share":recording_share,
            "signed_share_difference":delta,"absolute_share_difference":delta.abs(),
            "listening_prompt":delta.abs() >= threshold}),
        );
    }
    comparisons.sort_by(|a, b| {
        b["absolute_share_difference"]
            .as_f64()
            .unwrap()
            .total_cmp(&a["absolute_share_difference"].as_f64().unwrap())
    });
    let prompts = comparisons
        .iter()
        .filter(|row| row["listening_prompt"] == true)
        .count();
    Ok(
        json!({"schema":"perform.score-recording-share-report.v1","job_sha256":job_sha,
        "song":set["song"],"source_audio":set["source_audio"],
        "score":score["score"],"score_selection_state":score["selection_state"],
        "recording_timing_method":set["timing_method"],
        "word_identity_status":set["word_identity_status"].as_str().unwrap_or("unspecified"),
        "score_binding":job["score_binding"],"rhythm_report":job["rhythm_report"],
        "recording_set":job["recording_set"],"lyric_event_count":rows.len(),
        "compared_word_count":comparisons.len(),"listening_prompt_count":prompts,
        "review_share_difference":threshold,"comparisons":comparisons,
        "claim_boundary":"Score beat shares and recording second shares are dimensionless contrasts. Candidate score notation may be provisional or derived from recording evidence. Prompts request source listening and score review; no note edit, poem change, singer selection or approval is implied."}),
    )
}

pub fn compare_score_recording_shares(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform compare-score-recording-shares JOB CACHE OUTPUT"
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
    )?;
    let result = report(&read_json(job_path)?, cache, &job_sha)?;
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
    use sha2::{Digest, Sha256};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cached(root: &Path, value: &Value) -> Value {
        let data = serde_json::to_vec(value).unwrap();
        let sha = format!("{:x}", Sha256::digest(&data));
        let path = root.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &data).unwrap();
        json!({"sha256":sha,"bytes":data.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn compares_notation_with_recording_and_rejects_wrong_order_or_binding() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-share-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let audio = cached(&cache, &json!({"synthetic":"audio"}));
        let score = cached(&cache, &json!({"synthetic":"score"}));
        let package = cached(&cache, &json!({"synthetic":"package"}));
        let rhythm = json!({"schema":"perform.rhythm-corpus-report.v1","sources":[{
            "id":"test","role":"target","selection_state":"unselected-draft","score":score,
            "syllable_rows":[{"location":"n1","lyric":"u","span_quarter_beats":1.0},
                {"location":"n2","lyric":"na","span_quarter_beats":1.0}]}]});
        let rhythm_ref = cached(&cache, &rhythm);
        let evidence = json!({"events":[{"id":"e1","text":"u","start":0.0,"end":0.8},
            {"id":"e2","text":"na","start":0.8,"end":1.0}]});
        let evidence_ref = cached(&cache, &evidence);
        let set = json!({"schema":"perform.word-clock-set.v1","song":"Synthetic",
            "timing_method":"recording-alignment-clock","source_audio":audio,
            "timing_evidence":evidence_ref,"word_identity_status":"candidate",
            "words":[{"id":"w1","lexical_key":"una","syllable_count":2,"stress_index":0,
                "syllable_seconds":[0.8,0.2],"event_ids":["e1","e2"]}]});
        let set_ref = cached(&cache, &set);
        let binding = json!({"schema":"perform.score-source-binding.v1","song":"Synthetic",
            "selection_state":"unselected-draft","score":score,"source_audio":audio,
            "source_package":package});
        let binding_ref = cached(&cache, &binding);
        let job = json!({"schema":"perform.score-recording-share-job.v1",
            "rhythm_report":rhythm_ref,"source_id":"test","recording_set":set_ref,
            "score_binding":binding_ref,"review_share_difference":0.2});
        let result = report(&job, &cache, "synthetic").unwrap();
        assert_eq!(result["lyric_event_count"], 2);
        assert_eq!(result["listening_prompt_count"], 1);
        assert_eq!(result["comparisons"][0]["score_stress_share"], 0.5);
        let mut bad_rhythm = rhythm;
        bad_rhythm["sources"][0]["syllable_rows"][1]["lyric"] = json!("no");
        let mut bad_job = job.clone();
        bad_job["rhythm_report"] = cached(&cache, &bad_rhythm);
        assert!(report(&bad_job, &cache, "synthetic").is_err());
        let mut bad_binding = binding;
        bad_binding["source_audio"] = cached(&cache, &json!({"different":"audio"}));
        bad_job = job;
        bad_job["score_binding"] = cached(&cache, &bad_binding);
        assert!(report(&bad_job, &cache, "synthetic").is_err());
    }
}
