//! Source-bound performance-score edits and singer-free USTX export.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

fn cached_local(path: &Path, cache: &Path) -> Result<Value> {
    let sha = digest(path)?;
    let bytes = fs::metadata(path)?.len();
    let item = json!({"sha256":sha,"bytes":bytes,"cache_uri":format!("cache://sha256/{sha}")});
    asset_path(cache, &item).context("input must be present in verified cache")?;
    Ok(item)
}

fn number(value: &Value, field_name: &str) -> Result<f64> {
    let value = value[field_name]
        .as_f64()
        .with_context(|| format!("missing numeric {field_name}"))?;
    ensure!(value.is_finite(), "non-finite {field_name}");
    Ok(value)
}

pub(crate) fn ustx_note_clock(note: &Value, passage_start: f64) -> Result<(i64, i64)> {
    let start = ((number(note, "start")? - passage_start) * 960.0).round_ties_even() as i64;
    let end = ((number(note, "end")? - passage_start) * 960.0).round_ties_even() as i64;
    ensure!(end > start, "sub-tick score note");
    Ok((start, end - start))
}

fn valid_lane(lane: &str) -> bool {
    matches!(lane, "unknown" | "male" | "female" | "chorus" | "duet")
}

fn validate(session: &Value, score: &Value, cache: &Path) -> Result<()> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1"
            && field(score, "schema")? == "perform.performance-score.v1",
        "wrong session or performance score schema"
    );
    let session_id = field(session, "session_id")?;
    ensure!(
        field(score, "session_id")? == session_id
            && field(score, "selection_state")? == "unselected-draft"
            && matches!(field(score, "language")?, "es" | "en"),
        "performance score/session identity or state differs"
    );
    let sources = session["sources"]
        .as_object()
        .context("missing session sources")?;
    for key in ["score", "original", "vocal", "backing"] {
        asset_path(cache, sources.get(key).context("missing required source")?)?;
    }
    for source in sources.values() {
        asset_path(cache, source)?;
    }
    ensure!(
        field(score, "source_score_sha256")? == field(&session["sources"]["score"], "sha256")?
            && sources
                .values()
                .any(|source| source == &score["import_source"])
            && score["passage"] == session["passage"],
        "performance score source or passage differs"
    );
    let passage_start = number(&session["passage"], "start")?;
    let passage_end = number(&session["passage"], "end")?;
    ensure!(
        passage_start >= 0.0 && passage_end > passage_start,
        "invalid passage clock"
    );
    let events = session["events"]
        .as_array()
        .context("missing source events")?;
    ensure!(!events.is_empty(), "empty source events");
    let mut source_ids = HashSet::new();
    for event in events {
        let id = field(event, "id")?;
        ensure!(
            !id.is_empty() && source_ids.insert(id.to_owned()),
            "duplicate source event"
        );
    }
    let notes = score["notes"].as_array().context("missing score notes")?;
    ensure!(!notes.is_empty(), "empty score notes");
    let mut note_ids = HashSet::new();
    let mut covered = HashSet::new();
    let mut previous_start = f64::NEG_INFINITY;
    for note in notes {
        let id = field(note, "id")?;
        ensure!(
            !id.is_empty() && note_ids.insert(id.to_owned()),
            "duplicate score note ID"
        );
        let start = number(note, "start")?;
        let end = number(note, "end")?;
        ensure!(
            start >= passage_start - 0.001
                && end <= passage_end + 0.001
                && end > start
                && start >= previous_start,
            "invalid or unordered score note clock: {id}"
        );
        previous_start = start;
        ensure!(
            note["pitch"].as_u64().is_some_and(|pitch| pitch <= 127)
                && !field(note, "lyric")?.is_empty()
                && valid_lane(field(note, "lane")?)
                && matches!(field(note, "review_state")?, "unreviewed" | "candidate"),
            "invalid note pitch, lyric, lane or review state: {id}"
        );
        let links = note["source_event_ids"]
            .as_array()
            .context("missing source event links")?;
        let mut on_note = HashSet::new();
        for link in links {
            let key = link.as_str().context("non-string source event link")?;
            ensure!(
                source_ids.contains(key) && on_note.insert(key),
                "invalid or duplicate source link: {id}"
            );
            covered.insert(key.to_owned());
        }
    }
    let unmapped = score["unmapped_source_event_ids"]
        .as_array()
        .context("missing unmapped source event ledger")?;
    let mut declared = HashSet::new();
    for value in unmapped {
        let id = value.as_str().context("non-string unmapped event")?;
        ensure!(
            declared.insert(id.to_owned()),
            "duplicate unmapped source event"
        );
    }
    ensure!(
        declared == source_ids.difference(&covered).cloned().collect(),
        "unmapped source event ledger differs from note links"
    );
    Ok(())
}

fn apply_candidate(score: &Value, candidate: &Value, score_sha: &str) -> Result<Value> {
    ensure!(
        field(candidate, "schema")? == "perform.performance-score-candidate.v1"
            && field(candidate, "score_id")? == field(score, "score_id")?
            && field(candidate, "score_sha256")? == score_sha,
        "candidate does not bind the exact imported score"
    );
    let edits = candidate["edits"]
        .as_object()
        .context("missing candidate edits")?;
    let mut effective = score.clone();
    let notes = effective["notes"]
        .as_array_mut()
        .context("missing effective notes")?;
    let by_id: HashMap<_, _> = notes
        .iter()
        .enumerate()
        .map(|(index, note)| Ok((field(note, "id")?.to_owned(), index)))
        .collect::<Result<_>>()?;
    ensure!(by_id.len() == notes.len(), "duplicate imported note ID");
    for (id, edit) in edits {
        let index = *by_id.get(id).context("edit names an absent note")?;
        let fields = edit.as_object().context("edit is not an object")?;
        ensure!(!fields.is_empty(), "empty note edit");
        for (name, value) in fields {
            match name.as_str() {
                "start" | "end" => {
                    ensure!(
                        value.as_f64().is_some_and(f64::is_finite),
                        "invalid clock edit"
                    );
                }
                "pitch" => {
                    ensure!(
                        value.as_u64().is_some_and(|pitch| pitch <= 127),
                        "invalid pitch edit"
                    );
                }
                "lane" => {
                    ensure!(value.as_str().is_some_and(valid_lane), "invalid lane edit");
                }
                "lyric" | "review_note" | "phonetic_hint" => {
                    let text = value.as_str().context("non-string text edit")?;
                    ensure!(
                        text.len() <= 500 && (name != "lyric" || !text.is_empty()),
                        "invalid text edit"
                    );
                }
                _ => anyhow::bail!("unsupported score edit field {name}"),
            }
            notes[index][name] = value.clone();
        }
        notes[index]["review_state"] = json!("candidate");
    }
    notes.sort_by(|a, b| {
        a["start"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["start"].as_f64().unwrap())
            .then_with(|| a["id"].as_str().cmp(&b["id"].as_str()))
    });
    Ok(effective)
}

fn singer_free_ustx(session: &Value, score: &Value, candidate: &Value) -> Result<Value> {
    ensure!(
        score["unmapped_source_event_ids"]
            .as_array()
            .context("missing unmapped source events")?
            .is_empty(),
        "resolve unmapped source events before USTX export"
    );
    let edits = candidate["edits"]
        .as_object()
        .context("missing candidate edits")?;
    ensure!(
        !edits.values().any(|edit| !edit["phonetic_hint"].is_null()),
        "phonetic hints need singer-specific export; refusing to drop them"
    );
    let notes = score["notes"].as_array().unwrap();
    let mut lanes = Vec::<String>::new();
    for note in notes {
        let lane = field(note, "lane")?;
        if !lanes.iter().any(|other| other == lane) {
            lanes.push(lane.to_owned());
        }
    }
    let passage_start = number(&session["passage"], "start")?;
    let passage_ticks =
        ((number(&session["passage"], "end")? - passage_start) * 960.0).round_ties_even() as i64;
    let tracks = lanes
        .iter()
        .map(|lane| {
            json!({"singer":"","phonemizer":"","renderer_settings":{"renderer":"DIFFSINGER"},
                "track_name":format!("{lane} · {} · unselected",score["language"].as_str().unwrap()),
                "mute":false,"solo":false,"volume":0,"pan":0})
        })
        .collect::<Vec<_>>();
    let mut parts = Vec::new();
    for (lane_index, lane) in lanes.iter().enumerate() {
        let mut last_end = -1_i64;
        let mut rendered = Vec::new();
        for note in notes.iter().filter(|note| note["lane"] == *lane) {
            let (start, duration) = ustx_note_clock(note, passage_start)?;
            let end = start + duration;
            ensure!(
                start >= last_end && end > start,
                "overlapping or sub-tick notes in lane {lane}"
            );
            last_end = end;
            rendered.push(json!({"position":start,"duration":duration,
                "tone":note["pitch"],"lyric":note["lyric"],
                "pitch":{"data":[{"x":-40,"y":0,"shape":"io"},{"x":40,"y":0,"shape":"io"}],
                         "snap_first":true},
                "vibrato":{"length":0},"phoneme_expressions":[],"phoneme_overrides":[]}));
        }
        parts.push(json!({"duration":passage_ticks.max(last_end),
            "name":format!("{} {lane} draft",score["language"].as_str().unwrap()),
            "track_no":lane_index,"position":0,"notes":rendered}));
    }
    Ok(
        json!({"name":format!("{} · {} unselected draft",field(session,"title")?,field(score,"language")?),
        "comment":"PERFORM source-linked draft; pitches, roles, words, and singer unapproved",
        "ustx_version":"0.9","bpm":120,"beat_per_bar":4,"beat_unit":4,
        "time_signatures":[{"bar_position":0,"beat_per_bar":4,"beat_unit":4}],
        "tempos":[{"position":0,"bpm":120}],"tracks":tracks,"voice_parts":parts}),
    )
}

fn note_phrase(session: &Value, note: &Value) -> Result<(String, i64)> {
    let links = note["source_event_ids"]
        .as_array()
        .context("missing note source links")?;
    ensure!(!links.is_empty(), "boundary note has no source event");
    let mut phrase = None;
    for link in links {
        let id = link.as_str().context("invalid source link")?;
        let event = session["events"]
            .as_array()
            .context("missing source events")?
            .iter()
            .find(|event| event["id"] == id)
            .context("boundary note links an absent source event")?;
        let key = (
            field(event, "phrase_id")?.to_owned(),
            event["occurrence"].as_i64().context("missing occurrence")?,
        );
        ensure!(!key.0.is_empty(), "missing performed phrase");
        if let Some(previous) = &phrase {
            ensure!(previous == &key, "note crosses performed phrases");
        }
        phrase = Some(key);
    }
    phrase.context("missing note phrase")
}

fn shift_boundary_candidate(
    session: &Value,
    score: &Value,
    candidate: &Value,
    score_sha: &str,
    left_id: &str,
    delta_ms: i64,
    cache: &Path,
) -> Result<(Value, Value)> {
    ensure!(
        delta_ms != 0 && (-500..=500).contains(&delta_ms),
        "boundary shift must be 1–500 ms"
    );
    validate(session, score, cache)?;
    let effective = apply_candidate(score, candidate, score_sha)?;
    validate(session, &effective, cache)?;
    let notes = effective["notes"]
        .as_array()
        .context("missing effective notes")?;
    let left_index = notes
        .iter()
        .position(|note| note["id"] == left_id)
        .context("left note absent from effective score")?;
    let right = notes
        .get(left_index + 1)
        .context("left note has no successor")?;
    let left = &notes[left_index];
    ensure!(
        left["lane"] == right["lane"],
        "boundary crosses singer lanes"
    );
    ensure!(
        note_phrase(session, left)? == note_phrase(session, right)?,
        "boundary crosses performed phrases"
    );
    let old_boundary = number(left, "end")?;
    ensure!(
        (old_boundary - number(right, "start")?).abs() <= 0.002,
        "boundary has a rest or overlap; edit notes individually"
    );
    let shifted = ((old_boundary + delta_ms as f64 / 1000.0) * 1_000_000.0).round() / 1_000_000.0;
    ensure!(
        shifted - number(left, "start")? >= 0.08 && number(right, "end")? - shifted >= 0.08,
        "boundary shift makes a note shorter than 80 ms"
    );
    let right_id = field(right, "id")?.to_owned();
    let mut updated = candidate.clone();
    let edits = updated["edits"]
        .as_object_mut()
        .context("missing candidate edits")?;
    for (id, field_name) in [(left_id, "end"), (right_id.as_str(), "start")] {
        let entry = edits.entry(id).or_insert_with(|| json!({}));
        entry
            .as_object_mut()
            .context("note edit is not an object")?
            .insert(field_name.to_owned(), json!(shifted));
    }
    let after = apply_candidate(score, &updated, score_sha)?;
    validate(session, &after, cache)?;
    singer_free_ustx(session, &after, &updated)?;
    let detail = json!({"left_note_id":left_id,"right_note_id":right_id,
        "phrase_id":note_phrase(session,left)?.0,"occurrence":note_phrase(session,left)?.1,
        "old_boundary":old_boundary,"new_boundary":shifted,"delta_ms":delta_ms,
        "left_source_event_ids":left["source_event_ids"],
        "right_source_event_ids":right["source_event_ids"]});
    Ok((updated, detail))
}

pub fn shift_boundary(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 8,
        "usage: perform shift-boundary SESSION SCORE CANDIDATE LEFT_NOTE_ID DELTA_MS CACHE OUTPUT_DIR"
    );
    let session_path = Path::new(&args[1]);
    let score_path = Path::new(&args[2]);
    let candidate_path = Path::new(&args[3]);
    let cache = Path::new(&args[6]);
    let output = Path::new(&args[7]);
    ensure!(
        !output.exists(),
        "refusing to overwrite boundary candidate output"
    );
    let session_ref = cached_local(session_path, cache)?;
    let score_ref = cached_local(score_path, cache)?;
    let candidate_ref = cached_local(candidate_path, cache)?;
    let session = read_json(session_path)?;
    let score = read_json(score_path)?;
    let candidate = read_json(candidate_path)?;
    let delta_ms = args[5]
        .parse::<i64>()
        .context("invalid boundary delta ms")?;
    let (updated, detail) = shift_boundary_candidate(
        &session,
        &score,
        &candidate,
        field(&score_ref, "sha256")?,
        &args[4],
        delta_ms,
        cache,
    )?;
    fs::create_dir_all(output)?;
    let candidate_output = output.join("candidate.json");
    fs::write(
        &candidate_output,
        format!("{}\n", serde_json::to_string_pretty(&updated)?),
    )?;
    let updated_ref = cache_output(cache, &candidate_output)?;
    let receipt = json!({"schema":"perform.boundary-candidate-receipt.v1",
        "selection_state":"unselected-audition", "session":session_ref,
        "imported_score":score_ref,"input_candidate":candidate_ref,
        "output_candidate":updated_ref,"boundary":detail,
        "claim_boundary":"Timing candidate only; no lyric, score, singer or performance approval."});
    let receipt_output = output.join("receipt.json");
    fs::write(
        &receipt_output,
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    cache_output(cache, &receipt_output)?;
    println!("{}", receipt_output.display());
    Ok(())
}

pub fn prepare_score(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 6,
        "usage: perform prepare-score SESSION SCORE SCORE_CANDIDATE CACHE OUTPUT_DIR"
    );
    let session_path = Path::new(&args[1]);
    let score_path = Path::new(&args[2]);
    let candidate_path = Path::new(&args[3]);
    let cache = Path::new(&args[4]);
    let output = Path::new(&args[5]);
    ensure!(
        !output.exists(),
        "refusing to overwrite score preparation output"
    );
    let session_ref = cached_local(session_path, cache)?;
    let score_ref = cached_local(score_path, cache)?;
    let candidate_ref = cached_local(candidate_path, cache)?;
    let session = read_json(session_path)?;
    let score = read_json(score_path)?;
    let candidate = read_json(candidate_path)?;
    validate(&session, &score, cache)?;
    let effective = apply_candidate(&score, &candidate, field(&score_ref, "sha256")?)?;
    validate(&session, &effective, cache)?;
    let ustx = singer_free_ustx(&session, &effective, &candidate)?;
    fs::create_dir_all(output)?;
    let score_output = output.join("effective-score.json");
    fs::write(
        &score_output,
        format!("{}\n", serde_json::to_string_pretty(&effective)?),
    )?;
    let effective_ref = cache_output(cache, &score_output)?;
    let ustx_output = output.join("singer-free.ustx");
    fs::write(&ustx_output, serde_yaml::to_string(&ustx)?)?;
    let ustx_ref = cache_output(cache, &ustx_output)?;
    let receipt = json!({"schema":"perform.score-preparation-receipt.v1",
        "selection_state":"technical-audition-only","session":session_ref,
        "imported_score":score_ref,"score_candidate":candidate_ref,
        "effective_score":effective_ref,"singer_free_ustx":ustx_ref,
        "score_id":score["score_id"],"session_id":session["session_id"],
        "language":score["language"],"note_count":effective["notes"].as_array().unwrap().len(),
        "edited_note_count":candidate["edits"].as_object().unwrap().len(),
        "lane_count":ustx["tracks"].as_array().unwrap().len(),
        "claim_boundary":"Source-linked technical draft; no score, singer, phoneme or release approval."});
    let receipt_output = output.join("receipt.json");
    fs::write(
        &receipt_output,
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    cache_output(cache, &receipt_output)?;
    println!("{}", receipt_output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cache_fixture(root: &Path, bytes: &[u8]) -> Value {
        use sha2::{Digest, Sha256};
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = root
            .join("objects")
            .join("sha256")
            .join(&sha[..2])
            .join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn source_bound_edit_exports_two_lanes_and_rejects_lost_phonetics() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("perform-score-{}-{nonce}", std::process::id()));
        let cache = root.join("cache");
        fs::create_dir_all(&root).unwrap();
        let original = cache_fixture(&cache, b"synthetic original");
        let vocal = cache_fixture(&cache, b"synthetic vocal");
        let backing = cache_fixture(&cache, b"synthetic backing");
        let source_score = cache_fixture(&cache, b"synthetic score");
        let session = json!({"schema":"perform.song-session.v1","session_id":"synthetic",
            "title":"Synthetic","passage":{"start":0.0,"end":2.0},
            "sources":{"score":source_score,"original":original,"vocal":vocal,
                       "backing":backing},
            "events":[{"id":"e1"},{"id":"e2"},{"id":"e3"}]});
        let score = json!({"schema":"perform.performance-score.v1","score_id":"synthetic-es",
            "session_id":"synthetic","source_score_sha256":source_score["sha256"],
            "import_source":source_score,"language":"es","selection_state":"unselected-draft",
            "passage":session["passage"],"notes":[
                {"id":"n1","start":0.0,"end":0.3,"pitch":60,"lyric":"la",
                 "source_event_ids":["e1"],"lane":"male","review_state":"unreviewed"},
                {"id":"n2","start":0.3,"end":0.35,"pitch":62,"lyric":"de",
                 "source_event_ids":["e2"],"lane":"male","review_state":"unreviewed"},
                {"id":"n3","start":0.6,"end":0.9,"pitch":64,"lyric":"sol",
                 "source_event_ids":["e3"],"lane":"female","review_state":"unreviewed"}],
            "unmapped_source_event_ids":[]});
        validate(&session, &score, &cache).unwrap();
        let session_bytes = serde_json::to_vec(&session).unwrap();
        let score_bytes = serde_json::to_vec(&score).unwrap();
        let score_sha = cache_fixture(&cache, &score_bytes)["sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        let candidate = json!({"schema":"perform.performance-score-candidate.v1",
            "score_id":"synthetic-es","score_sha256":score_sha,
            "edits":{"n2":{"end":0.6,"review_note":"audition longer coda"}}});
        let candidate_bytes = serde_json::to_vec(&candidate).unwrap();
        cache_fixture(&cache, &session_bytes);
        cache_fixture(&cache, &candidate_bytes);
        let session_path = root.join("session.json");
        let score_path = root.join("score.json");
        let candidate_path = root.join("candidate.json");
        fs::write(&session_path, session_bytes).unwrap();
        fs::write(&score_path, score_bytes).unwrap();
        fs::write(&candidate_path, candidate_bytes).unwrap();
        let output = root.join("out");
        let args = vec![
            "prepare-score".to_owned(),
            session_path.display().to_string(),
            score_path.display().to_string(),
            candidate_path.display().to_string(),
            cache.display().to_string(),
            output.display().to_string(),
        ];
        prepare_score(&args).unwrap();
        let effective = read_json(&output.join("effective-score.json")).unwrap();
        assert_eq!(effective["notes"][1]["end"], 0.6);
        assert_eq!(effective["notes"][1]["review_state"], "candidate");
        assert_eq!(effective["notes"][0]["review_state"], "unreviewed");
        let ustx: Value =
            serde_yaml::from_str(&fs::read_to_string(output.join("singer-free.ustx")).unwrap())
                .unwrap();
        assert_eq!(ustx["tracks"].as_array().unwrap().len(), 2);
        assert_eq!(ustx["voice_parts"][0]["notes"][1]["duration"], 288);
        assert_eq!(ustx["voice_parts"][1]["notes"][0]["position"], 576);
        assert!(prepare_score(&args).is_err());
        let mut phonetic = candidate.clone();
        phonetic["edits"]["n2"]["phonetic_hint"] = json!("d e");
        let effective = apply_candidate(&score, &phonetic, &score_sha).unwrap();
        assert!(singer_free_ustx(&session, &effective, &phonetic).is_err());
        let mut overlap = candidate.clone();
        overlap["edits"]["n2"]["start"] = json!(0.2);
        let effective = apply_candidate(&score, &overlap, &score_sha).unwrap();
        validate(&session, &effective, &cache).unwrap();
        assert!(singer_free_ustx(&session, &effective, &overlap).is_err());
        let mut wrong_hash = candidate;
        wrong_hash["score_sha256"] = json!("0".repeat(64));
        assert!(apply_candidate(&score, &wrong_hash, &score_sha).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn boundary_shift_keeps_phrase_span_and_rejects_crossing_or_short_notes() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("perform-boundary-{}-{nonce}", std::process::id()));
        let cache = root.join("cache");
        let original = cache_fixture(&cache, b"original");
        let vocal = cache_fixture(&cache, b"vocal");
        let backing = cache_fixture(&cache, b"backing");
        let source_score = cache_fixture(&cache, b"score");
        let session = json!({"schema":"perform.song-session.v1","session_id":"boundary-fixture",
            "title":"Boundary fixture","passage":{"start":0.0,"end":2.0},
            "sources":{"score":source_score,"original":original,"vocal":vocal,"backing":backing},
            "events":[{"id":"e1","phrase_id":"line-1","occurrence":1},
                      {"id":"e2","phrase_id":"line-1","occurrence":1},
                      {"id":"e3","phrase_id":"line-2","occurrence":1}]});
        let score = json!({"schema":"perform.performance-score.v1","score_id":"boundary-score",
            "session_id":"boundary-fixture","source_score_sha256":source_score["sha256"],
            "import_source":source_score,"language":"en","selection_state":"unselected-draft",
            "passage":session["passage"],"notes":[
                {"id":"n1","start":0.0,"end":0.11,"pitch":60,"lyric":"chance",
                 "source_event_ids":["e1"],"lane":"male","review_state":"unreviewed"},
                {"id":"n2","start":0.11,"end":0.6,"pitch":60,"lyric":"+",
                 "source_event_ids":["e2"],"lane":"male","review_state":"unreviewed"},
                {"id":"n3","start":0.6,"end":1.0,"pitch":62,"lyric":"of",
                 "source_event_ids":["e3"],"lane":"male","review_state":"unreviewed"}],
            "unmapped_source_event_ids":[]});
        let score_sha = cache_fixture(&cache, &serde_json::to_vec(&score).unwrap())["sha256"]
            .as_str()
            .unwrap()
            .to_owned();
        let candidate = json!({"schema":"perform.performance-score-candidate.v1",
            "score_id":"boundary-score","score_sha256":score_sha,"edits":{}});
        let (shifted, detail) =
            shift_boundary_candidate(&session, &score, &candidate, &score_sha, "n1", 120, &cache)
                .unwrap();
        assert_eq!(shifted["edits"]["n1"]["end"], 0.23);
        assert_eq!(shifted["edits"]["n2"]["start"], 0.23);
        assert_eq!(detail["right_note_id"], "n2");
        let effective = apply_candidate(&score, &shifted, &score_sha).unwrap();
        assert_eq!(effective["notes"][1]["end"], 0.6);
        assert!(
            shift_boundary_candidate(&session, &score, &candidate, &score_sha, "n1", -40, &cache)
                .is_err()
        );
        assert!(
            shift_boundary_candidate(&session, &score, &candidate, &score_sha, "n2", 100, &cache)
                .is_err()
        );
        assert!(
            shift_boundary_candidate(&session, &score, &candidate, "wrong", "n1", 120, &cache)
                .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
}
