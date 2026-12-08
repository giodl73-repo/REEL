//! Join cross-song score-reference leads to current source-bound score comparisons.

use crate::{asset_path, cache_output, digest, field, read_json, share_campaign};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

fn crosscheck(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.reference-campaign-crosscheck-job.v1",
        "wrong crosscheck schema"
    );
    let campaign_path = asset_path(cache, &job["campaign_job"])?;
    let campaign_job = read_json(&campaign_path)?;
    let campaign = share_campaign::report(&campaign_job, cache, &digest(&campaign_path)?)?;
    let numeric = campaign_job["entries"]
        .as_array()
        .context("campaign entries missing")?
        .iter()
        .filter(|entry| entry["state"] == "numerical")
        .collect::<Vec<_>>();
    let external = job["external_entries"]
        .as_array()
        .context("external entries missing")?;
    ensure!(
        numeric.len() == external.len(),
        "external coverage differs from numerical campaign"
    );
    let by_id = numeric
        .iter()
        .map(|entry| (field(entry, "song_id").unwrap().to_owned(), *entry))
        .collect::<HashMap<_, _>>();
    let unresolved_ids = campaign_job["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["state"] == "needs-human-review")
        .map(|entry| field(entry, "song_id").unwrap().to_owned())
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut joined = Vec::new();
    let mut songs = Vec::new();
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for ext in external {
        let id = field(ext, "song_id")?;
        ensure!(seen.insert(id.to_owned()), "duplicate external song");
        let selected = by_id
            .get(id)
            .context("external song absent from numerical campaign")?;
        let share = read_json(&asset_path(cache, &selected["report"])?)?;
        let ext_job_path = asset_path(cache, &ext["job"])?;
        let ext_job = read_json(&ext_job_path)?;
        let ext_report = read_json(&asset_path(cache, &ext["report"])?)?;
        ensure!(
            field(&ext_job, "schema")? == "perform.word-clock-comparison-job.v1"
                && field(&ext_report, "schema")? == "perform.word-clock-comparison-report.v1",
            "wrong external schema"
        );
        ensure!(
            ext_report["job_sha256"] == digest(&ext_job_path)?,
            "external report job differs"
        );
        let sources = ext_job["sources"]
            .as_array()
            .context("external sources missing")?;
        let targets = sources
            .iter()
            .filter(|source| source["role"] == "target")
            .collect::<Vec<_>>();
        ensure!(
            targets.len() == 1 && targets[0]["id"] == id,
            "external target differs"
        );
        let mut source_ids_by_title = HashMap::new();
        for source in sources {
            let set = read_json(&asset_path(cache, &source["set"])?)?;
            let title = field(&set, "song")?.to_owned();
            let source_id = field(source, "id")?.to_owned();
            ensure!(
                source_ids_by_title.insert(title, source_id).is_none(),
                "duplicate reference title"
            );
        }
        let target = read_json(&asset_path(cache, &targets[0]["set"])?)?;
        ensure!(
            target["source_audio"] == selected["source_audio"]
                && ext_report["target_source_audio"] == selected["source_audio"]
                && ext_report["target_song"] == target["song"]
                && ext_report["target_timing_method"] == target["timing_method"],
            "external target source or clock identity differs"
        );
        let rows = ext_report["comparisons"]
            .as_array()
            .context("external comparisons missing")?;
        ensure!(
            rows.len() as u64
                == ext_report["comparison_count"]
                    .as_u64()
                    .context("external count missing")?,
            "external comparison count differs"
        );
        let observed = rows
            .iter()
            .filter(|row| row["review_prompt"] == true)
            .count() as u64;
        ensure!(
            observed
                == ext_report["review_prompt_count"]
                    .as_u64()
                    .context("external prompt count missing")?,
            "external prompt count differs"
        );
        let share_rows = share["comparisons"]
            .as_array()
            .context("score comparisons missing")?;
        let mut score_by_id = HashMap::new();
        for row in share_rows {
            let word_id = field(row, "word_id")?;
            ensure!(
                score_by_id.insert(word_id.to_owned(), row).is_none(),
                "duplicate score word ID"
            );
        }
        let mut song_counts: BTreeMap<String, u64> = BTreeMap::new();
        for row in rows {
            let word_id = field(row, "target_word_id")?;
            let score = score_by_id
                .get(word_id)
                .context("external word ID absent from score report")?;
            ensure!(
                field(row, "lexical_key")?.to_lowercase()
                    == field(score, "lexical_key")?.to_lowercase()
                    && row["syllable_count"]
                        == score["event_ids"]
                            .as_array()
                            .context("score events missing")?
                            .len()
                    && row["stress_index"] == score["stress_index"],
                "external word identity differs"
            );
            let external_share = row["target_stress_share"]
                .as_f64()
                .context("external target share missing")?;
            let recording_share = score["recording_stress_share"]
                .as_f64()
                .context("score recording share missing")?;
            ensure!(
                external_share.is_finite()
                    && recording_share.is_finite()
                    && (0.0..=1.0).contains(&external_share)
                    && (0.0..=1.0).contains(&recording_share),
                "invalid target share"
            );
            let delta = (external_share - recording_share).abs();
            let class = if delta <= 0.002 {
                "same-target-share"
            } else {
                "different-target-clock"
            };
            *counts.entry(class.to_owned()).or_default() += 1;
            *song_counts.entry(class.to_owned()).or_default() += 1;
            let external_prompt = row["review_prompt"]
                .as_bool()
                .context("external prompt missing")?;
            let score_prompt = score["listening_prompt"]
                .as_bool()
                .context("score prompt missing")?;
            if external_prompt {
                *counts
                    .entry(format!("{class}:external-prompt"))
                    .or_default() += 1;
            }
            if score_prompt {
                *counts.entry(format!("{class}:score-prompt")).or_default() += 1;
            }
            if external_prompt && score_prompt {
                *counts.entry(format!("{class}:joint-prompt")).or_default() += 1;
            }
            let methods = row["reference_methods"]
                .as_object()
                .context("reference methods missing")?;
            let mut reference_source_ids = BTreeMap::new();
            let mut public_reference_count = 0_u64;
            let mut includes_unresolved_reference = false;
            for (title, method) in methods {
                let source_id = source_ids_by_title
                    .get(title)
                    .context("reference title absent from job")?;
                ensure!(source_id != id, "target used as its own reference");
                if method == "research-notation-beat-clock" {
                    public_reference_count += 1;
                }
                if unresolved_ids.contains(source_id) {
                    includes_unresolved_reference = true;
                }
                reference_source_ids.insert(title, source_id);
            }
            joined.push(
                json!({"song_id":id,"word_id":word_id,"lexical_key":row["lexical_key"],
                "clock_class":class,"target_share_delta":delta,
                "external_target_share":external_share,"score_recording_share":recording_share,
                "score_notation_share":score["score_stress_share"],
                "external_reference_median_share":row["reference_median_stress_share"],
                "external_reference_methods":row["reference_methods"],
                "reference_source_ids":reference_source_ids,
                "public_notation_reference_count":public_reference_count,
                "includes_unresolved_form_reference":includes_unresolved_reference,
                "external_prompt":external_prompt,"score_prompt":score_prompt,
                "score_locations":score["score_locations"],
                "score_clock_sensitivity":score.get("clock_sensitivity")}),
            );
        }
        songs.push(
            json!({"song_id":id,"external_job":ext["job"],"external_report":ext["report"],
            "comparison_count":rows.len(),"clock_counts":song_counts,
            "target_timing_method":ext_report["target_timing_method"],
            "score_recording_timing_method":share["recording_timing_method"]}),
        );
    }
    ensure!(seen.len() == by_id.len(), "external coverage incomplete");
    joined.sort_by(|a, b| {
        a["song_id"]
            .as_str()
            .cmp(&b["song_id"].as_str())
            .then_with(|| a["word_id"].as_str().cmp(&b["word_id"].as_str()))
    });
    let mut listening_leads = joined
        .iter()
        .filter(|row| {
            row["clock_class"] == "same-target-share"
                && row["external_prompt"] == true
                && row["score_prompt"] == true
        })
        .cloned()
        .collect::<Vec<_>>();
    listening_leads.sort_by(|a, b| {
        let spread = |row: &Value| {
            let score = row["score_notation_share"].as_f64().unwrap();
            let target = row["score_recording_share"].as_f64().unwrap();
            let reference = row["external_reference_median_share"].as_f64().unwrap();
            (target - score).abs().min((target - reference).abs())
        };
        spread(b).total_cmp(&spread(a))
    });
    let public_leads = listening_leads
        .iter()
        .filter(|row| {
            row["public_notation_reference_count"].as_u64().unwrap() > 0
                && row["includes_unresolved_form_reference"] == false
        })
        .cloned()
        .collect::<Vec<_>>();
    Ok(
        json!({"schema":"perform.reference-campaign-crosscheck-report.v1","job_sha256":job_sha,
        "campaign_job":job["campaign_job"],"selected_song_count":campaign["expected_song_count"],
        "numerical_song_count":numeric.len(),"external_word_count":joined.len(),
        "counts":counts,"songs":songs,"joined_words":joined,
        "matching_target_share_joint_listening_leads":listening_leads,
        "public_notation_joint_listening_leads":public_leads,
        "claim_boundary":"Exact source and word identity are checked. Same target share is a clock-consistency check, not independent acoustic confirmation. Public references mix notation and candidate timing; leads require phrase, join, and listening review before any score edit."}),
    )
}

pub fn crosscheck_reference_campaign(args: &[String]) -> Result<()> {
    ensure!(args.len() == 4, "expected JOB CACHE OUTPUT");
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "refuse to overwrite crosscheck report");
    let result = crosscheck(&read_json(job_path)?, cache, &digest(job_path)?)?;
    fs::write(output, serde_json::to_vec_pretty(&result)?)?;
    println!(
        "{}",
        serde_json::to_string(&json!({"report":cache_output(cache,output)?}))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cached(root: &Path, value: &Value) -> Value {
        let bytes = serde_json::to_vec(value).unwrap();
        let sha = format!("{:x}", Sha256::digest(&bytes));
        let path = root.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn joins_only_pinned_source_and_word_identity() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-reference-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let audio = cached(&cache, &json!({"synthetic":"audio"}));
        let audio_b = cached(&cache, &json!({"synthetic":"audio b"}));
        let score = cached(&cache, &json!({"synthetic":"score"}));
        let set = cached(&cache, &json!({"synthetic":"clock"}));
        let rhythm = cached(&cache, &json!({"synthetic":"rhythm"}));
        let package = cached(&cache, &json!({"synthetic":"package"}));
        let binding = cached(
            &cache,
            &json!({"schema":"perform.score-source-binding.v1",
            "song":"A","score":score,"source_audio":audio,"selection_state":"unselected-draft",
            "source_package":package}),
        );
        let share_job = cached(
            &cache,
            &json!({"schema":"perform.score-recording-share-job.v1",
            "source_id":"a","score_binding":binding,"recording_set":set,"rhythm_report":rhythm}),
        );
        let share_report = cached(
            &cache,
            &json!({"schema":"perform.score-recording-share-report.v1",
            "job_sha256":share_job["sha256"],"song":"A","source_audio":audio,"score":score,
            "score_binding":binding,"score_selection_state":"unselected-draft",
            "recording_set":set,"rhythm_report":rhythm,"recording_timing_method":"vocal-phone-clock",
            "lyric_event_count":2,"compared_word_count":1,"listening_prompt_count":1,
            "comparisons":[{"word_id":"w1","lexical_key":"una","event_ids":["e1","e2"],
                "stress_index":0,"recording_stress_share":0.8,"score_stress_share":0.5,
                "absolute_share_difference":0.3,"listening_prompt":true,
                "score_locations":["m1","m2"]}]}),
        );
        let campaign = cached(
            &cache,
            &json!({"schema":"perform.score-share-campaign-job.v1",
            "campaign_id":"synthetic","source_inventory":cached(&cache,&json!({"rows":[
                {"song_slug":"a","selected_source_sha256":audio["sha256"]},
                {"song_slug":"b","selected_source_sha256":audio_b["sha256"]}]})),
            "expected_song_count":2,"entries":[
                {"song_id":"a","state":"numerical","source_audio":audio,
                 "share_job":share_job,"report":share_report},
                {"song_id":"b","song":"B","state":"needs-human-review","source_audio":audio_b,
                 "evidence":cached(&cache,&json!({"song":"B","status":"unresolved"})),"reason":"repeat"}]}),
        );
        let target = cached(
            &cache,
            &json!({"song":"A","source_audio":audio,
            "timing_method":"vocal-phone-clock"}),
        );
        let reference = cached(
            &cache,
            &json!({"song":"Public song","timing_method":"research-notation-beat-clock"}),
        );
        let ext_job = cached(
            &cache,
            &json!({"schema":"perform.word-clock-comparison-job.v1",
            "sources":[{"id":"a","role":"target","set":target},
                       {"id":"public","role":"reference","set":reference}]}),
        );
        let mut ext_report = json!({"schema":"perform.word-clock-comparison-report.v1",
            "job_sha256":ext_job["sha256"],"target_song":"A","target_source_audio":audio,
            "target_timing_method":"vocal-phone-clock","comparison_count":1,"review_prompt_count":1,
            "comparisons":[{"target_word_id":"w1","lexical_key":"una","syllable_count":2,
                "stress_index":0,"target_stress_share":0.8,"reference_median_stress_share":0.4,
                "reference_methods":{"Public song":"research-notation-beat-clock"},"review_prompt":true}]});
        let mut job = json!({"schema":"perform.reference-campaign-crosscheck-job.v1",
            "campaign_job":campaign,"external_entries":[{"song_id":"a","job":ext_job,
            "report":cached(&cache,&ext_report)}]});
        let result = crosscheck(&job, &cache, "synthetic").unwrap();
        assert_eq!(result["counts"]["same-target-share"], 1);
        assert_eq!(
            result["public_notation_joint_listening_leads"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        ext_report["target_source_audio"] = audio_b;
        job["external_entries"][0]["report"] = cached(&cache, &ext_report);
        assert!(crosscheck(&job, &cache, "synthetic").is_err());
    }
}
