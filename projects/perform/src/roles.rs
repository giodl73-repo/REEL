//! Evidence-bound candidate role defaults. Suggestions never change imported notes.

use crate::{asset_path, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
}

fn write_new(path: &Path, value: &Value) -> Result<()> {
    ensure!(
        !path.exists(),
        "refusing to overwrite role suggestion: {}",
        path.display()
    );
    let parent = path.parent().context("output has no parent")?;
    fs::create_dir_all(parent)?;
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}

fn propose(
    session: &Value,
    score: &Value,
    evidence: &Value,
    decision: &str,
    session_sha: &str,
    score_sha: &str,
) -> Result<(Value, Value)> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1",
        "wrong session schema"
    );
    ensure!(
        field(score, "schema")? == "perform.performance-score.v1",
        "wrong score schema"
    );
    ensure!(
        field(evidence, "schema")? == "perform.role-default-evidence.v1",
        "wrong role evidence schema"
    );
    ensure!(
        field(score, "session_id")? == field(session, "session_id")?,
        "score/session mismatch"
    );
    ensure!(
        field(evidence, "session_sha256")? == session_sha
            && field(evidence, "score_sha256")? == score_sha,
        "role evidence does not pin the exact session and score"
    );
    ensure!(
        field(evidence, "source_audio_sha256")?
            == field(&session["sources"]["original"], "sha256")?,
        "role evidence does not name this recording"
    );
    let excerpt = field(evidence, "decision_excerpt")?;
    ensure!(
        !excerpt.is_empty() && decision.contains(excerpt),
        "owner decision does not contain the claimed role evidence"
    );
    let lane = field(evidence, "default_lane")?;
    ensure!(
        matches!(lane, "male" | "female" | "chorus" | "duet"),
        "invalid proposed lane"
    );
    ensure!(
        field(evidence, "scope")? == "whole-song-candidate",
        "unsupported role evidence scope"
    );
    let notes = score["notes"].as_array().context("score notes missing")?;
    ensure!(!notes.is_empty(), "score has no notes");
    if let Some(unmapped) = score["unmapped_source_event_ids"].as_array() {
        ensure!(
            unmapped.is_empty(),
            "source events remain unmapped in score"
        );
    }
    let events = session["events"]
        .as_array()
        .context("session events missing")?;
    let event_ids = events
        .iter()
        .map(|event| field(event, "id"))
        .collect::<Result<HashSet<_>>>()?;
    let mut edits = Map::new();
    let mut seen = HashSet::new();
    let mut held = 0;
    for note in notes {
        let id = field(note, "id")?;
        ensure!(seen.insert(id), "duplicate score note ID");
        let links = note["source_event_ids"]
            .as_array()
            .context("missing source event links")?;
        ensure!(
            !links.is_empty()
                && links
                    .iter()
                    .all(|link| link.as_str().is_some_and(|id| event_ids.contains(id))),
            "role default cannot cover an unlinked note"
        );
        if field(note, "lane")? == "unknown" {
            edits.insert(id.to_owned(), json!({"lane": lane,
                "review_note": format!("Candidate {lane} lane from selected recording description; verify this phrase by ear. No role or singer approved.")}));
        } else {
            held += 1;
        }
    }
    let candidate = json!({"schema": "perform.performance-score-candidate.v1",
                           "score_id": field(score, "score_id")?, "score_sha256": score_sha, "edits": edits});
    let report = json!({"schema": "perform.role-default-report.v1", "selection_state": "unselected-review-candidate",
        "session_sha256": session_sha, "score_sha256": score_sha,
        "source_audio_sha256": field(evidence, "source_audio_sha256")?,
        "decision_sha256": field(evidence, "decision_sha256")?,
        "suggested_lane": lane, "suggested_notes": edits.len(), "held_existing_lanes": held,
        "claim_boundary": "Owner description supplies a candidate default, not per-phrase voice identification, consent, singer model choice, or approval. Review every phrase against the selected source."});
    Ok((candidate, report))
}

pub fn suggest_roles(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 8,
        "usage: perform suggest-roles SESSION SCORE EVIDENCE DECISION CACHE CANDIDATE REPORT"
    );
    let session_path = Path::new(&args[1]);
    let score_path = Path::new(&args[2]);
    let evidence_path = Path::new(&args[3]);
    let decision_path = Path::new(&args[4]);
    let cache = Path::new(&args[5]);
    let candidate_path = Path::new(&args[6]);
    let report_path = Path::new(&args[7]);
    ensure!(
        !candidate_path.exists() && !report_path.exists(),
        "role outputs already exist"
    );
    let session = read_json(session_path)?;
    let score = read_json(score_path)?;
    let evidence = read_json(evidence_path)?;
    let decision_sha = digest(decision_path)?;
    ensure!(
        is_sha256(field(&evidence, "decision_sha256")?)
            && decision_sha == field(&evidence, "decision_sha256")?,
        "owner decision hash mismatch"
    );
    let evidence_sha = digest(evidence_path)?;
    let source_audio = asset_path(cache, &session["sources"]["original"])?;
    ensure!(source_audio.is_file(), "selected source recording missing");
    let session_sha = digest(session_path)?;
    let score_sha = digest(score_path)?;
    for (path, sha) in [(session_path, &session_sha), (score_path, &score_sha)] {
        let asset = json!({"sha256": sha, "cache_uri": format!("cache://sha256/{sha}"),
                           "bytes": fs::metadata(path)?.len()});
        asset_path(cache, &asset)?;
    }
    let decision = fs::read_to_string(decision_path)?;
    let (candidate, mut report) = propose(
        &session,
        &score,
        &evidence,
        &decision,
        &session_sha,
        &score_sha,
    )?;
    report["evidence_sha256"] = json!(evidence_sha);
    write_new(candidate_path, &candidate)?;
    report["candidate_sha256"] = json!(digest(candidate_path)?);
    write_new(report_path, &report)?;
    println!(
        "{} role notes suggested; {} existing lanes held",
        candidate["edits"].as_object().unwrap().len(),
        report["held_existing_lanes"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_only_edits_unknown_linked_notes() {
        let session = json!({"schema":"perform.song-session.v1","session_id":"s","sources":{"original":{"sha256":"a".repeat(64)}},"events":[{"id":"e1"},{"id":"e2"}]});
        let score = json!({"schema":"perform.performance-score.v1","session_id":"s","score_id":"z","notes":[
            {"id":"n1","lane":"unknown","source_event_ids":["e1"]},
            {"id":"n2","lane":"chorus","source_event_ids":["e2"]}]});
        let evidence = json!({"schema":"perform.role-default-evidence.v1","session_sha256":"ss","score_sha256":"sc",
            "source_audio_sha256":"a".repeat(64),"decision_excerpt":"male voice","decision_sha256":"b".repeat(64),
            "default_lane":"male","scope":"whole-song-candidate"});
        let (candidate, report) =
            propose(&session, &score, &evidence, "male voice", "ss", "sc").unwrap();
        assert_eq!(candidate["edits"].as_object().unwrap().len(), 1);
        assert_eq!(candidate["edits"]["n1"]["lane"], "male");
        assert_eq!(report["held_existing_lanes"], 1);
    }
    #[test]
    fn rejects_unlinked_or_fabricated_decision() {
        let session = json!({"schema":"perform.song-session.v1","session_id":"s","sources":{"original":{"sha256":"a".repeat(64)}},"events":[{"id":"e1"}]});
        let score = json!({"schema":"perform.performance-score.v1","session_id":"s","score_id":"z","notes":[{"id":"n1","lane":"unknown","source_event_ids":["absent"]}]});
        let evidence = json!({"schema":"perform.role-default-evidence.v1","session_sha256":"ss","score_sha256":"sc",
            "source_audio_sha256":"a".repeat(64),"decision_excerpt":"male voice","decision_sha256":"b".repeat(64),
            "default_lane":"male","scope":"whole-song-candidate"});
        assert!(propose(&session, &score, &evidence, "female voice", "ss", "sc").is_err());
        assert!(propose(&session, &score, &evidence, "male voice", "ss", "sc").is_err());
    }
}
