//! Bounded phrase comparison: two local pitch methods, draft notes, original mix.

use crate::{asset_path, digest, field, pitch::read_mono, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    Some(if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    })
}

fn robust_center(values: &[f64]) -> Option<(f64, f64)> {
    if values.len() < 3 {
        return None;
    }
    let center = median(values.to_vec())?;
    let mad = median(values.iter().map(|v| (v - center).abs()).collect())?;
    Some((center, mad))
}

fn check_form_window(
    window_start: f64,
    window_end: f64,
    form_start: f64,
    form_end: f64,
) -> Result<()> {
    ensure!(form_end > form_start, "invalid human form phrase clock");
    ensure!(
        form_start >= window_start && form_end <= window_end,
        "human form phrase extends outside proof window"
    );
    Ok(())
}

fn rms(samples: &[f64], sample_rate: u32, origin: f64, start: f64, end: f64) -> Option<f64> {
    if end <= start || start < origin {
        return None;
    }
    let a = ((start - origin) * sample_rate as f64).floor() as usize;
    let b = ((end - origin) * sample_rate as f64).ceil() as usize;
    if a >= b || b > samples.len() {
        return None;
    }
    Some((samples[a..b].iter().map(|v| v * v).sum::<f64>() / (b - a) as f64).sqrt())
}

fn original_window(ffmpeg: &Path, original: &Path, start: f64, end: f64) -> Result<Vec<f64>> {
    let process = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-i"])
        .arg(original)
        .arg("-ss")
        .arg(format!("{start:.6}"))
        .arg("-t")
        .arg(format!("{:.6}", end - start))
        .args(["-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "pipe:1"])
        .output()
        .with_context(|| format!("run {}", ffmpeg.display()))?;
    ensure!(
        process.status.success(),
        "original mix decode failed: {}",
        String::from_utf8_lossy(&process.stderr)
    );
    ensure!(
        process.stdout.len() % 4 == 0,
        "invalid float PCM byte count"
    );
    let samples = process
        .stdout
        .chunks_exact(4)
        .map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()) as f64)
        .collect::<Vec<_>>();
    ensure!(
        samples.len() >= ((end - start - 0.05) * 16_000.0) as usize,
        "original mix decode is too short"
    );
    Ok(samples)
}

fn check_track(
    track: &Value,
    session: &Value,
    session_sha: &str,
    score_sha: &str,
    method: &str,
) -> Result<(f64, f64)> {
    ensure!(
        field(track, "schema")? == "perform.frame-pitch-track.v1"
            && field(track, "selection_state")? == "machine-evidence-only",
        "wrong pitch track schema/state"
    );
    ensure!(
        field(track, "session_sha256")? == session_sha
            && field(track, "score_sha256")? == score_sha
            && field(&track["source_vocal"], "sha256")?
                == field(&session["sources"]["vocal"], "sha256")?,
        "pitch track source hashes differ"
    );
    ensure!(
        field(track, "method")?.starts_with(method),
        "wrong pitch method"
    );
    let start = track["window"]["start"]
        .as_f64()
        .context("missing track start")?;
    let end = track["window"]["end"]
        .as_f64()
        .context("missing track end")?;
    ensure!(
        start.is_finite() && end.is_finite() && end > start,
        "invalid track window"
    );
    let frames = track["frames"].as_array().context("track frames missing")?;
    ensure!(frames.len() > 10, "pitch track too short");
    let mut previous = start - 0.02;
    for frame in frames {
        let t = frame["time"].as_f64().context("frame time missing")?;
        ensure!(
            t > previous && t >= start - 0.02 && t <= end + 0.02,
            "pitch frame clock invalid"
        );
        previous = t;
    }
    Ok((start, end))
}

fn compare(
    session: &Value,
    score: &Value,
    pyin: &Value,
    crepe: &Value,
    phone_ledger: &Value,
    human_form: &Value,
    session_sha: &str,
    score_sha: &str,
    pyin_sha: &str,
    crepe_sha: &str,
    phone_sha: &str,
    human_form_sha: &str,
    ffmpeg_sha: &str,
    original: &[f64],
    vocal: &[f64],
    vocal_rate: u32,
) -> Result<Value> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1"
            && field(score, "schema")? == "perform.performance-score.v1"
            && field(session, "session_id")? == field(score, "session_id")?,
        "session/score mismatch"
    );
    ensure!(
        field(phone_ledger, "schema")?.contains("occurrence-syllable-timing-ledger"),
        "unsupported phone alignment schema"
    );
    let words = phone_ledger["performed"]["words"]
        .as_array()
        .context("phone words missing")?;
    let by_word = words
        .iter()
        .map(|word| Ok((field(word, "word_id")?, word)))
        .collect::<Result<HashMap<_, _>>>()?;
    let occurrences = human_form["performed_occurrences"]
        .as_array()
        .context("human reviewed occurrence form missing")?;
    ensure!(!occurrences.is_empty(), "human form is empty");
    let (start, end) = check_track(pyin, session, session_sha, score_sha, "pYIN")?;
    let (other_start, other_end) =
        check_track(crepe, session, session_sha, score_sha, "torchcrepe")?;
    ensure!(
        (start - other_start).abs() < 0.000_001 && (end - other_end).abs() < 0.000_001,
        "pitch tracks cover different windows"
    );
    let score_notes = score["notes"].as_array().context("score notes missing")?;
    let pframes = pyin["frames"].as_array().unwrap();
    let cframes = crepe["frames"].as_array().unwrap();
    let mut notes = Vec::new();
    for note in score_notes {
        let nstart = note["start"].as_f64().context("note start missing")?;
        let nend = note["end"].as_f64().context("note end missing")?;
        if nend <= start || nstart >= end {
            continue;
        }
        ensure!(
            nstart >= start && nend <= end && nend > nstart,
            "partial note in proof window"
        );
        let margin = ((nend - nstart) * 0.15).min(0.025);
        let from = nstart + margin;
        let to = nend - margin;
        let pvals = pframes
            .iter()
            .filter(|f| {
                f["time"].as_f64().is_some_and(|t| t >= from && t < to)
                    && f["voiced"] == true
                    && f["voiced_probability"].as_f64().is_some_and(|p| p >= 0.7)
            })
            .filter_map(|f| f["midi"].as_f64())
            .collect::<Vec<_>>();
        let cvals = cframes
            .iter()
            .filter(|f| {
                f["time"].as_f64().is_some_and(|t| t >= from && t < to) && f["usable"] == true
            })
            .filter_map(|f| f["midi"].as_f64())
            .collect::<Vec<_>>();
        let p = robust_center(&pvals);
        let c = robust_center(&cvals);
        let agreement = match (p, c) {
            (Some((pm, pd)), Some((cm, cd)))
                if pd <= 1.5 && cd <= 1.5 && (pm - cm).abs() <= 0.75 =>
            {
                Some((pm + cm) / 2.0)
            }
            _ => None,
        };
        let written = note["pitch"].as_i64().context("score pitch missing")?;
        let word_id = field(note, "source_word_id")?;
        let word = by_word
            .get(word_id)
            .with_context(|| format!("missing phone word {word_id}"))?;
        let phones = word["phones"].as_array().context("word phones missing")?;
        let overlapping = phones
            .iter()
            .filter(|phone| {
                phone["start"].as_f64().is_some_and(|v| v < nend)
                    && phone["end"].as_f64().is_some_and(|v| v > nstart)
            })
            .map(|phone| {
                json!({"label":phone["label"],"start":phone["start"],
                             "end":phone["end"]})
            })
            .collect::<Vec<_>>();
        let status = if let Some(source) = agreement {
            if (written as f64 - source).abs() >= 3.0 {
                "concordant-register-review"
            } else if (written as f64 - source).abs() <= 1.0 {
                "concordant-near-draft"
            } else {
                "concordant-pitch-review"
            }
        } else if p.is_some() && c.is_some() {
            "method-conflict-or-unstable"
        } else {
            "insufficient-frame-evidence"
        };
        notes.push(
            json!({"note_id":field(note,"id")?,"source_event_ids":note["source_event_ids"],
            "lyric":field(note,"lyric")?,"start":nstart,"end":nend,
            "source_line_id":note["source_line_id"],"source_occurrence":note["source_occurrence"],
            "written_pitch_midi":written,"pyin_median_midi":p.map(|x|x.0),
            "pyin_mad_semitones":p.map(|x|x.1),"pyin_voiced_frames":pvals.len(),
            "crepe_median_midi":c.map(|x|x.0),"crepe_mad_semitones":c.map(|x|x.1),
            "crepe_usable_frames":cvals.len(),"method_agreement_midi":agreement,
            "listening_pitch_hypothesis_midi":agreement.map(f64::round).map(|v|v as i64),
            "status":status,"original_mix_rms":rms(original,16_000,start,nstart,nend),
            "isolated_vocal_rms":rms(vocal,vocal_rate,0.0,nstart,nend),
            "phone_alignment_word_id":word_id,"overlapping_phone_candidates":overlapping,
            "boundary_state":"score clock derives from the same phone timing layer; no independent onset confirmation"}),
        );
    }
    ensure!(!notes.is_empty(), "proof window contains no score notes");
    notes.sort_by(|a, b| {
        a["start"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["start"].as_f64().unwrap())
    });
    let mut phrase_notes: BTreeMap<(i64, i64), Vec<&Value>> = BTreeMap::new();
    for note in &notes {
        if let (Some(line), Some(occurrence)) = (
            note["source_line_id"].as_i64(),
            note["source_occurrence"].as_i64(),
        ) {
            phrase_notes
                .entry((line, occurrence))
                .or_default()
                .push(note);
        }
    }
    let mut phrase_clocks = Vec::new();
    for ((line, occurrence), members) in phrase_notes {
        let human = occurrences
            .iter()
            .find(|row| {
                row["canonical_line"].as_i64() == Some(line)
                    && row["canonical_occurrence"].as_i64() == Some(occurrence)
            })
            .with_context(|| format!("human form missing line {line} occurrence {occurrence}"))?;
        let human_start = human["start"]
            .as_f64()
            .context("human form start missing")?;
        let human_end = human["end"].as_f64().context("human form end missing")?;
        check_form_window(start, end, human_start, human_end)?;
        let score_start = members
            .iter()
            .filter_map(|n| n["start"].as_f64())
            .fold(f64::INFINITY, f64::min);
        let score_end = members
            .iter()
            .filter_map(|n| n["end"].as_f64())
            .fold(f64::NEG_INFINITY, f64::max);
        ensure!(
            human_end > human_start && score_end > score_start,
            "invalid phrase clocks"
        );
        let tail_start = score_end.min(human_end);
        let tail_end = score_end.max(human_end);
        let p_tail = pframes
            .iter()
            .filter(|f| {
                f["time"]
                    .as_f64()
                    .is_some_and(|t| t >= tail_start && t < tail_end)
            })
            .collect::<Vec<_>>();
        let c_tail = cframes
            .iter()
            .filter(|f| {
                f["time"]
                    .as_f64()
                    .is_some_and(|t| t >= tail_start && t < tail_end)
            })
            .collect::<Vec<_>>();
        phrase_clocks.push(json!({"line":line,"occurrence":occurrence,
            "human_occurrence_id":human["occurrence_id"],
            "human_form_start":human_start,"human_form_end":human_end,
            "human_form_timing_status":human["timing_status"],
            "score_notes_start":score_start,"score_notes_end":score_end,
            "start_difference_score_minus_form_seconds":score_start-human_start,
            "end_difference_score_minus_form_seconds":score_end-human_end,
            "tail_between_end_clocks":{"start":tail_start,"end":tail_end,
                "isolated_vocal_rms":rms(vocal,vocal_rate,0.0,tail_start,tail_end),
                "original_mix_rms":rms(original,16_000,start,tail_start,tail_end),
                "pyin_voiced_fraction":if p_tail.is_empty(){None}else{Some(p_tail.iter().filter(|f|
                    f["voiced"]==true && f["voiced_probability"].as_f64().is_some_and(|v|v>=0.7)).count() as f64/p_tail.len() as f64)},
                "crepe_usable_fraction":if c_tail.is_empty(){None}else{Some(c_tail.iter().filter(|f|
                    f["usable"]==true).count() as f64/c_tail.len() as f64)}},
            "interpretation":"clock discrepancy for review; human form timing and score/phone timing are both candidates"}));
    }
    let mut gaps = Vec::new();
    for pair in notes.windows(2) {
        let a = pair[0]["end"].as_f64().unwrap();
        let b = pair[1]["start"].as_f64().unwrap();
        if b - a < 0.03 {
            continue;
        }
        let p_total = pframes
            .iter()
            .filter(|f| f["time"].as_f64().is_some_and(|t| t >= a && t < b))
            .count();
        let p_voiced = pframes
            .iter()
            .filter(|f| {
                f["time"].as_f64().is_some_and(|t| t >= a && t < b)
                    && f["voiced"] == true
                    && f["voiced_probability"].as_f64().is_some_and(|p| p >= 0.7)
            })
            .count();
        let c_total = cframes
            .iter()
            .filter(|f| f["time"].as_f64().is_some_and(|t| t >= a && t < b))
            .count();
        let c_usable = cframes
            .iter()
            .filter(|f| f["time"].as_f64().is_some_and(|t| t >= a && t < b) && f["usable"] == true)
            .count();
        let phone_covered = words
            .iter()
            .flat_map(|word| word["phones"].as_array().into_iter().flatten())
            .filter_map(|phone| Some((phone["start"].as_f64()?, phone["end"].as_f64()?)))
            .map(|(s, e)| (e.min(b) - s.max(a)).max(0.0))
            .sum::<f64>();
        let p_fraction = if p_total > 0 {
            Some(p_voiced as f64 / p_total as f64)
        } else {
            None
        };
        let c_fraction = if c_total > 0 {
            Some(c_usable as f64 / c_total as f64)
        } else {
            None
        };
        let review_hint = match (p_fraction, c_fraction) {
            (Some(p), Some(c)) if p > 0.8 && c > 0.5 => {
                "check-unmodeled-vocal-continuation-or-score-boundary"
            }
            (Some(p), Some(c)) if p < 0.3 && c < 0.3 => {
                "listen-for-breath-rest-or-instrumental-break"
            }
            _ => "listen-and-inspect-phone-boundaries",
        };
        gaps.push(json!({"start":a,"end":b,"duration_seconds":b-a,
            "before_note_id":pair[0]["note_id"],"after_note_id":pair[1]["note_id"],
            "pyin_voiced_fraction":p_fraction,
            "crepe_usable_fraction":c_fraction,
            "original_mix_rms":rms(original,16_000,start,a,b),
            "isolated_vocal_rms":rms(vocal,vocal_rate,0.0,a,b),
            "phone_candidate_coverage_seconds":phone_covered,
            "classification":"unresolved","review_hint":review_hint,
            "evidence_limit":"Original mix energy includes accompaniment; voicing models share the isolated stem; score clock derives from this same phone candidate."}));
    }
    let concordant = notes
        .iter()
        .filter(|n| {
            n["status"] == "concordant-register-review"
                || n["status"] == "concordant-near-draft"
                || n["status"] == "concordant-pitch-review"
        })
        .count();
    let conflicts = notes
        .iter()
        .filter(|n| n["status"] == "method-conflict-or-unstable")
        .count();
    Ok(
        json!({"schema":"perform.phrase-pitch-proof.v1","selection_state":"unselected-technical-review",
        "session_id":field(session,"session_id")?,"language":field(score,"language")?,
        "session_sha256":session_sha,"score_sha256":score_sha,
        "pyin_track_sha256":pyin_sha,"crepe_track_sha256":crepe_sha,
        "phone_alignment_sha256":phone_sha,
        "human_form_sha256":human_form_sha,
        "source_vocal":session["sources"]["vocal"],"original_mix":session["sources"]["original"],
        "ffmpeg_sha256":ffmpeg_sha,"window":{"start":start,"end":end},
        "comparison_rule":"central note window; >=3 frames/method; pYIN voiced posterior >=0.7; CREPE periodicity >=0.5 and RMS >=0.005; both MAD <=1.5 and medians <=0.75 semitone apart",
        "summary":{"notes":notes.len(),"concordant":concordant,"method_conflicts":conflicts,
                   "gaps":gaps.len(),"phrase_clocks":phrase_clocks.len()},
        "limits":["Both pitch methods observe the same separated vocal and may share stem errors.",
                  "Original-mix RMS is musical context, not singer-isolated pitch evidence.",
                  "The score clock was derived from the phone ledger, so its matching boundaries are not independent confirmation.",
                  "No score pitch, timing, lyric, singer role or take is selected."],
        "notes":notes,"gaps":gaps,"phrase_clocks":phrase_clocks}),
    )
}

pub fn compare_phrase(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 10,
        "usage: perform compare-phrase SESSION SCORE PYIN_TRACK CREPE_TRACK PHONE_LEDGER HUMAN_FORM CACHE FFMPEG OUTPUT"
    );
    let inputs = args[1..=6].iter().map(Path::new).collect::<Vec<_>>();
    let cache = Path::new(&args[7]);
    let ffmpeg = Path::new(&args[8]);
    let output = Path::new(&args[9]);
    ensure!(!output.exists(), "refusing to overwrite phrase proof");
    let docs = inputs
        .iter()
        .map(|p| read_json(p))
        .collect::<Result<Vec<_>>>()?;
    let shas = inputs
        .iter()
        .map(|p| digest(p))
        .collect::<Result<Vec<_>>>()?;
    for (path, sha) in inputs.iter().zip(&shas) {
        asset_path(
            cache,
            &json!({"sha256":sha,"cache_uri":format!("cache://sha256/{sha}"),
                                  "bytes":fs::metadata(path)?.len()}),
        )?;
    }
    let vocal_path = asset_path(cache, &docs[0]["sources"]["vocal"])?;
    let original_path = asset_path(cache, &docs[0]["sources"]["original"])?;
    let phone_sha = &shas[4];
    let phone_is_bound = docs[0]["sources"]
        .as_object()
        .context("session sources missing")?
        .values()
        .any(|asset| asset["sha256"].as_str() == Some(phone_sha));
    ensure!(
        phone_is_bound,
        "phone ledger is not bound to this song session"
    );
    let phone_ledger = &docs[4];
    ensure!(ffmpeg.is_file(), "FFmpeg executable missing");
    let ffmpeg_sha = digest(ffmpeg)?;
    let start = docs[2]["window"]["start"]
        .as_f64()
        .context("missing start")?;
    let end = docs[2]["window"]["end"].as_f64().context("missing end")?;
    ensure!(
        end > start && end - start <= 30.0,
        "invalid bounded proof window"
    );
    let original = original_window(ffmpeg, &original_path, start, end)?;
    let (rate, vocal) = read_mono(&vocal_path)?;
    let proof = compare(
        &docs[0],
        &docs[1],
        &docs[2],
        &docs[3],
        phone_ledger,
        &docs[5],
        &shas[0],
        &shas[1],
        &shas[2],
        &shas[3],
        phone_sha,
        &shas[5],
        &ffmpeg_sha,
        &original,
        &vocal,
        rate,
    )?;
    fs::create_dir_all(output.parent().context("output has no parent")?)?;
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&proof)?),
    )?;
    println!(
        "{} notes; {} concordant; {} conflicts; {} unresolved gaps",
        proof["summary"]["notes"],
        proof["summary"]["concordant"],
        proof["summary"]["method_conflicts"],
        proof["summary"]["gaps"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn robust_pitch_requires_multiple_consistent_frames() {
        assert!(robust_center(&[55.0, 55.1]).is_none());
        assert_eq!(robust_center(&[55.0, 55.0, 55.1, 67.0]).unwrap().0, 55.05);
        assert!(robust_center(&[54.0, 59.0, 67.0]).unwrap().1 > 1.5);
    }

    #[test]
    fn phrase_tail_requires_full_window_coverage() {
        assert!(check_form_window(29.5, 36.005, 32.382, 36.002).is_ok());
        assert!(check_form_window(29.5, 35.0, 32.382, 36.002).is_err());
    }
}
