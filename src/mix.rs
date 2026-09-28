//! Exact-backing local passage mix. The source score and dry render stay immutable.

use crate::{asset_path, cache_output, digest, dry, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::fs;
use std::path::Path;

pub(crate) struct Pcm {
    pub(crate) rate: u32,
    pub(crate) channels: u16,
    pub(crate) frames: usize,
    pub(crate) samples: Vec<f32>,
}

pub(crate) fn read_pcm(path: &Path) -> Result<Pcm> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    ensure!(
        spec.sample_rate > 0 && (1..=2).contains(&spec.channels),
        "unsupported WAV channels/rate"
    );
    let samples = match spec.sample_format {
        hound::SampleFormat::Float if spec.bits_per_sample == 32 => {
            reader
                .samples::<f32>()
                .collect::<std::result::Result<Vec<_>, _>>()?
        }
        hound::SampleFormat::Int if spec.bits_per_sample <= 16 => {
            let scale = 2_f32.powi(spec.bits_per_sample as i32 - 1);
            reader
                .samples::<i16>()
                .map(|value| Ok(value? as f32 / scale))
                .collect::<Result<Vec<_>>>()?
        }
        hound::SampleFormat::Int if spec.bits_per_sample <= 32 => {
            let scale = 2_f32.powi(spec.bits_per_sample as i32 - 1);
            reader
                .samples::<i32>()
                .map(|value| Ok(value? as f32 / scale))
                .collect::<Result<Vec<_>>>()?
        }
        _ => anyhow::bail!("unsupported WAV encoding"),
    };
    ensure!(
        !samples.is_empty()
            && samples.len() % spec.channels as usize == 0
            && samples.iter().all(|sample| sample.is_finite()),
        "empty, incomplete or non-finite WAV"
    );
    Ok(Pcm {
        rate: spec.sample_rate,
        channels: spec.channels,
        frames: samples.len() / spec.channels as usize,
        samples,
    })
}

fn mix_samples(
    backing: &Pcm,
    vocal: &Pcm,
    first: usize,
    frames: usize,
    gain: f32,
) -> Result<(Vec<f32>, f32, f32)> {
    ensure!(
        backing.rate == vocal.rate,
        "backing/dry sample rates differ"
    );
    ensure!(
        vocal.channels == 1 || vocal.channels == backing.channels,
        "dry channel layout differs from backing"
    );
    ensure!(
        first
            .checked_add(frames)
            .is_some_and(|end| end <= backing.frames)
            && vocal.frames <= frames,
        "backing too short or dry vocal exceeds passage"
    );
    let channels = backing.channels as usize;
    let vocal_channels = vocal.channels as usize;
    let mut mixed = Vec::with_capacity(frames * channels);
    let mut peak = 0.0_f32;
    for frame in 0..frames {
        for channel in 0..channels {
            let source = backing.samples[(first + frame) * channels + channel];
            let voice = if frame < vocal.frames {
                vocal.samples[frame * vocal_channels + channel.min(vocal_channels - 1)]
            } else {
                0.0
            };
            let sum = source + gain * voice;
            peak = peak.max(sum.abs());
            mixed.push(sum);
        }
    }
    let scale = if peak > 0.98 { 0.98 / peak } else { 1.0 };
    for sample in &mut mixed {
        *sample *= scale;
    }
    Ok((mixed, peak, scale))
}

pub(crate) fn write_pcm24(path: &Path, rate: u32, channels: u16, samples: &[f32]) -> Result<()> {
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for sample in samples {
        let clipped = sample.clamp(-1.0, 1.0 - 1.0 / 8_388_608.0);
        writer.write_sample((clipped * 8_388_608.0).round() as i32)?;
    }
    writer.finalize()?;
    Ok(())
}

pub(crate) fn mix_passage(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 6,
        "usage: perform mix-passage SESSION CANDIDATE MIX_JOB CACHE OUTPUT_DIR"
    );
    let session_path = Path::new(&args[1]);
    let candidate_path = Path::new(&args[2]);
    let job_path = Path::new(&args[3]);
    let cache = Path::new(&args[4]);
    let output_dir = Path::new(&args[5]);
    let job = read_json(job_path)?;
    let job_id = job["job_id"].as_str().context("mix job ID missing")?;
    ensure!(
        !job_id.is_empty()
            && job_id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
        "invalid mix job ID"
    );
    let wav_path = output_dir.join(format!("{job_id}-mix.wav"));
    let receipt_path = output_dir.join(format!("{job_id}-receipt.json"));
    ensure!(
        !wav_path.exists() && !receipt_path.exists(),
        "refusing to overwrite a mix or receipt"
    );
    dry::verify_for_mix(session_path, candidate_path, job_path, cache)?;
    let session = read_json(session_path)?;
    let backing = read_pcm(&asset_path(cache, &session["sources"]["backing"])?)?;
    let vocal = read_pcm(&asset_path(cache, &job["dry_vocal"])?)?;
    let start = session["passage"]["start"]
        .as_f64()
        .context("passage start missing")?;
    let end = session["passage"]["end"]
        .as_f64()
        .context("passage end missing")?;
    let gain = job["vocal_gain"].as_f64().context("vocal gain missing")?;
    ensure!(
        start.is_finite()
            && end.is_finite()
            && end > start
            && start >= 0.0
            && gain.is_finite()
            && (0.0..=4.0).contains(&gain),
        "invalid passage or gain"
    );
    let first = (start * backing.rate as f64).round() as usize;
    let frames = (end * backing.rate as f64).round() as usize - first;
    let (samples, prelimit_peak, scale) =
        mix_samples(&backing, &vocal, first, frames, gain as f32)?;
    fs::create_dir_all(output_dir)?;
    write_pcm24(&wav_path, backing.rate, backing.channels, &samples)?;
    let output = cache_output(cache, &wav_path)?;
    let receipt = json!({"schema":"perform.mix-receipt.v1", "job_id":job_id,
        "session_id":session["session_id"], "selection_state":"unselected-audition",
        "language":job["language"], "session_sha256":digest(session_path)?,
        "score_source":session["sources"]["score"], "candidate_sha256":job["candidate_sha256"],
        "backing":session["sources"]["backing"], "dry_vocal":job["dry_vocal"],
        "engine":job["engine"], "performance_score":job["performance_score"],
        "vocal_gain":gain, "passage":session["passage"],
        "sample_rate":backing.rate, "channels":backing.channels, "frames":frames,
        "prelimit_peak":prelimit_peak, "scale":scale, "output":output,
        "processing":"float32 sum then common peak scale to at most 0.98; PCM24 output"});
    fs::write(
        &receipt_path,
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    let receipt_asset = cache_output(cache, &receipt_path)?;
    println!(
        "{}",
        json!({"output":output,"receipt":receipt_asset,
        "frames":frames,"prelimit_peak":prelimit_peak,"scale":scale})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_uses_exact_passage_offset_and_mono_vocal_duplication() {
        let backing = Pcm {
            rate: 1000,
            channels: 2,
            frames: 4,
            samples: vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8],
        };
        let vocal = Pcm {
            rate: 1000,
            channels: 1,
            frames: 2,
            samples: vec![0.1, 0.2],
        };
        let (mixed, peak, scale) = mix_samples(&backing, &vocal, 1, 3, 1.0).unwrap();
        assert_eq!(mixed.len(), 6);
        assert!((mixed[0] - 0.4).abs() < 1e-6 && (mixed[1] - 0.5).abs() < 1e-6);
        assert!((mixed[4] - 0.7).abs() < 1e-6 && (mixed[5] - 0.8).abs() < 1e-6);
        assert!((peak - 0.8).abs() < 1e-6 && scale == 1.0);
    }

    #[test]
    fn mix_rejects_incompatible_rate_or_overlong_vocal() {
        let backing = Pcm {
            rate: 1000,
            channels: 1,
            frames: 2,
            samples: vec![0.0; 2],
        };
        let vocal = Pcm {
            rate: 2000,
            channels: 1,
            frames: 3,
            samples: vec![0.0; 3],
        };
        assert!(mix_samples(&backing, &vocal, 0, 2, 1.0).is_err());
        let vocal = Pcm {
            rate: 1000,
            ..vocal
        };
        assert!(mix_samples(&backing, &vocal, 0, 2, 1.0).is_err());
    }

    #[test]
    fn limiter_applies_one_scale_to_both_channels() {
        let backing = Pcm {
            rate: 1000,
            channels: 2,
            frames: 1,
            samples: vec![0.8, 0.4],
        };
        let vocal = Pcm {
            rate: 1000,
            channels: 1,
            frames: 1,
            samples: vec![0.5],
        };
        let (mixed, peak, scale) = mix_samples(&backing, &vocal, 0, 1, 1.0).unwrap();
        assert!((peak - 1.3).abs() < 1e-6);
        assert!((mixed[0] - 0.98).abs() < 1e-6);
        assert!((mixed[1] - 0.9 * scale).abs() < 1e-6);
    }
}
