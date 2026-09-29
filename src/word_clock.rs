//! Cache-verified cross-song word clocks; review prompts never amend a score.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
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

fn word_durations(word: &Value, method: &str) -> Result<Vec<f64>> {
    let key = if method == "research-notation-beat-clock" {
        "syllable_quarter_beats"
    } else {
        "syllable_seconds"
    };
    word[key]
        .as_array()
        .context("missing word durations")?
        .iter()
        .map(|value| value.as_f64().context("non-numeric word duration"))
        .collect()
}

pub(crate) fn clock_set(source: &Value, cache: &Path) -> Result<Value> {
    let path = asset_path(cache, &source["set"]).context("verify word clock set")?;
    let mut set = read_json(&path)?;
    ensure!(
        field(&set, "schema")? == "perform.word-clock-set.v1",
        "wrong word clock set schema"
    );
    let song = field(&set, "song")?;
    ensure!(!song.trim().is_empty(), "empty song name");
    let method = field(&set, "timing_method")?;
    ensure!(
        matches!(
            method,
            "candidate-score-clock"
                | "vocal-phone-clock"
                | "recording-alignment-clock"
                | "selected-notation-clock"
                | "research-notation-beat-clock"
        ),
        "unsupported timing method"
    );
    if let Some(status) = set["word_identity_status"].as_str() {
        ensure!(
            matches!(status, "reviewed" | "candidate" | "unspecified"),
            "invalid word identity status"
        );
    }
    if method == "research-notation-beat-clock" {
        ensure!(
            set["source_audio"].is_null(),
            "research score has no source recording"
        );
    } else {
        asset_path(cache, &set["source_audio"]).context("verify source audio")?;
    }
    let evidence_path =
        asset_path(cache, &set["timing_evidence"]).context("verify timing evidence")?;
    let evidence = read_json(&evidence_path)?;
    let events = evidence["events"]
        .as_array()
        .context("timing evidence has no events")?;
    let mut event_clocks = HashMap::new();
    for event in events {
        let id = event["id"]
            .as_str()
            .or_else(|| event["event_id"].as_str())
            .context("timing event has no id")?;
        let start = event["start"]
            .as_f64()
            .context("timing event has no start")?;
        let end = event["end"].as_f64().context("timing event has no end")?;
        ensure!(
            start.is_finite() && end.is_finite() && start >= 0.0 && end > start,
            "invalid timing event clock"
        );
        ensure!(
            event_clocks.insert(id.to_owned(), (start, end)).is_none(),
            "duplicate timing event id"
        );
    }
    let mut notation_positions = HashMap::new();
    if matches!(
        method,
        "selected-notation-clock" | "research-notation-beat-clock"
    ) {
        let binding = &set["notation_binding"];
        let report_path =
            asset_path(cache, &binding["analysis_report"]).context("verify notation analysis")?;
        let analysis = read_json(&report_path)?;
        ensure!(
            field(&analysis, "schema")? == "perform.rhythm-corpus-report.v1",
            "wrong notation analysis schema"
        );
        let source_id = field(binding, "source_id")?;
        let matches = analysis["sources"]
            .as_array()
            .context("notation analysis has no sources")?
            .iter()
            .filter(|entry| entry["id"] == source_id)
            .collect::<Vec<_>>();
        ensure!(matches.len() == 1, "notation source missing or duplicated");
        let selected = matches[0];
        ensure!(
            binding["lyric_verse"] == selected["lyric_verse"],
            "notation binding lyric verse differs from score analysis"
        );
        let expected_state = if method == "selected-notation-clock" {
            "owner-selected"
        } else {
            "research-reference"
        };
        ensure!(
            field(selected, "selection_state")? == expected_state,
            "notation selection state differs from clock method"
        );
        asset_path(cache, &selected["score"]).context("verify notation score")?;
        ensure!(
            evidence["source_score"] == selected["score"],
            "notation evidence differs from score"
        );
        let qpm = if method == "selected-notation-clock" {
            asset_path(cache, &selected["selection_receipt"])
                .context("verify selected notation receipt")?;
            ensure!(
                evidence["selection_receipt"] == selected["selection_receipt"],
                "notation evidence differs from selected receipt"
            );
            let tempo = selected["quarter_qpm"]
                .as_f64()
                .context("selected notation has no tempo")?;
            ensure!(
                tempo.is_finite() && tempo > 0.0,
                "invalid selected notation tempo"
            );
            Some(tempo)
        } else {
            let record_path = asset_path(cache, &selected["source_record"])
                .context("verify research source record")?;
            let record = read_json(&record_path)?;
            ensure!(
                field(&record, "schema")? == "perform.external-score-source.v1"
                    && field(&record, "license")? == "CC0-1.0"
                    && field(&record, "processing_scope")? == "local-score-analysis"
                    && field(&record, "score_sha256")? == field(&selected["score"], "sha256")?
                    && field(&record, "title")? == song,
                "research score rights, title, or hash differ"
            );
            ensure!(
                field(&record, "source_url")?.starts_with("https://"),
                "research source URL must use HTTPS"
            );
            asset_path(cache, &record["rights_evidence"])
                .context("verify research rights evidence")?;
            ensure!(
                evidence["source_record"] == selected["source_record"]
                    && evidence["clock_unit"] == "quarter-beats",
                "research notation evidence differs from source record or beat unit"
            );
            None
        };
        let rows = selected["syllable_rows"]
            .as_array()
            .context("selected notation has no lyric rows")?;
        ensure!(
            rows.len() == events.len(),
            "notation-derived event coverage differs"
        );
        for (position, (event, row)) in events.iter().zip(rows).enumerate() {
            let location = field(row, "location")?;
            ensure!(
                field(event, "source_location")? == location && field(event, "id")? == location,
                "notation event identity or order differs from selected score analysis"
            );
            let duration = event["end"].as_f64().unwrap() - event["start"].as_f64().unwrap();
            let quarters = row["span_quarter_beats"]
                .as_f64()
                .context("notation row has no span duration")?;
            let expected = qpm.map_or(quarters, |tempo| quarters * 60.0 / tempo);
            ensure!(
                (duration - expected).abs() <= 0.0011,
                "notation event duration differs from score analysis"
            );
            ensure!(
                field(event, "text")? == field(row, "lyric")?,
                "notation event lyric differs from selected score analysis"
            );
            ensure!(
                notation_positions
                    .insert(location.to_owned(), position)
                    .is_none(),
                "duplicate notation location"
            );
        }
    } else {
        ensure!(
            set["notation_binding"].is_null(),
            "notation binding applies only to notation clocks"
        );
    }
    let words = set["words"]
        .as_array()
        .context("word clock set has no words")?;
    ensure!(!words.is_empty(), "empty word clock set");
    let mut word_ids = HashSet::new();
    let mut used_events = HashSet::new();
    let mut verified_word_spans = serde_json::Map::new();
    for word in words {
        let id = field(word, "id")?;
        ensure!(
            !id.is_empty() && word_ids.insert(id),
            "duplicate or empty word id"
        );
        let lexical = field(word, "lexical_key")?;
        ensure!(
            !lexical.is_empty() && lexical.chars().all(char::is_alphabetic),
            "invalid lexical key"
        );
        let count = word["syllable_count"]
            .as_u64()
            .context("missing syllable count")? as usize;
        let stress = word["stress_index"]
            .as_u64()
            .context("missing stress index")? as usize;
        ensure!(
            (2..=3).contains(&count) && stress < count,
            "invalid syllable count or stress index"
        );
        let ids = word["event_ids"]
            .as_array()
            .context("missing word event IDs")?;
        let duration_key = if method == "research-notation-beat-clock" {
            ensure!(
                word["syllable_seconds"].is_null(),
                "research beat word cannot claim seconds"
            );
            "syllable_quarter_beats"
        } else {
            ensure!(
                word["syllable_quarter_beats"].is_null(),
                "non-beat word cannot claim beat durations"
            );
            "syllable_seconds"
        };
        let seconds = word[duration_key]
            .as_array()
            .context("missing syllable durations")?;
        ensure!(
            ids.len() == count && seconds.len() == count,
            "word syllable coverage differs"
        );
        let mut previous_end = 0.0_f64;
        let mut previous_position = None;
        for (index, (id, duration)) in ids.iter().zip(seconds).enumerate() {
            let id = id.as_str().context("non-string word event id")?;
            if matches!(
                method,
                "selected-notation-clock" | "research-notation-beat-clock"
            ) {
                let position = *notation_positions
                    .get(id)
                    .context("word event absent from notation")?;
                if let Some(previous) = previous_position {
                    ensure!(
                        position == previous + 1,
                        "notation word skips a lyric event"
                    );
                }
                previous_position = Some(position);
            }
            ensure!(
                used_events.insert(id),
                "timing event reused by multiple words"
            );
            let (start, end) = event_clocks
                .get(id)
                .context("word event absent from timing evidence")?;
            let duration = duration.as_f64().context("non-numeric syllable duration")?;
            ensure!(
                duration.is_finite()
                    && duration > 0.0
                    && (duration - (end - start)).abs() <= 0.0011,
                "word syllable duration differs from timing evidence"
            );
            if index > 0 {
                ensure!(*start + 0.001 >= previous_end, "word events run backward");
            }
            previous_end = *end;
        }
        let first_id = ids[0].as_str().unwrap();
        let last_id = ids[count - 1].as_str().unwrap();
        let start = event_clocks[first_id].0;
        let end = event_clocks[last_id].1;
        ensure!(end > start, "word clock span is empty");
        verified_word_spans.insert(id.to_owned(), json!({"start":start,"end":end}));
    }
    if let Some(excluded) = set["excluded_event_ids"].as_array() {
        let mut seen = HashSet::new();
        for id in excluded {
            let id = id.as_str().context("non-string excluded event id")?;
            ensure!(seen.insert(id), "duplicate excluded event id");
            ensure!(
                event_clocks.contains_key(id),
                "excluded event absent from timing evidence"
            );
            ensure!(
                !used_events.contains(id),
                "excluded event also used by a word"
            );
        }
    }
    set["verified_word_spans"] = Value::Object(verified_word_spans);
    Ok(set)
}

pub(crate) fn report(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.word-clock-comparison-job.v1",
        "wrong job schema"
    );
    let sources = job["sources"].as_array().context("missing sources")?;
    ensure!(
        sources.len() >= 3,
        "need target and at least two reference songs"
    );
    let minimum = job["minimum_reference_songs"]
        .as_u64()
        .context("missing minimum reference songs")? as usize;
    let threshold = job["review_share_difference"]
        .as_f64()
        .context("missing review threshold")?;
    ensure!(
        minimum >= 2 && threshold.is_finite() && threshold > 0.0 && threshold < 1.0,
        "invalid comparison settings"
    );
    let mut target: Option<Value> = None;
    let mut references = Vec::new();
    let mut songs = HashSet::new();
    let mut ids = HashSet::new();
    for source in sources {
        let id = field(source, "id")?;
        ensure!(ids.insert(id), "duplicate source id");
        let set = clock_set(source, cache)?;
        let song = field(&set, "song")?;
        ensure!(
            songs.insert(song.to_owned()),
            "duplicate song in word clock comparison"
        );
        match field(source, "role")? {
            "target" => {
                ensure!(target.replace(set).is_none(), "more than one target");
            }
            "reference" => references.push(set),
            _ => anyhow::bail!("invalid word clock role"),
        }
    }
    let target = target.context("missing target")?;
    ensure!(references.len() >= minimum, "too few reference songs");
    let mut index: HashMap<(String, usize, usize), HashMap<String, Vec<Value>>> = HashMap::new();
    let mut reference_methods = HashMap::new();
    for set in &references {
        let song = field(set, "song")?.to_owned();
        let method = field(set, "timing_method")?;
        reference_methods.insert(song.clone(), method.to_owned());
        for word in set["words"].as_array().unwrap() {
            let durations = word_durations(word, method)?;
            let stress = word["stress_index"].as_u64().unwrap() as usize;
            let share = durations[stress] / durations.iter().sum::<f64>();
            index
                .entry((
                    field(word, "lexical_key")?.to_owned(),
                    durations.len(),
                    stress,
                ))
                .or_default()
                .entry(song.clone())
                .or_default()
                .push(json!({"word_id":word["id"],"event_ids":word["event_ids"],
                    "stress_share":share,
                    "start":set["verified_word_spans"][word["id"].as_str().unwrap()]["start"],
                    "end":set["verified_word_spans"][word["id"].as_str().unwrap()]["end"]}));
        }
    }
    let mut rows = Vec::new();
    for word in target["words"].as_array().unwrap() {
        let durations = word_durations(word, field(&target, "timing_method")?)?;
        let stress = word["stress_index"].as_u64().unwrap() as usize;
        let key = (
            field(word, "lexical_key")?.to_owned(),
            durations.len(),
            stress,
        );
        let Some(matches) = index.get(&key) else {
            continue;
        };
        if matches.len() < minimum {
            continue;
        }
        let target_share = durations[stress] / durations.iter().sum::<f64>();
        let per_song = matches
            .iter()
            .map(|(song, values)| {
                (
                    song.clone(),
                    median(
                        values
                            .iter()
                            .map(|value| value["stress_share"].as_f64().unwrap())
                            .collect(),
                    ),
                )
            })
            .collect::<HashMap<_, _>>();
        let baseline = median(per_song.values().copied().collect());
        let difference = target_share - baseline;
        let methods = per_song
            .keys()
            .map(|song| (song.clone(), reference_methods[song].clone()))
            .collect::<HashMap<_, _>>();
        let mixed_methods = methods
            .values()
            .any(|method| method != field(&target, "timing_method").unwrap());
        let same_method_values = per_song
            .iter()
            .filter(|(song, _)| methods[*song] == field(&target, "timing_method").unwrap())
            .map(|(_, value)| *value)
            .collect::<Vec<_>>();
        let same_method_baseline =
            (same_method_values.len() >= minimum).then(|| median(same_method_values.clone()));
        let same_method_difference = same_method_baseline.map(|value| target_share - value);
        let same_method_prompt = same_method_difference.map(|value| value.abs() >= threshold);
        let pooled_prompt = difference.abs() >= threshold;
        let review_support = match (pooled_prompt, same_method_prompt) {
            (true, Some(true))
                if difference.signum() == same_method_difference.unwrap().signum() =>
            {
                "same-method-corroborated"
            }
            (true, Some(true)) => "same-method-direction-conflict",
            (true, Some(false)) => "pooled-only",
            (true, None) => "mixed-context-only",
            (false, Some(true)) => "same-method-only",
            (false, _) => "below-threshold",
        };
        rows.push(
            json!({"target_word_id":word["id"],"target_event_ids":word["event_ids"],
            "target_start":target["verified_word_spans"][word["id"].as_str().unwrap()]["start"],
            "target_end":target["verified_word_spans"][word["id"].as_str().unwrap()]["end"],
            "lexical_key":key.0,
            "syllable_count":durations.len(),"stress_index":stress,
            "target_stress_share":target_share,"reference_song_medians":per_song,
            "reference_occurrences":matches,
            "reference_methods":methods,"reference_song_count":matches.len(),
            "reference_median_stress_share":baseline,"signed_difference":difference,
            "absolute_difference":difference.abs(),"mixed_timing_methods":mixed_methods,
            "same_method_reference_song_count":same_method_values.len(),
            "same_method_reference_median_stress_share":same_method_baseline,
            "same_method_signed_difference":same_method_difference,
            "same_method_review_prompt":same_method_prompt,
            "review_support":review_support,
            "review_prompt":pooled_prompt}),
        );
    }
    rows.sort_by(|a, b| {
        b["absolute_difference"]
            .as_f64()
            .unwrap()
            .total_cmp(&a["absolute_difference"].as_f64().unwrap())
            .then_with(|| {
                a["target_word_id"]
                    .as_str()
                    .cmp(&b["target_word_id"].as_str())
            })
    });
    let prompts = rows
        .iter()
        .filter(|row| row["review_prompt"] == true)
        .count();
    let same_method_prompts = rows
        .iter()
        .filter(|row| row["same_method_review_prompt"] == true)
        .count();
    let mixed_context_only = rows
        .iter()
        .filter(|row| row["review_support"] == "mixed-context-only")
        .count();
    let pooled_only = rows
        .iter()
        .filter(|row| row["review_support"] == "pooled-only")
        .count();
    Ok(
        json!({"schema":"perform.word-clock-comparison-report.v1","job_sha256":job_sha,
        "selection_state":"read-only-review-evidence",
        "target_song":target["song"],"target_source_audio":target["source_audio"],
        "target_timing_method":target["timing_method"],
        "target_word_identity_status":target["word_identity_status"].as_str().unwrap_or("unspecified"),
        "target_excluded_event_count":target["excluded_event_ids"].as_array().map_or(0,Vec::len),
        "target_notation_binding":target["notation_binding"],
        "reference_songs":references.iter().map(|set|json!({"song":set["song"],
            "timing_method":set["timing_method"],"source_audio":set["source_audio"],
            "timing_evidence":set["timing_evidence"],
            "notation_binding":set["notation_binding"],
            "word_identity_status":set["word_identity_status"].as_str().unwrap_or("unspecified"),
            "excluded_event_count":set["excluded_event_ids"].as_array().map_or(0,Vec::len)})).collect::<Vec<_>>(),
        "minimum_reference_songs":minimum,"review_share_difference":threshold,
        "comparison_count":rows.len(),"review_prompt_count":prompts,
        "same_method_review_prompt_count":same_method_prompts,
        "mixed_context_only_prompt_count":mixed_context_only,
        "pooled_only_prompt_count":pooled_only,"comparisons":rows,
        "limits":["Syllable shares are review features; mixed timing methods are labeled, not equivalent.",
            "Word spelling, performed stress, score correctness and musical style require human review.",
            "No notes, lyrics, singer roles, source recordings or releases are changed."]}),
    )
}

pub fn compare_word_clocks(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform compare-word-clocks JOB CACHE OUTPUT"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "output already exists");
    let result = report(&read_json(job_path)?, cache, &digest(job_path)?)?;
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

    fn fixture(cache: &Path, bytes: &[u8]) -> Value {
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = cache.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    fn word_set(cache: &Path, song: &str, method: &str, durations: [f64; 2]) -> Value {
        let audio = fixture(cache, format!("synthetic audio {song}").as_bytes());
        let evidence = json!({"events":[{"id":"a","start":0.0,"end":durations[0]},
            {"id":"b","start":durations[0],"end":durations.iter().sum::<f64>()}]});
        let timing = fixture(cache, &serde_json::to_vec(&evidence).unwrap());
        let set = json!({"schema":"perform.word-clock-set.v1","song":song,
            "timing_method":method,"source_audio":audio,"timing_evidence":timing,
            "words":[{"id":"w1","lexical_key":"oro","syllable_count":2,"stress_index":0,
                "syllable_seconds":durations,"event_ids":["a","b"]}]});
        fixture(cache, &serde_json::to_vec(&set).unwrap())
    }

    #[test]
    fn compares_distinct_songs_and_rejects_changed_clocks() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache = std::env::temp_dir().join(format!(
            "perform-word-clocks-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&cache).unwrap();
        let target = word_set(&cache, "target", "candidate-score-clock", [0.8, 0.2]);
        let a = word_set(&cache, "a", "candidate-score-clock", [0.4, 0.6]);
        let b = word_set(&cache, "b", "vocal-phone-clock", [0.6, 0.4]);
        let job = json!({"schema":"perform.word-clock-comparison-job.v1",
            "minimum_reference_songs":2,"review_share_difference":0.2,
            "sources":[{"id":"target","role":"target","set":target},
                {"id":"a","role":"reference","set":a},
                {"id":"b","role":"reference","set":b}]});
        let result = report(&job, &cache, "synthetic").unwrap();
        assert_eq!(result["comparison_count"], 1);
        assert_eq!(result["review_prompt_count"], 1);
        assert_eq!(result["comparisons"][0]["mixed_timing_methods"], true);
        assert_eq!(
            result["comparisons"][0]["same_method_reference_song_count"],
            1
        );
        assert_eq!(
            result["comparisons"][0]["same_method_review_prompt"],
            Value::Null
        );
        assert_eq!(
            result["comparisons"][0]["review_support"],
            "mixed-context-only"
        );
        assert_eq!(
            result["comparisons"][0]["target_event_ids"],
            json!(["a", "b"])
        );
        assert_eq!(
            result["comparisons"][0]["reference_occurrences"]["a"][0],
            json!({"word_id":"w1","event_ids":["a","b"],"stress_share":0.4,
                "start":0.0,"end":1.0})
        );
        assert_eq!(
            result["comparisons"][0]["reference_occurrences"]["b"][0]["word_id"],
            "w1"
        );
        let mut duplicate = job.clone();
        duplicate["sources"][2]["set"] = duplicate["sources"][1]["set"].clone();
        assert!(report(&duplicate, &cache, "synthetic").is_err());
        let path = asset_path(&cache, &job["sources"][2]["set"]).unwrap();
        let mut bad = read_json(&path).unwrap();
        bad["words"][0]["syllable_seconds"][0] = json!(0.9);
        let mut altered = job.clone();
        altered["sources"][2]["set"] = fixture(&cache, &serde_json::to_vec(&bad).unwrap());
        assert!(report(&altered, &cache, "synthetic").is_err());
        let mut conflicting = read_json(&path).unwrap();
        conflicting["word_identity_status"] = json!("candidate");
        conflicting["excluded_event_ids"] = json!(["a"]);
        let mut excluded_job = job.clone();
        excluded_job["sources"][2]["set"] =
            fixture(&cache, &serde_json::to_vec(&conflicting).unwrap());
        assert!(report(&excluded_job, &cache, "synthetic").is_err());
    }

    #[test]
    fn same_method_readout_exposes_a_pooled_only_prompt() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache = std::env::temp_dir().join(format!(
            "perform-method-baseline-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&cache).unwrap();
        let target = word_set(&cache, "target", "candidate-score-clock", [0.15, 0.85]);
        let a = word_set(&cache, "a", "candidate-score-clock", [0.3, 0.7]);
        let b = word_set(&cache, "b", "candidate-score-clock", [0.333, 0.667]);
        let c = word_set(&cache, "c", "candidate-score-clock", [0.4, 0.6]);
        let external = word_set(&cache, "external", "vocal-phone-clock", [0.8, 0.2]);
        let job = json!({"schema":"perform.word-clock-comparison-job.v1",
            "minimum_reference_songs":2,"review_share_difference":0.2,
            "sources":[{"id":"target","role":"target","set":target},
                {"id":"a","role":"reference","set":a},
                {"id":"b","role":"reference","set":b},
                {"id":"c","role":"reference","set":c},
                {"id":"external","role":"reference","set":external}]});
        let result = report(&job, &cache, "synthetic").unwrap();
        let row = &result["comparisons"][0];
        assert_eq!(row["review_prompt"], true);
        assert_eq!(row["same_method_reference_song_count"], 3);
        assert_eq!(row["same_method_review_prompt"], false);
        assert_eq!(row["review_support"], "pooled-only");
        assert_eq!(result["pooled_only_prompt_count"], 1);
    }

    #[test]
    fn selected_notation_rejects_changed_score_duration_and_identity() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-notation-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let score = fixture(&cache, b"synthetic selected score");
        let receipt = fixture(&cache, b"synthetic owner selection receipt");
        let analysis = json!({"schema":"perform.rhythm-corpus-report.v1","sources":[{
            "id":"sample","selection_state":"owner-selected","score":score,
            "selection_receipt":receipt,"quarter_qpm":60.0,"syllable_rows":[
                {"location":"note:1","lyric":"o","span_quarter_beats":1.0},
                {"location":"note:2","lyric":"ro","span_quarter_beats":1.0},
                {"location":"note:3","lyric":"la","span_quarter_beats":1.0}]}]});
        let analysis_ref = fixture(&cache, &serde_json::to_vec(&analysis).unwrap());
        let evidence = json!({"source_score":score,"selection_receipt":receipt,"events":[
            {"id":"note:1","source_location":"note:1","text":"o","start":0.0,"end":1.0},
            {"id":"note:2","source_location":"note:2","text":"ro","start":1.0,"end":2.0},
            {"id":"note:3","source_location":"note:3","text":"la","start":2.0,"end":3.0}]});
        let audio = fixture(&cache, b"synthetic audio");
        let mut set = json!({"schema":"perform.word-clock-set.v1","song":"sample",
            "timing_method":"selected-notation-clock","source_audio":audio,
            "timing_evidence":fixture(&cache, &serde_json::to_vec(&evidence).unwrap()),
            "notation_binding":{"analysis_report":analysis_ref,"source_id":"sample"},
            "words":[{"id":"w1","lexical_key":"oro","syllable_count":2,
                "stress_index":0,"syllable_seconds":[1.0,1.0],"event_ids":["note:1","note:2"]}]});
        let source = json!({"set":fixture(&cache, &serde_json::to_vec(&set).unwrap())});
        assert!(clock_set(&source, &cache).is_ok());
        let mut changed = evidence.clone();
        changed["events"][0]["end"] = json!(1.2);
        set["timing_evidence"] = fixture(&cache, &serde_json::to_vec(&changed).unwrap());
        let source = json!({"set":fixture(&cache, &serde_json::to_vec(&set).unwrap())});
        assert!(clock_set(&source, &cache).is_err());
        set["timing_evidence"] = fixture(&cache, &serde_json::to_vec(&evidence).unwrap());
        set["words"][0]["event_ids"] = json!(["note:1", "note:3"]);
        let source = json!({"set":fixture(&cache, &serde_json::to_vec(&set).unwrap())});
        assert!(clock_set(&source, &cache).is_err());
        let mut changed = evidence;
        changed["events"][1]["source_location"] = json!("note:1");
        set["words"][0]["event_ids"] = json!(["note:1", "note:2"]);
        set["timing_evidence"] = fixture(&cache, &serde_json::to_vec(&changed).unwrap());
        let source = json!({"set":fixture(&cache, &serde_json::to_vec(&set).unwrap())});
        assert!(clock_set(&source, &cache).is_err());
    }

    #[test]
    fn research_beat_clock_checks_rights_and_compares_dimensionless_share() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache = std::env::temp_dir().join(format!(
            "perform-research-beat-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&cache).unwrap();
        let score = fixture(&cache, b"synthetic public score");
        let rights = fixture(&cache, b"synthetic CC0 declaration");
        let record = json!({"schema":"perform.external-score-source.v1","title":"research",
            "source_url":"https://example.org/score.xml","license":"CC0-1.0",
            "processing_scope":"local-score-analysis","score_sha256":score["sha256"],
            "rights_evidence":rights});
        let record_ref = fixture(&cache, &serde_json::to_vec(&record).unwrap());
        let analysis = json!({"schema":"perform.rhythm-corpus-report.v1","sources":[{
            "id":"public","selection_state":"research-reference","score":score,
            "source_record":record_ref,"lyric_verse":"v1","quarter_qpm":null,"syllable_rows":[
                {"location":"note:1","lyric":"o","span_quarter_beats":1.0},
                {"location":"note:2","lyric":"ro","span_quarter_beats":3.0}]}]});
        let analysis_ref = fixture(&cache, &serde_json::to_vec(&analysis).unwrap());
        let evidence = json!({"source_score":score,"source_record":record_ref,
            "clock_unit":"quarter-beats","events":[
                {"id":"note:1","source_location":"note:1","text":"o","start":0.0,"end":1.0},
                {"id":"note:2","source_location":"note:2","text":"ro","start":1.0,"end":4.0}]});
        let set = json!({"schema":"perform.word-clock-set.v1","song":"research",
            "timing_method":"research-notation-beat-clock","word_identity_status":"candidate",
            "timing_evidence":fixture(&cache, &serde_json::to_vec(&evidence).unwrap()),
            "notation_binding":{"analysis_report":analysis_ref,"source_id":"public","lyric_verse":"v1"},
            "words":[{"id":"w1","lexical_key":"oro","syllable_count":2,
                "stress_index":0,"syllable_quarter_beats":[1.0,3.0],
                "event_ids":["note:1","note:2"]}]});
        let research = fixture(&cache, &serde_json::to_vec(&set).unwrap());
        let target = word_set(&cache, "target", "candidate-score-clock", [0.8, 0.2]);
        let other = word_set(&cache, "other", "candidate-score-clock", [0.4, 0.6]);
        let job = json!({"schema":"perform.word-clock-comparison-job.v1",
            "minimum_reference_songs":2,"review_share_difference":0.2,"sources":[
                {"id":"target","role":"target","set":target},
                {"id":"public","role":"reference","set":research},
                {"id":"other","role":"reference","set":other}]});
        let comparison = report(&job, &cache, "synthetic").unwrap();
        assert_eq!(comparison["comparison_count"], 1);
        assert_eq!(comparison["review_prompt_count"], 1);
        assert_eq!(
            comparison["comparisons"][0]["reference_song_medians"]["research"],
            0.25
        );
        assert_eq!(comparison["comparisons"][0]["mixed_timing_methods"], true);
        let mut wrong_verse = set.clone();
        wrong_verse["notation_binding"]["lyric_verse"] = json!("v2");
        let wrong_source =
            json!({"set":fixture(&cache, &serde_json::to_vec(&wrong_verse).unwrap())});
        assert!(clock_set(&wrong_source, &cache).is_err());
        let mut changed = record;
        changed["license"] = json!("CC-BY-NC");
        let changed_ref = fixture(&cache, &serde_json::to_vec(&changed).unwrap());
        let mut changed_analysis = analysis;
        changed_analysis["sources"][0]["source_record"] = changed_ref.clone();
        let mut changed_evidence = evidence;
        changed_evidence["source_record"] = changed_ref;
        let mut changed_set = set;
        changed_set["notation_binding"]["analysis_report"] =
            fixture(&cache, &serde_json::to_vec(&changed_analysis).unwrap());
        changed_set["timing_evidence"] =
            fixture(&cache, &serde_json::to_vec(&changed_evidence).unwrap());
        let source = json!({"set":fixture(&cache, &serde_json::to_vec(&changed_set).unwrap())});
        assert!(clock_set(&source, &cache).is_err());
    }
}
