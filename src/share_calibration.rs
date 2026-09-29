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
    let role = field(score, "role")?;
    ensure!(
        role == "target" || (role == "reference" && score["selection_state"] == "owner-selected"),
        "score source must be a target or owner-selected reference"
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
    let mut result = json!({"schema":"perform.score-recording-share-report.v1","job_sha256":job_sha,
        "song":set["song"],"source_audio":set["source_audio"],
        "score":score["score"],"score_role":role,"score_selection_state":score["selection_state"],
        "recording_timing_method":set["timing_method"],
        "word_identity_status":set["word_identity_status"].as_str().unwrap_or("unspecified"),
        "score_binding":job["score_binding"],"rhythm_report":job["rhythm_report"],
        "recording_set":job["recording_set"],"lyric_event_count":rows.len(),
        "compared_word_count":comparisons.len(),"listening_prompt_count":prompts,
        "review_share_difference":threshold,"comparisons":comparisons,
        "claim_boundary":"Score beat shares and recording second shares are dimensionless contrasts. Candidate score notation may be provisional or derived from recording evidence. Prompts request source listening and score review; no note edit, poem change, singer selection or approval is implied."});
    if !job["alternate_recording_set"].is_null() {
        ensure!(
            job["alternate_recording_set"] != job["recording_set"],
            "alternate recording set must differ"
        );
        let mut alternate_job = job.clone();
        alternate_job["recording_set"] = job["alternate_recording_set"].clone();
        alternate_job
            .as_object_mut()
            .context("share job must be an object")?
            .remove("alternate_recording_set");
        let alternate = report(&alternate_job, cache, job_sha)?;
        ensure!(
            alternate["song"] == result["song"]
                && alternate["source_audio"] == result["source_audio"]
                && alternate["score"] == result["score"]
                && alternate["compared_word_count"] == result["compared_word_count"],
            "alternate recording set changes song, source, score, or word coverage"
        );
        let alternate_rows = alternate["comparisons"]
            .as_array()
            .context("alternate report has no comparisons")?
            .iter()
            .map(|row| Ok((field(row, "word_id")?.to_owned(), row)))
            .collect::<Result<HashMap<_, _>>>()?;
        ensure!(
            alternate_rows.len() == comparisons.len(),
            "alternate word IDs differ"
        );
        let primary_evidence = &evidence;
        let alternate_set =
            word_clock::clock_set(&json!({"set":job["alternate_recording_set"]}), cache)?;
        let alternate_evidence = read_json(&asset_path(cache, &alternate_set["timing_evidence"])?)?;
        let mut stable = 0;
        let mut lost = 0;
        let mut gained = 0;
        let mut incompatible = 0;
        let mut supported_survivors = 0;
        let mut supported_unchanged_survivors = 0;
        let mut review_survivors = 0;
        let mut unassessed_survivors = 0;
        for row in result["comparisons"]
            .as_array_mut()
            .context("report has no comparisons")?
        {
            let other = alternate_rows
                .get(field(row, "word_id")?)
                .context("alternate word ID missing")?;
            ensure!(
                row["event_ids"] == other["event_ids"]
                    && row["lexical_key"] == other["lexical_key"]
                    && row["stress_index"] == other["stress_index"]
                    && row["score_quarter_beats"] == other["score_quarter_beats"]
                    && row["score_locations"] == other["score_locations"],
                "alternate word identity or notation differs"
            );
            let ids = row["event_ids"]
                .as_array()
                .context("word has no event IDs")?;
            let span = |source: &Value| -> Result<(f64, f64)> {
                let events = source["events"]
                    .as_array()
                    .context("timing evidence has no events")?;
                let mut start = f64::INFINITY;
                let mut end = f64::NEG_INFINITY;
                for id in ids {
                    let matches = events
                        .iter()
                        .filter(|event| event["id"] == *id || event["event_id"] == *id)
                        .collect::<Vec<_>>();
                    ensure!(
                        matches.len() == 1,
                        "word event missing or duplicated in timing evidence"
                    );
                    let event = matches[0];
                    start = start.min(event["start"].as_f64().context("event has no start")?);
                    end = end.max(event["end"].as_f64().context("event has no end")?);
                }
                Ok((start, end))
            };
            let (primary_start, primary_end) = span(primary_evidence)?;
            let (alternate_start, alternate_end) = span(&alternate_evidence)?;
            let mut max_event_boundary_shift = 0.0_f64;
            for id in ids {
                let primary = primary_evidence["events"]
                    .as_array()
                    .context("primary timing evidence has no events")?
                    .iter()
                    .find(|event| event["id"] == *id || event["event_id"] == *id)
                    .context("primary event missing")?;
                let alternate = alternate_evidence["events"]
                    .as_array()
                    .context("alternate timing evidence has no events")?
                    .iter()
                    .find(|event| event["id"] == *id || event["event_id"] == *id)
                    .context("alternate event missing")?;
                for edge in ["start", "end"] {
                    let left = primary[edge]
                        .as_f64()
                        .context("primary event edge missing")?;
                    let right = alternate[edge]
                        .as_f64()
                        .context("alternate event edge missing")?;
                    max_event_boundary_shift = max_event_boundary_shift.max((left - right).abs());
                }
            }
            let event_clock_unchanged = max_event_boundary_shift <= 0.002;
            let alternate_events = alternate_evidence["events"]
                .as_array()
                .context("alternate timing evidence has no events")?;
            let mut join_statuses = Vec::new();
            let mut any_review_required = false;
            for id in ids {
                let matches = alternate_events
                    .iter()
                    .filter(|event| event["id"] == *id || event["event_id"] == *id)
                    .collect::<Vec<_>>();
                ensure!(
                    matches.len() == 1,
                    "alternate join event missing or duplicated"
                );
                let event = matches[0];
                let status = event["join_status"].as_str().unwrap_or("unavailable");
                ensure!(
                    matches!(
                        status,
                        "independent-joins-agree" | "disputed-join" | "unavailable"
                    ),
                    "unsupported alternate join status"
                );
                join_statuses.push(status);
                any_review_required |= event["review_required"] == true;
            }
            let join_quality = if join_statuses.contains(&"disputed-join") || any_review_required {
                "review-required"
            } else if join_statuses
                .iter()
                .all(|status| *status == "independent-joins-agree")
                && ids.iter().all(|id| {
                    alternate_events.iter().any(|event| {
                        (event["id"] == *id || event["event_id"] == *id)
                            && event["review_required"] == false
                    })
                })
            {
                "supported-candidate"
            } else {
                "unassessed"
            };
            let overlap = primary_end.min(alternate_end) - primary_start.max(alternate_start);
            let shorter = (primary_end - primary_start).min(alternate_end - alternate_start);
            ensure!(shorter > 0.0, "invalid word span in timing evidence");
            let compatible = overlap >= shorter * 0.25;
            let was_prompt = row["listening_prompt"] == true;
            let now_prompt = other["listening_prompt"] == true;
            let status = if !compatible {
                incompatible += 1;
                "incompatible-occurrence-span"
            } else if was_prompt && now_prompt {
                stable += 1;
                match join_quality {
                    "supported-candidate" => {
                        supported_survivors += 1;
                        if event_clock_unchanged {
                            supported_unchanged_survivors += 1;
                        }
                    }
                    "review-required" => review_survivors += 1,
                    _ => unassessed_survivors += 1,
                }
                "survives"
            } else if was_prompt {
                lost += 1;
                "disappears"
            } else if now_prompt {
                gained += 1;
                "appears"
            } else {
                "neither"
            };
            row["clock_sensitivity"] = json!({
                "alternate_recording_seconds":other["recording_seconds"],
                "alternate_recording_stress_share":other["recording_stress_share"],
                "alternate_signed_share_difference":other["signed_share_difference"],
                "alternate_listening_prompt":now_prompt,
                "primary_word_span_seconds":[primary_start,primary_end],
                "alternate_word_span_seconds":[alternate_start,alternate_end],
                "occurrence_span_compatible":compatible,
                "max_event_boundary_shift_seconds":max_event_boundary_shift,
                "event_clock_unchanged_within_2ms":event_clock_unchanged,
                "alternate_join_statuses":join_statuses,
                "alternate_join_quality":join_quality,
                "prompt_stability":status
            });
        }
        result["alternate_recording_set"] = job["alternate_recording_set"].clone();
        result["clock_sensitivity_summary"] = json!({"survives":stable,"disappears":lost,
            "appears":gained,"incompatible_occurrence_span":incompatible,
            "survives_with_supported_candidate_joins":supported_survivors,
            "survives_with_supported_joins_and_unchanged_clock":supported_unchanged_survivors,
            "survives_with_review_required_joins":review_survivors,
            "survives_with_unassessed_joins":unassessed_survivors});
    }
    Ok(result)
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
        let mut selected_rhythm = rhythm.clone();
        selected_rhythm["sources"][0]["role"] = json!("reference");
        selected_rhythm["sources"][0]["selection_state"] = json!("owner-selected");
        selected_rhythm["sources"][0]["selection_receipt"] =
            cached(&cache, &json!({"synthetic":"selection receipt"}));
        let mut selected_binding = binding.clone();
        selected_binding["selection_state"] = json!("owner-selected");
        let mut selected_job = job.clone();
        selected_job["rhythm_report"] = cached(&cache, &selected_rhythm);
        selected_job["score_binding"] = cached(&cache, &selected_binding);
        let selected = report(&selected_job, &cache, "synthetic").unwrap();
        assert_eq!(selected["score_role"], "reference");
        assert_eq!(selected["score_selection_state"], "owner-selected");
        assert_eq!(selected["compared_word_count"], 1);
        selected_rhythm["sources"][0]
            .as_object_mut()
            .unwrap()
            .remove("selection_receipt");
        selected_job["rhythm_report"] = cached(&cache, &selected_rhythm);
        assert!(report(&selected_job, &cache, "synthetic").is_err());
        selected_rhythm["sources"][0]["selection_state"] = json!("research-reference");
        selected_job["rhythm_report"] = cached(&cache, &selected_rhythm);
        assert!(report(&selected_job, &cache, "synthetic").is_err());
        let alternate_evidence = json!({"events":[{"id":"e1","text":"u","start":0.0,"end":0.5,
            "join_status":"independent-joins-agree","review_required":false},
            {"id":"e2","text":"na","start":0.5,"end":1.0,
            "join_status":"independent-joins-agree","review_required":false}]});
        let mut alternate_set = set.clone();
        alternate_set["timing_evidence"] = cached(&cache, &alternate_evidence);
        alternate_set["words"][0]["syllable_seconds"] = json!([0.5, 0.5]);
        let mut two_clock_job = job.clone();
        two_clock_job["alternate_recording_set"] = cached(&cache, &alternate_set);
        let two_clock = report(&two_clock_job, &cache, "synthetic").unwrap();
        assert_eq!(two_clock["clock_sensitivity_summary"]["disappears"], 1);
        assert_eq!(
            two_clock["comparisons"][0]["clock_sensitivity"]["prompt_stability"],
            "disappears"
        );
        assert_eq!(
            two_clock["comparisons"][0]["clock_sensitivity"]["alternate_recording_stress_share"],
            0.5
        );
        assert_eq!(
            two_clock["comparisons"][0]["clock_sensitivity"]["alternate_join_quality"],
            "supported-candidate"
        );
        let mut disputed_evidence = alternate_evidence;
        disputed_evidence["events"][1]["join_status"] = json!("disputed-join");
        disputed_evidence["events"][1]["review_required"] = json!(true);
        alternate_set["timing_evidence"] = cached(&cache, &disputed_evidence);
        two_clock_job["alternate_recording_set"] = cached(&cache, &alternate_set);
        let disputed = report(&two_clock_job, &cache, "synthetic").unwrap();
        assert_eq!(
            disputed["comparisons"][0]["clock_sensitivity"]["alternate_join_quality"],
            "review-required"
        );
        let survivor_evidence = json!({"events":[{"id":"e1","text":"u","start":0.0,"end":0.8,
            "join_status":"independent-joins-agree","review_required":false},
            {"id":"e2","text":"na","start":0.8,"end":1.0,
            "join_status":"independent-joins-agree","review_required":false}]});
        alternate_set["timing_evidence"] = cached(&cache, &survivor_evidence);
        alternate_set["words"][0]["syllable_seconds"] = json!([0.8, 0.2]);
        two_clock_job["alternate_recording_set"] = cached(&cache, &alternate_set);
        let survivor = report(&two_clock_job, &cache, "synthetic").unwrap();
        assert_eq!(
            survivor["clock_sensitivity_summary"]["survives_with_supported_candidate_joins"],
            1
        );
        assert_eq!(
            survivor["clock_sensitivity_summary"]["survives_with_supported_joins_and_unchanged_clock"],
            1
        );
        assert_eq!(
            survivor["comparisons"][0]["clock_sensitivity"]["event_clock_unchanged_within_2ms"],
            true
        );
        alternate_set["words"][0]["syllable_seconds"] = json!([0.5, 0.5]);
        let moved_evidence = json!({"events":[{"id":"e1","text":"u","start":4.0,"end":4.5},
            {"id":"e2","text":"na","start":4.5,"end":5.0}]});
        alternate_set["timing_evidence"] = cached(&cache, &moved_evidence);
        two_clock_job["alternate_recording_set"] = cached(&cache, &alternate_set);
        let moved = report(&two_clock_job, &cache, "synthetic").unwrap();
        assert_eq!(
            moved["clock_sensitivity_summary"]["incompatible_occurrence_span"],
            1
        );
        assert_eq!(
            moved["comparisons"][0]["clock_sensitivity"]["prompt_stability"],
            "incompatible-occurrence-span"
        );
        alternate_set["words"][0]["event_ids"] = json!(["e2", "e1"]);
        two_clock_job["alternate_recording_set"] = cached(&cache, &alternate_set);
        assert!(report(&two_clock_job, &cache, "synthetic").is_err());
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
