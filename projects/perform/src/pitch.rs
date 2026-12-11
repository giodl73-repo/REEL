//! Cache-bound, frame-level probabilistic YIN evidence. This never edits a score.

use crate::{asset_path, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use pyin::{Framing, PYINExecutor, PadMode};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

pub(crate) fn read_mono(path: &Path) -> Result<(u32, Vec<f64>)> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    ensure!(
        spec.sample_rate > 0 && (1..=2).contains(&spec.channels),
        "unsupported source vocal WAV channels/rate"
    );
    let channels = spec.channels as usize;
    let mut mono = Vec::with_capacity(reader.duration() as usize);
    let mut sum = 0.0;
    let mut count = 0;
    let mut append = |value: f64| {
        sum += value;
        count += 1;
        if count == channels {
            mono.push(sum / channels as f64);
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
        _ => anyhow::bail!("unsupported source vocal WAV encoding"),
    }
    ensure!(
        count == 0 && !mono.is_empty(),
        "incomplete or empty source vocal WAV"
    );
    Ok((spec.sample_rate, mono))
}

fn make_track(
    session: &Value,
    score: &Value,
    session_sha: &str,
    score_sha: &str,
    vocal: &Path,
    start: f64,
    end: f64,
) -> Result<Value> {
    ensure!(
        field(session, "schema")? == "perform.song-session.v1"
            && field(score, "schema")? == "perform.performance-score.v1",
        "wrong session or score schema"
    );
    ensure!(
        field(session, "session_id")? == field(score, "session_id")?,
        "session/score mismatch"
    );
    ensure!(
        field(score, "language")? == "es" || field(score, "language")? == "en",
        "unsupported score language"
    );
    let passage = &session["passage"];
    let source_end = passage["end"].as_f64().context("missing session end")?;
    ensure!(
        start.is_finite()
            && end.is_finite()
            && start >= 0.0
            && end > start
            && end <= source_end
            && end - start <= 30.0,
        "invalid bounded source window"
    );
    let (sr, samples) = read_mono(vocal)?;
    let first = (start * sr as f64).floor() as usize;
    let last = (end * sr as f64).ceil() as usize;
    ensure!(
        last <= samples.len() && last - first >= sr as usize,
        "source window missing or shorter than one second"
    );
    let fmin = 65.0;
    let fmax = 900.0;
    let frame_length = if sr >= 40_000 { 4096 } else { 2048 };
    let hop_length = (sr as f64 * 0.01).round() as usize;
    let mut tracker = PYINExecutor::new(
        fmin,
        fmax,
        sr,
        frame_length,
        None,
        Some(hop_length),
        Some(0.1),
    );
    let (times, f0, voiced, prob) = tracker.pyin(
        &samples[first..last],
        f64::NAN,
        Framing::Center(PadMode::Constant(0.0)),
    );
    ensure!(
        times.len() == f0.len()
            && times.len() == voiced.len()
            && times.len() == prob.len()
            && !times.is_empty(),
        "invalid pYIN output dimensions"
    );
    let origin = first as f64 / sr as f64;
    let mut frames = Vec::with_capacity(times.len());
    let mut voiced_count = 0;
    for i in 0..times.len() {
        let p = prob[i];
        ensure!(
            p.is_finite() && (0.0..=1.0).contains(&p),
            "invalid voiced probability"
        );
        let frequency = if voiced[i] && f0[i].is_finite() && f0[i] > 0.0 {
            voiced_count += 1;
            Some(f0[i])
        } else {
            None
        };
        let midi = frequency.map(|hz| 69.0 + 12.0 * (hz / 440.0).log2());
        frames.push(json!({"time":origin+times[i], "f0_hz":frequency,
                           "midi":midi,"voiced":voiced[i],"voiced_probability":p}));
    }
    Ok(
        json!({"schema":"perform.frame-pitch-track.v1", "selection_state":"machine-evidence-only",
        "method":"pYIN probabilistic candidates plus Viterbi via pyin-rs 1.2.0",
        "session_id":field(session,"session_id")?, "language":field(score,"language")?,
        "session_sha256":session_sha,"score_sha256":score_sha,
        "source_vocal":session["sources"]["vocal"],
        "window":{"start":start,"end":end,"sample_origin":origin},
        "settings":{"fmin_hz":fmin,"fmax_hz":fmax,"frame_length":frame_length,
                    "hop_length":hop_length,"sample_rate":sr,"channel_mix":"mean",
                    "framing":"center-zero-pad","resolution_semitones":0.1},
        "summary":{"frames":frames.len(),"voiced_frames":voiced_count},
        "limits":["Voiced probability is a model posterior, not correctness confidence.",
                  "The isolated stem may contain accompaniment leakage or harmony.",
                  "No note boundary, rest, role or pitch correction is selected."],
        "frames":frames}),
    )
}

pub fn track_pyin(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 7,
        "usage: perform track-pyin SESSION SCORE CACHE START END OUTPUT"
    );
    let session_path = Path::new(&args[1]);
    let score_path = Path::new(&args[2]);
    let cache = Path::new(&args[3]);
    let start: f64 = args[4].parse().context("invalid start time")?;
    let end: f64 = args[5].parse().context("invalid end time")?;
    let output = Path::new(&args[6]);
    ensure!(!output.exists(), "refusing to overwrite pitch track");
    let session = read_json(session_path)?;
    let score = read_json(score_path)?;
    for path in [session_path, score_path] {
        let sha = digest(path)?;
        asset_path(
            cache,
            &json!({"sha256":sha,"cache_uri":format!("cache://sha256/{sha}"),
                                  "bytes":fs::metadata(path)?.len()}),
        )?;
    }
    let vocal = asset_path(cache, &session["sources"]["vocal"])?;
    let report = make_track(
        &session,
        &score,
        &digest(session_path)?,
        &digest(score_path)?,
        &vocal,
        start,
        end,
    )?;
    fs::create_dir_all(output.parent().context("output has no parent")?)?;
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!(
        "{} frames; {} voiced",
        report["summary"]["frames"], report["summary"]["voiced_frames"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unbounded_or_mismatched_source_window() {
        let s = json!({"schema":"perform.song-session.v1","session_id":"s","passage":{"end":10.0}});
        let sc =
            json!({"schema":"perform.performance-score.v1","session_id":"other","language":"es"});
        assert!(make_track(&s, &sc, "a", "b", Path::new("missing"), 1.0, 2.0).is_err());
        let sc = json!({"schema":"perform.performance-score.v1","session_id":"s","language":"es"});
        assert!(make_track(&s, &sc, "a", "b", Path::new("missing"), 1.0, 50.0).is_err());
    }
}
