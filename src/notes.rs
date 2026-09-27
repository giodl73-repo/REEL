//! Score-linked review queue from an existing pitch screen. No score is changed.

use crate::{asset_path, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

const ENERGY_BIN_SECONDS: f64 = 0.01;

struct Energy {
    bins: Vec<f64>,
}

impl Energy {
    fn from_wav(path: &Path) -> Result<Self> {
        let mut reader = hound::WavReader::open(path)?;
        let spec = reader.spec();
        ensure!(
            spec.sample_rate > 0 && (1..=2).contains(&spec.channels),
            "unsupported vocal WAV format"
        );
        let samples_per_bin = ((spec.sample_rate as f64 * ENERGY_BIN_SECONDS).round() as usize)
            * spec.channels as usize;
        ensure!(samples_per_bin > 0, "invalid vocal WAV sample rate");
        let mut bins = Vec::new();
        let mut sum = 0.0;
        let mut count = 0;
        let mut append = |sample: f64| {
            sum += sample * sample;
            count += 1;
            if count == samples_per_bin {
                bins.push((sum / count as f64).sqrt());
                sum = 0.0;
                count = 0;
            }
        };
        match spec.sample_format {
            hound::SampleFormat::Float if spec.bits_per_sample == 32 => {
                for sample in reader.samples::<f32>() {
                    append(sample? as f64);
                }
            }
            hound::SampleFormat::Int if spec.bits_per_sample <= 16 => {
                let scale = 2_f64.powi(spec.bits_per_sample as i32 - 1);
                for sample in reader.samples::<i16>() {
                    append(sample? as f64 / scale);
                }
            }
            hound::SampleFormat::Int if spec.bits_per_sample <= 32 => {
                let scale = 2_f64.powi(spec.bits_per_sample as i32 - 1);
                for sample in reader.samples::<i32>() {
                    append(sample? as f64 / scale);
                }
            }
            _ => anyhow::bail!("unsupported vocal WAV sample encoding"),
        }
        if count > 0 {
            bins.push((sum / count as f64).sqrt());
        }
        ensure!(!bins.is_empty(), "empty vocal WAV");
        Ok(Self { bins })
    }

    fn rms(&self, start: f64, end: f64) -> Option<f64> {
        if end <= start || start < 0.0 {
            return None;
        }
        let first = (start / ENERGY_BIN_SECONDS).floor() as usize;
        let last = ((end / ENERGY_BIN_SECONDS).ceil() as usize).min(self.bins.len());
        if first >= last {
            return None;
        }
        Some(
            (self.bins[first..last].iter().map(|v| v * v).sum::<f64>() / (last - first) as f64)
                .sqrt(),
        )
    }
}

fn number(value: &Value, key: &str) -> Result<f64> {
    let n = value[key]
        .as_f64()
        .with_context(|| format!("missing {key}"))?;
    ensure!(n.is_finite(), "nonfinite {key}");
    Ok(n)
}

fn links(value: &Value) -> Result<Vec<&str>> {
    value["source_event_ids"]
        .as_array()
        .context("missing source event links")?
        .iter()
        .map(|v| v.as_str().context("invalid source event ID"))
        .collect()
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    Some(if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    })
}

fn make_queue(
    session: &Value,
    score: &Value,
    audit: &Value,
    session_sha: &str,
    score_sha: &str,
    audit_sha: &str,
    energy: Option<&Energy>,
) -> Result<Value> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1",
        "wrong session schema"
    );
    ensure!(
        field(score, "schema")? == "perform.performance-score.v1",
        "wrong score schema"
    );
    ensure!(
        field(audit, "schema")? == "perform.source-pitch-audit.v1",
        "wrong pitch audit schema"
    );
    let session_id = field(session, "session_id")?;
    ensure!(
        field(score, "session_id")? == session_id && field(audit, "session_id")? == session_id,
        "session IDs differ"
    );
    ensure!(
        field(audit, "session_sha256")? == session_sha
            && field(&audit["performance_score"], "sha256")? == score_sha,
        "pitch audit does not pin exact session and score"
    );
    ensure!(
        field(&audit["source_vocal"], "sha256")? == field(&session["sources"]["vocal"], "sha256")?,
        "pitch audit vocal differs"
    );
    ensure!(
        field(score, "language")? == field(audit, "language")?,
        "language differs"
    );
    ensure!(
        field(audit, "selection_state")? == "machine-screen-only",
        "audit selection state changed"
    );
    let events = session["events"]
        .as_array()
        .context("session events missing")?;
    let event_ids: HashSet<&str> = events
        .iter()
        .map(|v| field(v, "id"))
        .collect::<Result<_>>()?;
    let source_notes = score["notes"].as_array().context("score notes missing")?;
    let audit_notes = audit["notes"].as_array().context("audit notes missing")?;
    ensure!(
        !source_notes.is_empty() && source_notes.len() == audit_notes.len(),
        "note counts differ"
    );
    let mut by_id = HashMap::new();
    for observation in audit_notes {
        let id = field(observation, "note_id")?;
        ensure!(
            by_id.insert(id, observation).is_none(),
            "duplicate audit note ID"
        );
    }
    let mut seen = HashSet::new();
    let mut grouped: BTreeMap<(i64, i64), Vec<Value>> = BTreeMap::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for note in source_notes {
        let id = field(note, "id")?;
        ensure!(seen.insert(id), "duplicate score note ID");
        let observation = *by_id
            .get(id)
            .with_context(|| format!("missing audit note {id}"))?;
        let score_links = links(note)?;
        ensure!(
            !score_links.is_empty()
                && score_links == links(observation)?
                && score_links.iter().all(|id| event_ids.contains(id)),
            "source links differ or are missing"
        );
        let start = number(note, "start")?;
        let end = number(note, "end")?;
        ensure!(
            start >= 0.0
                && end > start
                && (start - number(observation, "start")?).abs() < 0.000_001
                && (end - number(observation, "end")?).abs() < 0.000_001,
            "audit note clock differs"
        );
        let written = note["pitch"].as_i64().context("missing written pitch")?;
        ensure!(
            observation["score_pitch_midi"].as_i64() == Some(written),
            "audit pitch differs"
        );
        let status = field(observation, "status")?;
        ensure!(
            matches!(
                status,
                "register-disagreement-review"
                    | "screened"
                    | "unstable-f0"
                    | "low-energy"
                    | "short-window"
            ),
            "unsupported audit status"
        );
        *counts.entry(status.to_owned()).or_default() += 1;
        let stable = matches!(status, "register-disagreement-review" | "screened");
        let acoustic = observation["source_pitch_midi_yin"].as_f64();
        let spread = match (
            observation["source_pitch_20th_midi_yin"].as_f64(),
            observation["source_pitch_80th_midi_yin"].as_f64(),
        ) {
            (Some(lo), Some(hi)) if lo.is_finite() && hi.is_finite() && hi >= lo => Some(hi - lo),
            _ => None,
        };
        let supported = stable
            && acoustic.is_some_and(f64::is_finite)
            && spread.is_some_and(|v| v <= 1.5)
            && end - start >= 0.08;
        let hypotheses = if supported {
            let rounded = acoustic.unwrap().round() as i64;
            vec![
                json!({"kind":"written","midi":written}),
                json!({"kind":"acoustic-rounded","midi":rounded}),
                json!({"kind":"acoustic-octave-down","midi":rounded-12}),
                json!({"kind":"acoustic-octave-up","midi":rounded+12}),
                json!({"kind":"unknown","midi":null}),
            ]
        } else {
            vec![
                json!({"kind":"written","midi":written}),
                json!({"kind":"unknown","midi":null}),
            ]
        };
        // The imported score can explicitly leave a line unmapped. Preserve it
        // as its own review group rather than inventing a canonical line.
        let line = note["source_line_id"].as_i64().unwrap_or(0);
        let occurrence = note["source_occurrence"]
            .as_i64()
            .context("missing occurrence")?;
        ensure!(line >= 0 && occurrence > 0, "invalid phrase key");
        grouped.entry((line, occurrence)).or_default().push(json!({
            "note_id":id, "source_event_ids":score_links, "start":start, "end":end,
            "lyric":field(note,"lyric")?, "written_pitch_midi":written,
            "audit_status":status, "acoustic_midi_yin":acoustic, "acoustic_spread_semitones":spread,
            "pitch_evidence":"single-source-yin-screen; no voicing probability or independent confirmation",
            "boundary_evidence":"imported score boundary; not measured from source onset",
            "hypotheses":hypotheses, "recommended_action":if supported {"listen-and-compare"} else {"measure-again-or-listen"}
        }));
    }
    ensure!(seen.len() == by_id.len(), "audit contains unknown notes");
    let mut phrases = Vec::new();
    let mut gap_count = 0;
    for ((line, occurrence), mut notes) in grouped {
        notes.sort_by(|a, b| {
            a["start"]
                .as_f64()
                .unwrap()
                .total_cmp(&b["start"].as_f64().unwrap())
        });
        let offsets: Vec<f64> = notes
            .iter()
            .filter(|n| n["recommended_action"] == "listen-and-compare")
            .filter_map(|n| {
                Some(n["written_pitch_midi"].as_f64()? - n["acoustic_midi_yin"].as_f64()?)
            })
            .collect();
        let center = median(offsets.clone());
        let mad = center.and_then(|c| median(offsets.iter().map(|v| (v - c).abs()).collect()));
        let cluster = if offsets.len() >= 3 && mad.is_some_and(|v| v <= 0.75) {
            json!({"kind":"coherent-register-offset-to-review", "median_semitones":center,
                   "median_absolute_deviation":mad, "supporting_notes":offsets.len()})
        } else {
            json!({"kind":"mixed-or-insufficient", "median_semitones":center,
                       "median_absolute_deviation":mad, "supporting_notes":offsets.len()})
        };
        let mut gaps = Vec::new();
        for pair in notes.windows(2) {
            let duration = pair[1]["start"].as_f64().unwrap() - pair[0]["end"].as_f64().unwrap();
            if duration > 0.03 {
                let gap_start = pair[0]["end"].as_f64().unwrap();
                let gap_end = pair[1]["start"].as_f64().unwrap();
                let gap_rms = energy.and_then(|e| e.rms(gap_start, gap_end));
                let before_rms = energy.and_then(|e| e.rms((gap_start - 0.08).max(0.0), gap_start));
                let after_rms = energy.and_then(|e| e.rms(gap_end, gap_end + 0.08));
                let relative = match (gap_rms, before_rms, after_rms) {
                    (Some(g), Some(b), Some(a)) if b > 0.0 || a > 0.0 => {
                        Some(g / ((b + a) / 2.0).max(0.000_001))
                    }
                    _ => None,
                };
                let energy_pattern = match relative {
                    Some(v) if v < 0.25 => "low-relative-vocal-energy",
                    Some(_) => "vocal-energy-present",
                    None => "unmeasured",
                };
                gaps.push(json!({"start":pair[0]["end"],"end":pair[1]["start"],
                    "duration_seconds":duration,"classification":"unresolved",
                    "alternatives":["rest","breath","consonant-closure","stem-dropout","unpitched-vocal"],
                    "isolated_vocal_rms":gap_rms,"before_vocal_rms":before_rms,
                    "after_vocal_rms":after_rms,"relative_vocal_energy":relative,
                    "energy_pattern":energy_pattern,
                    "evidence_limit":"10ms RMS bins from isolated vocal; original mix and phone boundaries not compared; cause unresolved"}));
            }
        }
        gap_count += gaps.len();
        phrases.push(
            json!({"source_line_id":if line == 0 { Value::Null } else { json!(line) },
            "source_line_mapping":if line == 0 {"unresolved-in-import"} else {"imported"},
            "source_occurrence":occurrence,
            "start":notes.first().unwrap()["start"],"end":notes.last().unwrap()["end"],
            "register_pattern":cluster,"notes":notes,"gaps":gaps}),
        );
    }
    Ok(
        json!({"schema":"perform.note-review-queue.v1", "selection_state":"machine-proposals-only",
        "session_id":session_id,"language":field(score,"language")?,
        "session_sha256":session_sha,"score_sha256":score_sha,"pitch_audit_sha256":audit_sha,
        "source_vocal":audit["source_vocal"],
        "method":"score-linked-YIN-triage-v1; robust phrase offset median/MAD; 10ms isolated-vocal RMS gap screen; no score edits",
        "summary":{"notes":source_notes.len(),"phrases":phrases.len(),"score_gaps_over_30ms":gap_count,
                   "audit_status_counts":counts},
        "limits":["One YIN screen from an isolated stem; no independent pitch model or pYIN probabilities yet.",
                  "Score boundaries are imported, not audio onsets. Isolated-vocal energy cannot determine gap cause.",
                  "A coherent offset is a listening prompt, not a phrase transposition decision."],
        "phrases":phrases}),
    )
}

pub fn review_notes(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 6,
        "usage: perform review-notes SESSION SCORE PITCH_AUDIT CACHE OUTPUT"
    );
    let session_path = Path::new(&args[1]);
    let score_path = Path::new(&args[2]);
    let audit_path = Path::new(&args[3]);
    let cache = Path::new(&args[4]);
    let output = Path::new(&args[5]);
    ensure!(!output.exists(), "refusing to overwrite note review queue");
    let session = read_json(session_path)?;
    let score = read_json(score_path)?;
    let audit = read_json(audit_path)?;
    for path in [session_path, score_path, audit_path] {
        let sha = digest(path)?;
        asset_path(
            cache,
            &json!({"sha256":sha,"cache_uri":format!("cache://sha256/{sha}"),
                                  "bytes":fs::metadata(path)?.len()}),
        )?;
    }
    let vocal = asset_path(cache, &session["sources"]["vocal"])?;
    let energy = Energy::from_wav(&vocal)?;
    let queue = make_queue(
        &session,
        &score,
        &audit,
        &digest(session_path)?,
        &digest(score_path)?,
        &digest(audit_path)?,
        Some(&energy),
    )?;
    fs::create_dir_all(output.parent().context("output has no parent")?)?;
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&queue)?),
    )?;
    println!(
        "{} notes in {} phrases; {} score gaps unresolved",
        queue["summary"]["notes"],
        queue["summary"]["phrases"],
        queue["summary"]["score_gaps_over_30ms"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vocal_energy_screen_preserves_silence_and_sound() {
        let path = std::env::temp_dir().join(format!("perform-energy-{}.wav", std::process::id()));
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for _ in 0..160 {
            writer.write_sample(0_i16).unwrap();
        }
        for _ in 0..160 {
            writer.write_sample(16_384_i16).unwrap();
        }
        writer.finalize().unwrap();
        let energy = Energy::from_wav(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(energy.rms(0.0, 0.02), Some(0.0));
        assert!((energy.rms(0.02, 0.04).unwrap() - 0.5).abs() < 0.001);
    }
    #[test]
    fn median_and_mad_reject_mixed_octaves() {
        assert_eq!(median(vec![12.0, 12.2, 10.0]), Some(12.0));
        let c = median(vec![12.0, 12.2, 10.0]).unwrap();
        assert!(
            median(
                vec![12.0, 12.2, 10.0]
                    .iter()
                    .map(|v| (v - c).abs())
                    .collect()
            )
            .unwrap()
                < 0.75
        );
        let c = median(vec![10.0, 12.0, 14.0]).unwrap();
        assert!(
            median(
                vec![10.0, 12.0, 14.0]
                    .iter()
                    .map(|v| (v - c).abs())
                    .collect()
            )
            .unwrap()
                > 0.75
        );
    }
    #[test]
    fn missing_audio_pitch_never_becomes_suggested_pitch() {
        let session = json!({"schema":"perform.song-session.v1","session_id":"s","sources":{"vocal":{"sha256":"a"}},"events":[{"id":"e"}]});
        let score = json!({"schema":"perform.performance-score.v1","session_id":"s","language":"es","notes":[{"id":"n","start":1.0,"end":1.2,"pitch":60,"lyric":"la","source_event_ids":["e"],"source_line_id":1,"source_occurrence":1}]});
        let audit = json!({"schema":"perform.source-pitch-audit.v1","session_id":"s","language":"es","selection_state":"machine-screen-only","session_sha256":"ss","performance_score":{"sha256":"sc"},"source_vocal":{"sha256":"a"},"notes":[{"note_id":"n","source_event_ids":["e"],"start":1.0,"end":1.2,"score_pitch_midi":60,"status":"short-window"}]});
        let q = make_queue(&session, &score, &audit, "ss", "sc", "aa", None).unwrap();
        assert_eq!(
            q["phrases"][0]["notes"][0]["hypotheses"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            q["phrases"][0]["notes"][0]["recommended_action"],
            "measure-again-or-listen"
        );
        let mut changed = audit.clone();
        changed["notes"][0]["source_event_ids"] = json!(["other"]);
        assert!(make_queue(&session, &score, &changed, "ss", "sc", "aa", None).is_err());
    }
}
