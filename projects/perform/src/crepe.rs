//! Local ONNX pitch evidence using a hash-bound model and native runtime.

use crate::{asset_path, digest, field, pitch::read_mono, read_json};
use anyhow::{Context, Result, ensure};
use ort::{session::Session, value::Tensor};
use rubato::{Fft, FixedSync, Resampler, audioadapter_buffers::owned::InterleavedOwned};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

const MODEL_RATE: usize = 16_000;
const HOP: usize = 160;
const WINDOW: usize = 1024;
const PITCH_BINS: usize = 360;

fn normalize_frame(samples: &[f32], center: usize) -> (Vec<f32>, f32) {
    let mut frame = Vec::with_capacity(WINDOW);
    for i in 0..WINDOW {
        let pos = center as isize + i as isize - (WINDOW / 2) as isize;
        frame.push(if pos >= 0 {
            samples.get(pos as usize).copied().unwrap_or(0.0)
        } else {
            0.0
        });
    }
    let mean = frame.iter().sum::<f32>() / WINDOW as f32;
    let energy = (frame.iter().map(|v| v * v).sum::<f32>() / WINDOW as f32).sqrt();
    let stdev = (frame.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / (WINDOW - 1) as f32)
        .sqrt()
        .max(1e-10);
    for sample in &mut frame {
        *sample = (*sample - mean) / stdev;
    }
    (frame, energy)
}

fn resample_mono(samples: &[f64], source_rate: u32) -> Result<Vec<f32>> {
    let source = samples.iter().map(|v| *v as f32).collect::<Vec<_>>();
    if source_rate as usize == MODEL_RATE {
        return Ok(source);
    }
    let input = InterleavedOwned::new_from(source, 1, samples.len())?;
    let mut resampler = Fft::<f32>::new(
        source_rate as usize,
        MODEL_RATE,
        1024,
        2,
        1,
        FixedSync::Input,
    )?;
    let capacity = resampler.process_all_needed_output_len(samples.len());
    let mut output = InterleavedOwned::new(0.0_f32, 1, capacity);
    let (_, written) =
        resampler.process_all_into_buffer(&input, &mut output, samples.len(), None)?;
    let mut data = output.take_data();
    data.truncate(written);
    Ok(data)
}

fn make_track(
    session: &Value,
    score: &Value,
    model_record: &Value,
    runtime_record: &Value,
    session_sha: &str,
    score_sha: &str,
    model_record_sha: &str,
    runtime_record_sha: &str,
    vocal: &Path,
    model: &Path,
    runtime: &Path,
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
        field(model_record, "schema")? == "perform.external-model-provenance.v1"
            && field(runtime_record, "schema")? == "perform.local-onnx-runtime.v1",
        "wrong model or runtime provenance schema"
    );
    ensure!(
        field(model_record, "model_id")? == "torchcrepe-tiny-onnx-fp32"
            && field(model_record, "processing_mode")? == "local"
            && field(model_record, "selection_state")? == "technical-evidence-only",
        "unsupported model or permission scope"
    );
    ensure!(
        field(runtime_record, "processing_mode")? == "local"
            && field(runtime_record, "selection_state")? == "technical-evidence-only",
        "runtime is not local technical evidence"
    );
    let source_end = session["passage"]["end"]
        .as_f64()
        .context("missing passage end")?;
    ensure!(
        start.is_finite()
            && end.is_finite()
            && start >= 0.0
            && end > start
            && end <= source_end
            && end - start <= 30.0,
        "invalid bounded source window"
    );
    let (source_rate, source) = read_mono(vocal)?;
    let first = (start * source_rate as f64).floor() as usize;
    let last = (end * source_rate as f64).ceil() as usize;
    ensure!(
        last <= source.len() && last - first >= source_rate as usize,
        "source window missing or shorter than one second"
    );
    let samples = resample_mono(&source[first..last], source_rate)?;
    ensure!(
        samples.len() >= MODEL_RATE,
        "resampling returned a short window"
    );
    // Ort initializes once per process, before loading any sessions.
    ort::init_from(runtime.to_string_lossy()).commit()?;
    let mut session_onnx = Session::builder()?.commit_from_file(model)?;
    let frame_count = 1 + samples.len() / HOP;
    let mut frames = Vec::with_capacity(frame_count);
    let origin = first as f64 / source_rate as f64;
    for chunk_start in (0..frame_count).step_by(64) {
        let chunk_len = (frame_count - chunk_start).min(64);
        let mut input = Vec::with_capacity(chunk_len * WINDOW);
        let mut rms = Vec::with_capacity(chunk_len);
        for i in 0..chunk_len {
            let (frame, energy) = normalize_frame(&samples, (chunk_start + i) * HOP);
            input.extend_from_slice(&frame);
            rms.push(energy);
        }
        let tensor = Tensor::<f32>::from_array(([chunk_len, WINDOW], input))?;
        let outputs = session_onnx.run(ort::inputs![tensor])?;
        let (shape, probabilities) = outputs[0].try_extract_tensor::<f32>()?;
        ensure!(
            shape.len() == 2
                && shape[0] == chunk_len as i64
                && shape[1] == PITCH_BINS as i64
                && probabilities.len() == chunk_len * PITCH_BINS,
            "unexpected CREPE model output shape"
        );
        for i in 0..chunk_len {
            let probs = &probabilities[i * PITCH_BINS..(i + 1) * PITCH_BINS];
            let (bin, periodicity) = probs
                .iter()
                .copied()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .context("empty CREPE pitch bins")?;
            ensure!(
                periodicity.is_finite() && (0.0..=1.0).contains(&periodicity),
                "invalid CREPE periodicity"
            );
            let cents = 20.0 * bin as f64 + 1997.379_408_437_619_1;
            let hz = 10.0 * 2_f64.powf(cents / 1200.0);
            let usable = periodicity >= 0.5 && rms[i] >= 0.005;
            frames.push(
                json!({"time":origin+(chunk_start+i) as f64*HOP as f64/MODEL_RATE as f64,
                "f0_hz":if usable {Some(hz)} else {None},
                "midi":if usable {Some(69.0+12.0*(hz/440.0).log2())} else {None},
                "raw_argmax_bin":bin,"periodicity":periodicity,"input_rms":rms[i],
                "usable":usable}),
            );
        }
    }
    let usable_count = frames
        .iter()
        .filter(|frame| frame["usable"] == true)
        .count();
    Ok(
        json!({"schema":"perform.frame-pitch-track.v1","selection_state":"machine-evidence-only",
        "method":"torchcrepe tiny ONNX fp32; 10ms frames; argmax decode; no Viterbi",
        "session_id":field(session,"session_id")?,"language":field(score,"language")?,
        "session_sha256":session_sha,"score_sha256":score_sha,
        "model_record_sha256":model_record_sha,"runtime_record_sha256":runtime_record_sha,
        "source_vocal":session["sources"]["vocal"],"model":model_record["asset"],
        "runtime_core":runtime_record["runtime_core"],
        "window":{"start":start,"end":end,"sample_origin":origin},
        "settings":{"source_sample_rate":source_rate,"model_sample_rate":MODEL_RATE,
                    "resampler":"rubato-3.0.0-fft-fixed-input","channel_mix":"mean",
                    "window_samples":WINDOW,"hop_samples":HOP,"frame_normalization":"subtract mean; divide sample standard deviation",
                    "argmax_cents_offset":1997.379_408_437_619_1,
                    "usable_periodicity_floor":0.5,"usable_input_rms_floor":0.005},
        "summary":{"frames":frames.len(),"usable_frames":usable_count},
        "limits":["Model periodicity is not probability that a note or score is correct.",
                  "This is the tiny model; low-energy, harmony, and stem leakage may mislead it.",
                  "No note boundary, rest, role or pitch correction is selected."],
        "frames":frames}),
    )
}

pub fn track_crepe(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 10,
        "usage: perform track-crepe SESSION SCORE MODEL_RECORD RUNTIME_RECORD RUNTIME_DLL CACHE START END OUTPUT"
    );
    let paths = args[1..=4].iter().map(Path::new).collect::<Vec<_>>();
    let runtime = Path::new(&args[5]);
    let cache = Path::new(&args[6]);
    let start: f64 = args[7].parse().context("invalid start time")?;
    let end: f64 = args[8].parse().context("invalid end time")?;
    let output = Path::new(&args[9]);
    ensure!(!output.exists(), "refusing to overwrite CREPE pitch track");
    let docs = paths
        .iter()
        .map(|path| read_json(path))
        .collect::<Result<Vec<_>>>()?;
    let shas = paths
        .iter()
        .map(|path| digest(path))
        .collect::<Result<Vec<_>>>()?;
    for (path, sha) in paths.iter().zip(&shas) {
        asset_path(
            cache,
            &json!({"sha256":sha,"cache_uri":format!("cache://sha256/{sha}"),
                                  "bytes":fs::metadata(path)?.len()}),
        )?;
    }
    let vocal = asset_path(cache, &docs[0]["sources"]["vocal"])?;
    let model = asset_path(cache, &docs[2]["asset"])?;
    asset_path(cache, &docs[3]["runtime_core"])?;
    ensure!(
        runtime.is_file() && digest(runtime)? == field(&docs[3]["runtime_core"], "sha256")?,
        "installed ONNX Runtime differs from cache-bound runtime"
    );
    let report = make_track(
        &docs[0], &docs[1], &docs[2], &docs[3], &shas[0], &shas[1], &shas[2], &shas[3], &vocal,
        &model, runtime, start, end,
    )?;
    fs::create_dir_all(output.parent().context("output has no parent")?)?;
    fs::write(
        output,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!(
        "{} frames; {} usable",
        report["summary"]["frames"], report["summary"]["usable_frames"]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalized_frame_keeps_silence_and_rejects_dc_offset() {
        let (zero, rms) = normalize_frame(&vec![0.0; 1024], 512);
        assert_eq!(rms, 0.0);
        assert!(zero.iter().all(|v| *v == 0.0));
        let (flat, _) = normalize_frame(&vec![0.5; 1024], 512);
        assert!(flat.iter().all(|v| v.abs() < 0.0001));
    }
}
