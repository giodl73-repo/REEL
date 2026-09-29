//! Compare exact dry-audit note slots with source-bound word occurrences.

use crate::{asset_path, cache_output, digest, dry, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

fn number(value: &Value, key: &str) -> Result<f64> {
    let result = value[key]
        .as_f64()
        .with_context(|| format!("missing {key}"))?;
    ensure!(result.is_finite(), "non-finite {key}");
    Ok(result)
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

fn same_asset(left: &Value, right: &Value) -> bool {
    left["sha256"] == right["sha256"]
        && left["bytes"] == right["bytes"]
        && left["cache_uri"] == right["cache_uri"]
}

pub(crate) fn verify_corpus(corpus: &Value, cache: &Path) -> Result<()> {
    ensure!(
        field(corpus, "schema")? == "perform.word-slot-corpus.v1"
            && field(corpus, "selection_state")? == "candidate-research-only",
        "invalid word slot corpus"
    );
    asset_path(cache, &corpus["source_report"])?;
    if !corpus["readiness_report"].is_null() {
        asset_path(cache, &corpus["readiness_report"])?;
    }
    let songs = corpus["songs"].as_array().context("missing corpus songs")?;
    ensure!(songs.len() >= 3, "need target and two reference songs");
    let mut song_ids = HashSet::new();
    for song in songs {
        let song_id = field(song, "song_id")?;
        ensure!(
            !song_id.is_empty() && song_ids.insert(song_id),
            "duplicate/empty song ID"
        );
        ensure!(
            !field(song, "title")?.trim().is_empty(),
            "missing song title"
        );
        ensure!(
            field(song, "source_binding")? == "matches-selected-source",
            "source-current song required"
        );
        ensure!(
            field(song, "clock_basis")? == "candidate-ledger-clock",
            "unsupported slot clock basis"
        );
        let qpm = number(song, "quarter_qpm")?;
        ensure!(qpm > 20.0 && qpm < 360.0, "invalid quarter BPM");
        asset_path(cache, &song["source_audio"])?;
        asset_path(cache, &song["source_score"])?;
        let evidence = read_json(&asset_path(cache, &song["timing_evidence"])?)?;
        let events = evidence["events"]
            .as_array()
            .context("missing timing evidence events")?;
        let mut clocks = HashMap::new();
        for event in events {
            let id = event["id"]
                .as_str()
                .or_else(|| event["event_id"].as_str())
                .context("timing event has no ID")?;
            let start = number(event, "start")?;
            let end = number(event, "end")?;
            ensure!(
                start >= 0.0 && end > start && clocks.insert(id, (start, end)).is_none(),
                "invalid or duplicate timing event"
            );
        }
        let words = song["words"].as_array().context("missing song words")?;
        ensure!(!words.is_empty(), "empty song word list");
        let mut word_ids = HashSet::new();
        let mut event_ids = HashSet::new();
        for word in words {
            let word_id = field(word, "word_id")?;
            ensure!(
                !word_id.is_empty() && word_ids.insert(word_id),
                "duplicate/empty word ID"
            );
            let lexical = field(word, "lexical_key")?;
            ensure!(
                !lexical.is_empty() && lexical.chars().all(char::is_alphabetic),
                "invalid lexical key"
            );
            ensure!(
                !field(word, "identity_status")?.trim().is_empty(),
                "missing word identity status"
            );
            let count = word["syllable_count"]
                .as_u64()
                .context("missing syllable count")? as usize;
            let ids = word["event_ids"]
                .as_array()
                .context("missing word event IDs")?;
            let durations = word["syllable_quarter_beats"]
                .as_array()
                .context("missing slot durations")?;
            ensure!(
                (1..=8).contains(&count) && ids.len() == count && durations.len() == count,
                "invalid word slot coverage"
            );
            for (event, duration) in ids.iter().zip(durations) {
                let event = event.as_str().context("non-string event ID")?;
                ensure!(
                    !event.is_empty() && event_ids.insert(event),
                    "reused/empty word event ID"
                );
                let duration = duration.as_f64().context("missing word slot duration")?;
                ensure!(
                    duration.is_finite() && duration > 0.0,
                    "invalid word slot duration"
                );
                let (start, end) = clocks
                    .get(event)
                    .context("word event absent from timing evidence")?;
                ensure!(
                    (duration - (end - start) * qpm / 60.0).abs() <= 0.002,
                    "word slot differs from timing evidence"
                );
            }
        }
    }
    Ok(())
}

fn compare(audit: &Value, corpus: &Value, target_id: &str, minimum: usize) -> Result<Vec<Value>> {
    let songs = corpus["songs"].as_array().context("missing corpus songs")?;
    let target = songs
        .iter()
        .find(|song| song["song_id"] == target_id)
        .context("target absent from corpus")?;
    let qpm = number(target, "quarter_qpm")?;
    let mut rows = Vec::new();
    for note in audit["notes"].as_array().context("missing audit notes")? {
        if !note["prompts"]
            .as_array()
            .context("missing note prompts")?
            .iter()
            .any(|p| p == "short-note-slot-review")
        {
            continue;
        }
        let event_ids = note["source_event_ids"]
            .as_array()
            .context("missing note source IDs")?;
        if event_ids.len() != 1 {
            rows.push(json!({"note_id":note["note_id"],"source_event_ids":event_ids,"state":"multi-event-note-needs-word-review"}));
            continue;
        }
        let event_id = event_ids[0]
            .as_str()
            .context("non-string source event ID")?;
        let matches = target["words"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|word| {
                word["event_ids"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|id| id == event_id)
            })
            .collect::<Vec<_>>();
        if matches.is_empty() {
            rows.push(json!({"note_id":note["note_id"],"source_event_ids":event_ids,"state":"word-unmapped"}));
            continue;
        }
        ensure!(matches.len() == 1, "target event appears in multiple words");
        let word = matches[0];
        let index = word["event_ids"]
            .as_array()
            .unwrap()
            .iter()
            .position(|id| id == event_id)
            .unwrap();
        let lexical = field(word, "lexical_key")?;
        let count = word["syllable_count"].as_u64().unwrap() as usize;
        let target_qb = (number(note, "end")? - number(note, "start")?) * qpm / 60.0;
        ensure!(target_qb > 0.0, "non-positive audit note slot");
        let corpus_qb = word["syllable_quarter_beats"][index].as_f64().unwrap();
        let mut references = Vec::new();
        for song in songs {
            if song["song_id"] == target_id {
                continue;
            }
            let matching = song["words"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|other| other["lexical_key"] == lexical && other["syllable_count"] == count)
                .collect::<Vec<_>>();
            let mut values = matching
                .iter()
                .map(|other| other["syllable_quarter_beats"][index].as_f64().unwrap())
                .collect::<Vec<_>>();
            if !values.is_empty() {
                let occurrence_count = values.len();
                let song_median = median(&mut values);
                references.push(json!({"song_id":song["song_id"],"title":song["title"],
                    "clock_basis":song["clock_basis"],"occurrences":occurrence_count,
                    "source_audio":song["source_audio"],
                    "exact_occurrences":matching.iter().map(|other|json!({"word_id":other["word_id"],
                        "event_ids":other["event_ids"],"identity_status":other["identity_status"],
                        "slot_quarter_beats":other["syllable_quarter_beats"][index]})).collect::<Vec<_>>(),
                    "median_quarter_beats":song_median}));
            }
        }
        references.sort_by(|a, b| a["song_id"].as_str().cmp(&b["song_id"].as_str()));
        let mut medians = references
            .iter()
            .map(|row| row["median_quarter_beats"].as_f64().unwrap())
            .collect::<Vec<_>>();
        let enough = medians.len() >= minimum;
        let at_or_below = medians
            .iter()
            .filter(|&&value| value <= target_qb + 1e-9)
            .count();
        let baseline = if enough {
            Some(median(&mut medians))
        } else {
            None
        };
        rows.push(json!({"note_id":note["note_id"],"source_event_ids":event_ids,
            "state":if enough {"descriptive-comparison"} else {"insufficient-reference-songs"},
            "lexical_key":lexical,"word_id":word["word_id"],"identity_status":word["identity_status"],"syllable_count":count,
            "syllable_index":index,"printed_note_lyric":note["lyric"],
            "target_slot_seconds":number(note,"end")?-number(note,"start")?,
            "target_slot_quarter_beats":target_qb,"corpus_slot_quarter_beats":corpus_qb,
            "target_clock_relation":if (target_qb-corpus_qb).abs()<=0.002 {"matches-corpus-slot"} else {"edited-relative-to-corpus"},
            "reference_song_count":references.len(),"reference_song_medians":references,
            "reference_median_quarter_beats":baseline,
            "reference_song_fraction_at_or_below_target":if enough {Some(at_or_below as f64 / medians.len() as f64)} else {None}}));
    }
    Ok(rows)
}

pub fn compare_short_slots(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 4,
        "usage: perform compare-short-slots JOB CACHE OUTPUT"
    );
    let job_path = Path::new(&args[1]);
    let cache = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    ensure!(
        !output.exists(),
        "refusing to overwrite short-slot comparison"
    );
    let job = read_json(job_path)?;
    ensure!(
        field(&job, "schema")? == "perform.short-slot-comparison-job.v1",
        "invalid short-slot job"
    );
    let minimum = job["minimum_reference_songs"]
        .as_u64()
        .context("missing minimum reference songs")? as usize;
    ensure!(minimum >= 2, "need at least two reference songs");
    let session_path = asset_path(cache, &job["session"])?;
    let candidate_path = asset_path(cache, &job["candidate"])?;
    let mix_job_path = asset_path(cache, &job["mix_job"])?;
    let audit_path = asset_path(cache, &job["audit"])?;
    let corpus_path = asset_path(cache, &job["corpus"])?;
    dry::verify_for_mix(&session_path, &candidate_path, &mix_job_path, cache)?;
    let session = read_json(&session_path)?;
    let mix_job = read_json(&mix_job_path)?;
    let audit = read_json(&audit_path)?;
    let corpus = read_json(&corpus_path)?;
    ensure!(
        field(&audit, "schema")? == "perform.dry-render-audit.v2"
            && field(&audit, "selection_state")? == "unselected-audition"
            && audit["session_sha256"] == field(&job["session"], "sha256")?
            && audit["candidate_sha256"] == field(&job["candidate"], "sha256")?
            && audit["mix_job_sha256"] == field(&job["mix_job"], "sha256")?
            && audit["performance_score"] == mix_job["performance_score"]
            && audit["dry_vocal"] == mix_job["dry_vocal"],
        "audit differs from verified audition chain"
    );
    verify_corpus(&corpus, cache)?;
    let target_id = field(&job, "target_song_id")?;
    let target = corpus["songs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|song| song["song_id"] == target_id)
        .context("target song absent")?;
    ensure!(
        same_asset(&target["source_audio"], &session["sources"]["original"])
            && same_asset(&target["source_score"], &session["sources"]["score"]),
        "target corpus source differs from selected session"
    );
    let score = read_json(&asset_path(cache, &mix_job["performance_score"])?)?;
    let score_notes = score["notes"].as_array().context("missing score notes")?;
    let audit_notes = audit["notes"].as_array().context("missing audit notes")?;
    ensure!(
        score_notes.len() == audit_notes.len(),
        "audit/score note count differs"
    );
    for (note, row) in score_notes.iter().zip(audit_notes) {
        ensure!(
            note["id"] == row["note_id"]
                && note["source_event_ids"] == row["source_event_ids"]
                && note["lyric"] == row["lyric"]
                && note["start"] == row["start"]
                && note["end"] == row["end"],
            "audit note differs from verified performance score"
        );
    }
    let rows = compare(&audit, &corpus, target_id, minimum)?;
    let report = json!({"schema":"perform.short-slot-comparison-report.v1",
        "job_sha256":digest(job_path)?,"audit":job["audit"],"corpus":job["corpus"],
        "target_song_id":target_id,"source_audio":target["source_audio"],"source_score":target["source_score"],
        "minimum_reference_songs":minimum,"short_note_slots":rows.len(),"comparisons":rows,
        "claim_boundary":"Descriptive candidate-clock comparison by exact word/event and one median per other song. Timing methods, phrase positions and score quality require source review. No score or take is changed."});
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!(
        "{}",
        json!({"report":cache_output(cache,output)?,"short_note_slots":report["short_note_slots"]})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_syllable_joins_its_word_and_balances_reference_songs() {
        let audit = json!({"notes":[{"note_id":"n","source_event_ids":["e2"],"lyric":"de","start":1.0,"end":1.1,"prompts":["short-note-slot-review"]}]});
        let corpus = json!({"songs":[
            {"song_id":"target","quarter_qpm":120.0,"words":[{"word_id":"w","lexical_key":"donde","syllable_count":2,"event_ids":["e1","e2"],"syllable_quarter_beats":[0.4,0.2]}]},
            {"song_id":"ref-a","title":"A","clock_basis":"candidate-ledger-clock","words":[{"lexical_key":"donde","syllable_count":2,"syllable_quarter_beats":[0.4,0.1]},{"lexical_key":"donde","syllable_count":2,"syllable_quarter_beats":[0.4,0.3]}]},
            {"song_id":"ref-b","title":"B","clock_basis":"candidate-ledger-clock","words":[{"lexical_key":"donde","syllable_count":2,"syllable_quarter_beats":[0.4,0.4]}]}
        ]});
        let rows = compare(&audit, &corpus, "target", 2).unwrap();
        assert_eq!(rows[0]["lexical_key"], "donde");
        assert_eq!(rows[0]["syllable_index"], 1);
        assert_eq!(rows[0]["reference_song_count"], 2);
        assert_eq!(rows[0]["reference_song_medians"][0]["occurrences"], 2);
        assert_eq!(rows[0]["reference_song_fraction_at_or_below_target"], 0.5);
    }
}
