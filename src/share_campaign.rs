//! Cache-bound score-share campaign summary; no score edits or selection.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

pub(crate) fn report(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        matches!(
            field(job, "schema")?,
            "perform.score-share-campaign-job.v1" | "perform.score-share-campaign-job.v2"
        ),
        "wrong campaign schema"
    );
    ensure!(!field(job, "campaign_id")?.is_empty(), "empty campaign ID");
    let inventory = read_json(&asset_path(cache, &job["source_inventory"])?)?;
    let inventory_rows = inventory["rows"]
        .as_array()
        .context("inventory rows missing")?;
    let entries = job["entries"]
        .as_array()
        .context("campaign entries missing")?;
    let expected = job["expected_song_count"]
        .as_u64()
        .context("expected song count missing")?;
    ensure!(
        expected > 0 && entries.len() as u64 == expected,
        "campaign coverage differs"
    );
    ensure!(
        inventory_rows.len() == entries.len(),
        "inventory coverage differs"
    );
    let mut ids = HashSet::new();
    let mut songs = Vec::new();
    let mut numeric_prompts = Vec::new();
    let mut prompt_evidence_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut common: BTreeMap<(String, usize, usize), HashMap<String, Vec<f64>>> = BTreeMap::new();
    let (mut numerical, mut events, mut words, mut prompts) = (0_u64, 0_u64, 0_u64, 0_u64);
    for entry in entries {
        let song_id = field(entry, "song_id")?;
        ensure!(
            !song_id.is_empty() && ids.insert(song_id.to_owned()),
            "empty or duplicate song ID"
        );
        let audio = &entry["source_audio"];
        asset_path(cache, audio)?;
        let selected = inventory_rows
            .iter()
            .filter(|row| row["song_slug"] == song_id)
            .collect::<Vec<_>>();
        ensure!(
            selected.len() == 1 && selected[0]["selected_source_sha256"] == audio["sha256"],
            "source differs from selected inventory"
        );
        let state = field(entry, "state")?;
        if state == "needs-human-review" {
            let evidence = read_json(&asset_path(cache, &entry["evidence"])?)?;
            ensure!(
                evidence["song"] == entry["song"] && !field(&evidence, "status")?.is_empty(),
                "human-review evidence differs"
            );
            ensure!(
                !field(entry, "reason")?.trim().is_empty(),
                "missing review reason"
            );
            songs.push(json!({"song_id":song_id,"song":entry["song"],"state":state,
                "source_audio":audio,"evidence":entry["evidence"],"evidence_status":evidence["status"],
                "reason":entry["reason"]}));
            continue;
        }
        ensure!(state == "numerical", "unsupported campaign state");
        let form_resolution = if let Some(form) = entry.get("form_resolution") {
            ensure!(
                field(job, "schema")? == "perform.score-share-campaign-job.v2",
                "form resolution requires campaign v2"
            );
            let decision = read_json(&asset_path(cache, &form["decision"])?)?;
            let line = form["line"].as_u64().context("form line missing")?;
            let occurrences = form["total_occurrences"]
                .as_u64()
                .context("form occurrence count missing")?;
            ensure!(
                line > 0
                    && occurrences > 1
                    && decision["selected_original"]["sha256"] == audio["sha256"]
                    && decision["line"] == line
                    && decision["human_confirmed_total_occurrences"] == occurrences
                    && decision["supersedes_prior_count_for_line_only"] == true,
                "form decision differs from selected source or occurrence count"
            );
            Some(json!({"decision":form["decision"],"line":line,
                "total_occurrences":occurrences}))
        } else {
            None
        };
        numerical += 1;
        let share_job_path = asset_path(cache, &entry["share_job"])?;
        let share_job = read_json(&share_job_path)?;
        let share = read_json(&asset_path(cache, &entry["report"])?)?;
        ensure!(
            field(&share_job, "schema")? == "perform.score-recording-share-job.v1"
                && field(&share, "schema")? == "perform.score-recording-share-report.v1",
            "wrong share schema"
        );
        ensure!(
            share["job_sha256"] == digest(&share_job_path)?
                && field(&share_job, "source_id")? == song_id,
            "share job identity differs"
        );
        ensure!(
            share["source_audio"] == *audio
                && share["score_binding"] == share_job["score_binding"]
                && share["recording_set"] == share_job["recording_set"]
                && share["rhythm_report"] == share_job["rhythm_report"],
            "share input binding differs"
        );
        let binding = read_json(&asset_path(cache, &share["score_binding"])?)?;
        ensure!(
            field(&binding, "schema")? == "perform.score-source-binding.v1"
                && binding["song"] == share["song"]
                && binding["score"] == share["score"]
                && binding["source_audio"] == share["source_audio"]
                && binding["selection_state"] == share["score_selection_state"],
            "score binding differs"
        );
        for reference in [
            &binding["score"],
            &binding["source_package"],
            &share["recording_set"],
            &share["rhythm_report"],
        ] {
            asset_path(cache, reference)?;
        }
        if !share["alternate_recording_set"].is_null() {
            ensure!(
                share["alternate_recording_set"] == share_job["alternate_recording_set"],
                "alternate clock differs"
            );
            asset_path(cache, &share["alternate_recording_set"])?;
        }
        let rows = share["comparisons"]
            .as_array()
            .context("share comparisons missing")?;
        let word_count = share["compared_word_count"]
            .as_u64()
            .context("word count missing")?;
        let event_count = share["lyric_event_count"]
            .as_u64()
            .context("event count missing")?;
        let prompt_count = share["listening_prompt_count"]
            .as_u64()
            .context("prompt count missing")?;
        ensure!(rows.len() as u64 == word_count, "word count differs");
        let mut observed = 0_u64;
        for row in rows {
            let word_id = field(row, "word_id")?;
            let lexical = field(row, "lexical_key")?.to_lowercase();
            let event_ids = row["event_ids"].as_array().context("word events missing")?;
            let stress = row["stress_index"]
                .as_u64()
                .context("stress index missing")? as usize;
            let share_value = row["recording_stress_share"]
                .as_f64()
                .context("recording share missing")?;
            let difference = row["absolute_share_difference"]
                .as_f64()
                .context("difference missing")?;
            ensure!(
                !word_id.is_empty()
                    && !lexical.is_empty()
                    && event_ids.len() >= 2
                    && stress < event_ids.len()
                    && share_value.is_finite()
                    && (0.0..=1.0).contains(&share_value)
                    && difference.is_finite()
                    && (0.0..=1.0).contains(&difference),
                "invalid word share"
            );
            common
                .entry((lexical, event_ids.len(), stress))
                .or_default()
                .entry(song_id.to_owned())
                .or_default()
                .push(share_value);
            if row["listening_prompt"]
                .as_bool()
                .context("prompt flag missing")?
            {
                observed += 1;
                let sensitivity = row
                    .get("clock_sensitivity")
                    .filter(|value| !value.is_null());
                let evidence_class = if let Some(value) = sensitivity {
                    format!(
                        "{}:{}",
                        field(value, "prompt_stability")?,
                        field(value, "alternate_join_quality")?
                    )
                } else {
                    "no-second-clock".to_owned()
                };
                *prompt_evidence_counts
                    .entry(evidence_class.clone())
                    .or_default() += 1;
                numeric_prompts.push(json!({"song_id":song_id,"word_id":word_id,
                    "lexical_key":row["lexical_key"],"absolute_share_difference":difference,
                    "score_locations":row.get("score_locations"),
                    "prompt_evidence_class":evidence_class,
                    "recording_timing_method":share["recording_timing_method"],
                    "clock_sensitivity":row.get("clock_sensitivity")}));
            }
        }
        ensure!(observed == prompt_count, "prompt count differs");
        events += event_count;
        words += word_count;
        prompts += prompt_count;
        songs.push(json!({"song_id":song_id,"song":share["song"],"state":state,
            "source_audio":audio,"score":share["score"],"score_selection_state":share["score_selection_state"],
            "recording_timing_method":share["recording_timing_method"],
            "lyric_event_count":event_count,"compared_words":word_count,"listening_prompts":prompt_count,
            "clock_sensitivity_summary":share.get("clock_sensitivity_summary"),
            "report":entry["report"],"review_note":entry.get("review_note"),
            "form_resolution":form_resolution}));
    }
    let mut common_words = Vec::new();
    for ((lexical, syllables, stress), by_song) in common {
        if by_song.len() < 2 {
            continue;
        }
        let mut per_song = by_song
            .into_iter()
            .map(|(song_id, values)| {
                json!({"song_id":song_id,"occurrences":values.len(),
                "median_recording_stress_share":median(values)})
            })
            .collect::<Vec<_>>();
        per_song.sort_by(|a, b| a["song_id"].as_str().cmp(&b["song_id"].as_str()));
        let across = median(
            per_song
                .iter()
                .map(|v| v["median_recording_stress_share"].as_f64().unwrap())
                .collect(),
        );
        common_words.push(json!({"lexical_key":lexical,"syllable_count":syllables,
            "stress_index":stress,"song_count":per_song.len(),
            "cross_song_median_recording_stress_share":across,"songs":per_song}));
    }
    common_words.sort_by(|a, b| {
        b["song_count"]
            .as_u64()
            .cmp(&a["song_count"].as_u64())
            .then_with(|| a["lexical_key"].as_str().cmp(&b["lexical_key"].as_str()))
    });
    numeric_prompts.sort_by(|a, b| {
        b["absolute_share_difference"]
            .as_f64()
            .unwrap()
            .total_cmp(&a["absolute_share_difference"].as_f64().unwrap())
    });
    numeric_prompts.truncate(40);
    Ok(
        json!({"schema":"perform.score-share-campaign-report.v1","job_sha256":job_sha,
        "campaign_id":job["campaign_id"],"source_inventory":job["source_inventory"],
        "expected_song_count":expected,"numerically_compared_song_count":numerical,
        "needs_human_review_song_count":expected-numerical,"total_lyric_events":events,
        "total_compared_words":words,"total_listening_prompts":prompts,
        "prompt_evidence_counts":prompt_evidence_counts,
        "songs":songs,"common_words":common_words,"top_numeric_prompts":numeric_prompts,
        "claim_boundary":"Cache-bound numerical inventory. Word shares mix timing methods and candidate joins. Cross-song medians and prompt ranks are listening leads, not score corrections or approvals."}),
    )
}

pub fn summarize_score_share_campaign(args: &[String]) -> Result<()> {
    ensure!(args.len() == 4, "expected JOB CACHE OUTPUT");
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "refuse to overwrite campaign report");
    let job_sha = digest(job_path)?;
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
    fn verifies_coverage_source_and_report_job() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-campaign-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let audio = cached(&cache, &json!({"synthetic":"audio"}));
        let audio_b = cached(&cache, &json!({"synthetic":"audio b"}));
        let score = cached(&cache, &json!({"synthetic":"score"}));
        let set = cached(&cache, &json!({"synthetic":"set"}));
        let rhythm = cached(&cache, &json!({"synthetic":"rhythm"}));
        let binding = cached(
            &cache,
            &json!({"schema":"perform.score-source-binding.v1",
            "song":"A","score":score,"source_audio":audio,"selection_state":"unselected-draft",
            "source_package":cached(&cache,&json!({"synthetic":"package"}))}),
        );
        let share_job = json!({"schema":"perform.score-recording-share-job.v1","source_id":"a",
            "recording_set":set,"rhythm_report":rhythm,"score_binding":binding});
        let share_ref = cached(&cache, &share_job);
        let share = cached(
            &cache,
            &json!({"schema":"perform.score-recording-share-report.v1",
            "job_sha256":share_ref["sha256"],"song":"A","source_audio":audio,"score":score,
            "score_binding":binding,"score_selection_state":"unselected-draft",
            "recording_set":set,"rhythm_report":rhythm,"recording_timing_method":"vocal-phone-clock",
            "lyric_event_count":2,"compared_word_count":1,"listening_prompt_count":1,
            "comparisons":[{"word_id":"w1","lexical_key":"una","event_ids":["e1","e2"],
                "stress_index":0,"recording_stress_share":0.8,"absolute_share_difference":0.3,
                "listening_prompt":true}]}),
        );
        let mut job = json!({"schema":"perform.score-share-campaign-job.v1","campaign_id":"demo",
            "source_inventory":cached(&cache,&json!({"rows":[
                {"song_slug":"a","selected_source_sha256":audio["sha256"]},
                {"song_slug":"b","selected_source_sha256":audio_b["sha256"]}]})),
            "expected_song_count":2,"entries":[
                {"song_id":"a","state":"numerical","source_audio":audio,
                 "share_job":share_ref,"report":share},
                {"song_id":"b","song":"B","state":"needs-human-review",
                 "source_audio":audio_b,
                 "evidence":cached(&cache,&json!({"song":"B","status":"unresolved"})),
                 "reason":"repeat disputed"}]});
        let result = report(&job, &cache, "campaign").unwrap();
        assert_eq!(result["numerically_compared_song_count"], 1);
        assert_eq!(result["needs_human_review_song_count"], 1);
        assert_eq!(result["total_listening_prompts"], 1);
        let decision = cached(
            &cache,
            &json!({"selected_original":audio,
            "line":6,"human_confirmed_total_occurrences":2,
            "supersedes_prior_count_for_line_only":true}),
        );
        job["schema"] = json!("perform.score-share-campaign-job.v2");
        job["entries"][0]["form_resolution"] = json!({"decision":decision,
            "line":6,"total_occurrences":2});
        let resolved = report(&job, &cache, "resolved").unwrap();
        assert_eq!(
            resolved["songs"][0]["form_resolution"]["total_occurrences"],
            2
        );
        job["entries"][0]["form_resolution"]["total_occurrences"] = json!(3);
        assert!(report(&job, &cache, "wrong-count").is_err());
        job["entries"][0]["form_resolution"]["total_occurrences"] = json!(2);
        let wrong_source = cached(
            &cache,
            &json!({"selected_original":audio_b,
            "line":6,"human_confirmed_total_occurrences":2,
            "supersedes_prior_count_for_line_only":true}),
        );
        job["entries"][0]["form_resolution"]["decision"] = wrong_source;
        assert!(report(&job, &cache, "wrong-decision-source").is_err());
        job["entries"][0]["form_resolution"]["decision"] = decision;
        job["entries"][0]["source_audio"] = cached(&cache, &json!({"different":"audio"}));
        assert!(report(&job, &cache, "campaign").is_err());
        job["entries"][0]["source_audio"] = audio;
        job["entries"][1]["song_id"] = json!("a");
        assert!(report(&job, &cache, "campaign").is_err());
    }
}
