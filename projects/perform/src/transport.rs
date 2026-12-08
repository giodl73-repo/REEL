//! Apply a separately selected transport to an unchanged notation inventory.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn quantiles(mut values: Vec<f64>) -> Value {
    values.sort_by(f64::total_cmp);
    let at = |fraction: f64| values[((values.len() - 1) as f64 * fraction).round() as usize];
    json!({"p10":at(0.1),"median":at(0.5),"p90":at(0.9)})
}

fn letters(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect()
}

fn report(job: &Value, cache: &Path, job_sha: &str) -> Result<Value> {
    ensure!(
        field(job, "schema")? == "perform.score-transport-audit-job.v1",
        "wrong transport job schema"
    );
    let rhythm = read_json(&asset_path(cache, &job["rhythm_report"])?)?;
    let binding = read_json(&asset_path(cache, &job["score_binding"])?)?;
    let transport = read_json(&asset_path(cache, &job["transport_binding"])?)?;
    ensure!(
        field(&rhythm, "schema")? == "perform.rhythm-corpus-report.v1"
            && field(&binding, "schema")? == "perform.score-source-binding.v1"
            && field(&transport, "schema")? == "perform.composer-transport-binding.v1",
        "wrong source schema"
    );
    let id = field(job, "source_id")?;
    let matches = rhythm["sources"]
        .as_array()
        .context("rhythm sources missing")?
        .iter()
        .filter(|source| source["id"] == id)
        .collect::<Vec<_>>();
    ensure!(
        matches.len() == 1,
        "source missing or duplicated in rhythm report"
    );
    let source = matches[0];
    ensure!(
        source["score"] == binding["score"]
            && source["selection_state"] == binding["selection_state"]
            && transport["score"] == binding["score"]
            && transport["source_audio"] == binding["source_audio"]
            && transport["song"] == binding["song"]
            && transport["meter"] == source["meter"]
            && transport["pulse"] == source["pulse"],
        "transport source binding differs"
    );
    for reference in [
        &binding["score"],
        &binding["source_audio"],
        &binding["source_package"],
    ] {
        asset_path(cache, reference)?;
    }
    ensure!(
        field(&transport, "selection_state")? == "composer-selected-transport-only"
            && !field(&transport, "reviewer")?.trim().is_empty(),
        "transport lacks selected scope or reviewer"
    );
    let qpm = transport["quarter_qpm"]
        .as_f64()
        .context("quarter tempo missing")?;
    ensure!(
        qpm.is_finite() && (30.0..=300.0).contains(&qpm),
        "invalid selected quarter tempo"
    );
    if let Some(written) = source["quarter_qpm"].as_f64() {
        ensure!(
            (qpm - written).abs() < 0.0001,
            "selected tempo conflicts with numeric score tempo"
        );
    }
    let decisions = transport["decision_evidence"]
        .as_array()
        .context("decision evidence missing")?;
    ensure!(!decisions.is_empty(), "transport has no decision evidence");
    for evidence in decisions {
        let excerpt = field(evidence, "required_excerpt")?;
        ensure!(
            !excerpt.trim().is_empty() && excerpt.len() <= 500,
            "invalid decision excerpt"
        );
        let document = fs::read_to_string(asset_path(cache, &evidence["asset"])?)?;
        ensure!(
            document.contains(excerpt),
            "decision document lacks bound excerpt"
        );
    }
    let superseded = transport["historical_alternatives"].as_array();
    if let Some(alternatives) = superseded {
        for item in alternatives {
            asset_path(cache, &item["asset"])?;
            ensure!(
                !field(item, "reason")?.is_empty(),
                "missing historical status"
            );
        }
    }
    let rows = source["syllable_rows"]
        .as_array()
        .context("syllable rows missing")?;
    ensure!(
        !rows.is_empty()
            && rows.len() as u64
                == source["lyric_bearing_note_events"]
                    .as_u64()
                    .context("lyric count missing")?,
        "lyric event count differs"
    );
    let mut note_seconds = Vec::new();
    let mut span_seconds = Vec::new();
    let mut output_rows = Vec::new();
    for row in rows {
        let first = row["first_note_quarter_beats"]
            .as_f64()
            .context("first note beats missing")?;
        let span = row["span_quarter_beats"]
            .as_f64()
            .context("syllable span beats missing")?;
        ensure!(
            first.is_finite() && span.is_finite() && first > 0.0 && span >= first,
            "invalid notation beat duration"
        );
        let first_seconds = first * 60.0 / qpm;
        let syllable_seconds = span * 60.0 / qpm;
        note_seconds.push(first_seconds);
        span_seconds.push(syllable_seconds);
        output_rows.push(json!({"location":row["location"],"lyric":row["lyric"],
            "note_count":row["note_count"],"first_note_quarter_beats":first,
            "span_quarter_beats":span,"first_note_seconds":first_seconds,
            "syllable_span_seconds":syllable_seconds}));
    }
    let mut recording_comparison = Value::Null;
    if !job["recording_set"].is_null() {
        let set = read_json(&asset_path(cache, &job["recording_set"])?)?;
        ensure!(
            field(&set, "schema")? == "perform.word-clock-set.v1"
                && set["source_audio"] == binding["source_audio"]
                && set["song"] == binding["song"]
                && matches!(
                    field(&set, "timing_method")?,
                    "recording-alignment-clock" | "vocal-phone-clock"
                ),
            "recording clock differs from source"
        );
        let evidence = read_json(&asset_path(cache, &set["timing_evidence"])?)?;
        let evidence_schema = field(&evidence, "schema")?;
        let evidence_status = field(&evidence, "status")?;
        ensure!(
            !evidence_schema.trim().is_empty() && !evidence_status.trim().is_empty(),
            "recording evidence lacks provenance classification"
        );
        ensure!(
            evidence["song"] == set["song"],
            "recording evidence song differs"
        );
        if !evidence["source_audio"].is_null() {
            ensure!(
                evidence["source_audio"] == binding["source_audio"],
                "recording timing evidence differs from source"
            );
        }
        let events = evidence["events"]
            .as_array()
            .context("recording events missing")?;
        ensure!(
            events.len() == output_rows.len(),
            "recording event count differs from score"
        );
        let mut durations = Vec::new();
        let mut large_differences = 0_u64;
        let mut unflagged_large_differences = 0_u64;
        let mut review_required = 0_u64;
        for (row, event) in output_rows.iter_mut().zip(events) {
            ensure!(
                letters(field(row, "lyric")?) == letters(field(event, "text")?),
                "recording lyric order differs from score"
            );
            let start = event["start"].as_f64().context("recording start missing")?;
            let end = event["end"].as_f64().context("recording end missing")?;
            ensure!(
                start.is_finite() && end.is_finite() && start >= 0.0 && end > start,
                "invalid recording event span"
            );
            let seconds = end - start;
            let score_seconds = row["syllable_span_seconds"].as_f64().unwrap();
            let delta = seconds - score_seconds;
            let needs_review = event["review_required"].as_bool().unwrap_or(true);
            if delta.abs() > 0.15 {
                large_differences += 1;
                if !needs_review {
                    unflagged_large_differences += 1;
                }
            }
            if needs_review {
                review_required += 1;
            }
            row["recording_event_id"] = event["id"].clone();
            row["recording_start_seconds"] = json!(start);
            row["recording_end_seconds"] = json!(end);
            row["recording_duration_seconds"] = json!(seconds);
            row["recording_minus_score_span_seconds"] = json!(delta);
            row["recording_clock_review_required"] = json!(needs_review);
            durations.push(seconds);
        }
        recording_comparison = json!({"recording_set":job["recording_set"],
            "timing_evidence":set["timing_evidence"],
            "timing_evidence_schema":evidence_schema,"timing_evidence_status":evidence_status,
            "timing_method":set["timing_method"],"event_count":durations.len(),
            "review_required_event_count":review_required,
            "duration_seconds":quantiles(durations),
            "absolute_duration_difference_over_150ms_count":large_differences,
            "absolute_duration_difference_over_150ms_without_review_flag_count":unflagged_large_differences,
            "claim_boundary":"Recording event spans are candidate timing evidence. A mismatch does not identify whether the score or alignment is wrong."});
    }
    let thresholds = [0.08, 0.12, 0.15, 0.20];
    let screens=thresholds.iter().map(|threshold| json!({"threshold_seconds":threshold,
        "first_note_count_below":note_seconds.iter().filter(|value| **value < *threshold).count(),
        "syllable_span_count_below":span_seconds.iter().filter(|value| **value < *threshold).count()}))
        .collect::<Vec<_>>();
    let mut shortest = output_rows.clone();
    shortest.sort_by(|a, b| {
        a["syllable_span_seconds"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["syllable_span_seconds"].as_f64().unwrap())
    });
    shortest.truncate(24);
    Ok(
        json!({"schema":"perform.score-transport-audit-report.v1","job_sha256":job_sha,
        "source_id":id,"song":binding["song"],"score":binding["score"],
        "source_audio":binding["source_audio"],"score_selection_state":binding["selection_state"],
        "transport_binding":job["transport_binding"],"quarter_qpm":qpm,
        "meter":source["meter"],"pulse":source["pulse"],
        "lyric_event_count":rows.len(),"first_note_seconds":quantiles(note_seconds),
        "syllable_span_seconds":quantiles(span_seconds),"short_slot_screens":screens,
        "shortest_syllables":shortest,"syllables":output_rows,
        "historical_alternative_count":superseded.map_or(0,Vec::len),
        "recording_comparison":recording_comparison,
        "claim_boundary":"Exact selected transport evidence supplies absolute note durations without modifying unmarked source MusicXML. Threshold counts are technical screens, not a naturalness verdict, corrected score, or song approval."}),
    )
}

pub fn audit_score_transport(args: &[String]) -> Result<()> {
    ensure!(args.len() == 4, "expected JOB CACHE OUTPUT");
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(!output.exists(), "refuse to overwrite transport audit");
    let result = report(&read_json(job_path)?, cache, &digest(job_path)?)?;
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

    fn cached(root: &Path, bytes: &[u8]) -> Value {
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = root.join("objects/sha256").join(&sha[..2]).join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }
    fn data(root: &Path, value: &Value) -> Value {
        cached(root, &serde_json::to_vec(value).unwrap())
    }

    #[test]
    fn separate_selected_transport_converts_unmarked_beats_and_rejects_conflict() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let cache =
            std::env::temp_dir().join(format!("perform-transport-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&cache).unwrap();
        let score = data(&cache, &json!({"score":"unmarked"}));
        let audio = data(&cache, &json!({"audio":"selected"}));
        let package = data(&cache, &json!({"package":"source"}));
        let source = json!({"id":"song","selection_state":"unselected-draft","score":score,
            "meter":"3/4","pulse":"quarter","quarter_qpm":null,"lyric_bearing_note_events":2,
            "syllable_rows":[
                {"location":"m1:1","lyric":"u","note_count":1,
                 "first_note_quarter_beats":0.5,"span_quarter_beats":0.5},
                {"location":"m1:2","lyric":"na","note_count":1,
                 "first_note_quarter_beats":0.25,"span_quarter_beats":0.25}]});
        let rhythm = data(
            &cache,
            &json!({"schema":"perform.rhythm-corpus-report.v1","sources":[source]}),
        );
        let binding = data(
            &cache,
            &json!({"schema":"perform.score-source-binding.v1",
            "song":"Song","score":score,"source_audio":audio,"source_package":package,
            "selection_state":"unselected-draft"}),
        );
        let decision = cached(&cache, b"Composer selected 86.05 BPM and 3/4.");
        let mut transport = json!({"schema":"perform.composer-transport-binding.v1",
            "selection_state":"composer-selected-transport-only","reviewer":"Composer",
            "song":"Song","score":score,"source_audio":audio,"meter":"3/4",
            "pulse":"quarter","quarter_qpm":86.05,
            "decision_evidence":[{"asset":decision,"required_excerpt":"selected 86.05 BPM"}]});
        let mut job = json!({"schema":"perform.score-transport-audit-job.v1","source_id":"song",
            "rhythm_report":rhythm,"score_binding":binding,
            "transport_binding":data(&cache,&transport)});
        let result = report(&job, &cache, "job").unwrap();
        assert_eq!(result["lyric_event_count"], 2);
        let evidence = data(
            &cache,
            &json!({"schema":"fixture.acoustic-clock.v1","status":"synthetic","song":"Song","source_audio":audio,"events":[
            {"id":"e1","text":"u","start":0.0,"end":0.5,"review_required":true},
            {"id":"e2","text":"na","start":0.5,"end":0.7,"review_required":false}]}),
        );
        job["recording_set"] = data(
            &cache,
            &json!({"schema":"perform.word-clock-set.v1",
            "song":"Song","source_audio":audio,"timing_method":"recording-alignment-clock",
            "timing_evidence":evidence}),
        );
        let compared = report(&job, &cache, "job").unwrap();
        assert_eq!(compared["recording_comparison"]["event_count"], 2);
        assert_eq!(
            compared["recording_comparison"]["timing_evidence_schema"],
            "fixture.acoustic-clock.v1"
        );
        assert_eq!(
            compared["recording_comparison"]["review_required_event_count"],
            1
        );
        assert_eq!(
            compared["recording_comparison"]["absolute_duration_difference_over_150ms_count"],
            1
        );
        assert_eq!(
            compared["recording_comparison"]["absolute_duration_difference_over_150ms_without_review_flag_count"],
            0
        );
        let ledger_without_audio = data(
            &cache,
            &json!({"schema":"fixture.score-ledger.v1","status":"synthetic","song":"Song","events":[
            {"id":"e1","text":"u","start":0.0,"end":0.5,"review_required":true},
            {"id":"e2","text":"na","start":0.5,"end":0.7,"review_required":false}]}),
        );
        job["recording_set"] = data(
            &cache,
            &json!({"schema":"perform.word-clock-set.v1",
            "song":"Song","source_audio":audio,"timing_method":"recording-alignment-clock",
            "timing_evidence":ledger_without_audio}),
        );
        assert_eq!(
            report(&job, &cache, "job").unwrap()["recording_comparison"]["event_count"],
            2
        );
        assert!(
            (result["syllables"][0]["first_note_seconds"]
                .as_f64()
                .unwrap()
                - 0.3486345)
                .abs()
                < 0.00001
        );
        assert_eq!(
            result["short_slot_screens"][2]["syllable_span_count_below"],
            0
        );
        transport["decision_evidence"][0]["required_excerpt"] = json!("selected 92 BPM");
        job["transport_binding"] = data(&cache, &transport);
        assert!(report(&job, &cache, "job").is_err());
        transport["decision_evidence"][0]["required_excerpt"] = json!("selected 86.05 BPM");
        transport["score"] = data(&cache, &json!({"different":"score"}));
        job["transport_binding"] = data(&cache, &transport);
        assert!(report(&job, &cache, "job").is_err());
    }
}
