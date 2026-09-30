//! Rust-owned local engine boundary. Project media is supplied by path and stays outside this repo.

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

mod assembly;
mod calibration;
mod corpus;
mod corpus_slots;
mod crepe;
mod dry;
mod mix;
mod notes;
mod pitch;
mod proof;
mod reference_crosscheck;
mod roles;
mod score;
mod sensitivity;
mod share_calibration;
mod share_campaign;
mod singer;
mod slot_reference;
mod transport;
mod word_clock;

fn digest(path: &Path) -> Result<String> {
    let mut reader =
        BufReader::new(File::open(path).with_context(|| format!("open {}", path.display()))?);
    let mut hash = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_reader(BufReader::new(File::open(path)?))
        .with_context(|| format!("parse {}", path.display()))
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a str> {
    value
        .get(name)
        .and_then(Value::as_str)
        .with_context(|| format!("missing {name}"))
}

fn valid_singer_id(value: &str) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn asset_path(root: &Path, asset: &Value) -> Result<PathBuf> {
    let sha = field(asset, "sha256")?;
    ensure!(
        sha.len() == 64
            && sha
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "invalid asset digest"
    );
    ensure!(
        field(asset, "cache_uri")? == format!("cache://sha256/{sha}"),
        "invalid cache URI"
    );
    let bytes = asset
        .get("bytes")
        .and_then(Value::as_u64)
        .context("missing asset byte count")?;
    let path = root
        .join("objects")
        .join("sha256")
        .join(&sha[..2])
        .join(sha);
    ensure!(
        fs::metadata(&path)?.len() == bytes && digest(&path)? == sha,
        "cache asset differs: {}",
        path.display()
    );
    Ok(path)
}

fn verify_model(root: &Path, installed: &Path, bundle_asset: &Value, kind: &str) -> Result<Value> {
    let bundle_path = asset_path(root, bundle_asset)?;
    let bundle = read_json(&bundle_path)?;
    ensure!(
        field(&bundle, "schema")? == "perform.model-bundle.v1",
        "invalid model bundle schema"
    );
    ensure!(
        field(&bundle, "component_kind")? == kind,
        "wrong model kind"
    );
    ensure!(
        field(&bundle, "selection_state")? == "technical-audition-only",
        "model not scoped for technical audition"
    );
    if kind == "singer" {
        ensure!(
            field(&bundle, "voice_kind")? == "synthetic",
            "human voice render unsupported"
        );
    }
    asset_path(root, &bundle["source_archive"])?;
    let installed = installed.canonicalize()?;
    let files = bundle["files"]
        .as_array()
        .context("model has no file inventory")?;
    ensure!(!files.is_empty(), "model inventory empty");
    let mut seen = HashSet::new();
    let mut total = 0_u64;
    for asset in files {
        let relative = Path::new(field(asset, "path")?);
        ensure!(
            relative
                .components()
                .all(|component| matches!(component, Component::Normal(_))),
            "invalid model relative path"
        );
        ensure!(seen.insert(relative.to_path_buf()), "duplicate model file");
        let file = installed.join(relative);
        ensure!(
            !file.is_symlink() && file.canonicalize()?.starts_with(&installed),
            "model file escapes root"
        );
        let cached = asset_path(root, asset)?;
        ensure!(
            fs::metadata(&file)?.len() == fs::metadata(&cached)?.len()
                && digest(&file)? == field(asset, "sha256")?,
            "installed model differs: {}",
            file.display()
        );
        total += fs::metadata(&file)?.len();
    }
    ensure!(
        bundle["total_bytes"].as_u64() == Some(total),
        "model byte total differs"
    );
    // The bundle is authoritative: unknown installed model files can affect inference.
    let mut actual = HashSet::new();
    // Older singer bundles include the nested vocoder in their exact file
    // inventory. Newer bundles register it separately. Verify either declared
    // layout without admitting any unlisted installed files.
    let nested_vocoder_in_bundle = seen.iter().any(|path| path.starts_with("dsvocoder"));
    collect_files(
        &installed,
        &installed,
        &mut actual,
        kind == "singer" && !nested_vocoder_in_bundle,
    )?;
    ensure!(
        actual == seen,
        "installed model file set differs from bundle"
    );
    Ok(bundle)
}

fn collect_files(
    root: &Path,
    dir: &Path,
    out: &mut HashSet<PathBuf>,
    skip_nested_vocoder: bool,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        ensure!(!path.is_symlink(), "model contains a symlink");
        if skip_nested_vocoder && dir == root && entry.file_name() == "dsvocoder" {
            ensure!(path.is_dir(), "nested vocoder is not a directory");
            continue;
        }
        if path.is_dir() {
            collect_files(root, &path, out, false)?;
        } else if path.is_file() {
            out.insert(path.strip_prefix(root)?.to_path_buf());
        }
    }
    Ok(())
}

fn cache_output(root: &Path, path: &Path) -> Result<Value> {
    let sha = digest(path)?;
    let bytes = fs::metadata(path)?.len();
    let target = root
        .join("objects")
        .join("sha256")
        .join(&sha[..2])
        .join(&sha);
    fs::create_dir_all(target.parent().context("cache target has no parent")?)?;
    if target.exists() {
        ensure!(
            fs::metadata(&target)?.len() == bytes && digest(&target)? == sha,
            "cache collision"
        );
    } else {
        let temporary = target.with_extension(format!("ingesting-{}", std::process::id()));
        ensure!(!temporary.exists(), "cache temporary path already exists");
        fs::copy(path, &temporary)?;
        if fs::metadata(&temporary)?.len() != bytes || digest(&temporary)? != sha {
            let _ = fs::remove_file(&temporary);
            bail!("cache ingestion verification failed");
        }
        if target.exists() {
            fs::remove_file(&temporary)?;
            ensure!(digest(&target)? == sha, "cache collision");
        } else {
            fs::rename(&temporary, &target)?;
        }
    }
    Ok(json!({"sha256": sha, "bytes": bytes, "cache_uri": format!("cache://sha256/{sha}")}))
}

fn render_openutau(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 7,
        "usage: perform render-openutau JOB PROFILE CACHE RUNTIME HOST OUTPUT_DIR"
    );
    let job_path = Path::new(&args[1]);
    let profile_path = Path::new(&args[2]);
    let cache = Path::new(&args[3]);
    let runtime = Path::new(&args[4]);
    let host = Path::new(&args[5]);
    let output = Path::new(&args[6]);
    let job = read_json(job_path)?;
    let profile = read_json(profile_path)?;
    ensure!(
        field(&job, "schema")? == "perform.openutau-job.v1",
        "wrong job schema"
    );
    ensure!(
        field(&job, "selection_state")? == "technical-audition-only",
        "job not a technical audition"
    );
    ensure!(
        field(&profile, "schema")? == "perform.openutau-preview-profile.v1",
        "wrong profile schema"
    );
    ensure!(
        field(&profile, "voice_kind")? == "synthetic"
            && field(&profile, "processing_mode")? == "local",
        "synthetic local singer required"
    );
    ensure!(
        field(&profile, "license_scope")? == "private-technical-audition-only",
        "private technical license scope required"
    );
    ensure!(
        field(&job, "language")? == field(&profile, "language")?
            && matches!(field(&job, "language")?, "en" | "es"),
        "language mismatch"
    );
    let singer_id = field(&job, "singer_id")?;
    ensure!(
        singer_id == field(&profile, "singer_id")? && valid_singer_id(singer_id),
        "singer mismatch"
    );
    ensure!(
        job["runtime_core"] == profile["runtime_core"],
        "runtime core differs from profile"
    );
    let singer = verify_model(
        cache,
        &runtime.join("Singers").join(singer_id),
        &profile["singer_bundle"],
        "singer",
    )?;
    let verified_role = singer::verify_singer_role(&profile, &singer, cache)?;
    ensure!(
        job["role"] == json!(verified_role),
        "job role differs from verified singer role"
    );
    let vocoder_root = runtime.join("Singers").join(singer_id).join("dsvocoder");
    let vocoder = verify_model(cache, &vocoder_root, &profile["vocoder_bundle"], "vocoder")?;
    ensure!(
        field(&job, "singer_model_id")? == field(&singer, "model_id")?
            && field(&job, "vocoder_model_id")? == field(&vocoder, "model_id")?,
        "model ID mismatch"
    );
    ensure!(
        field(&job, "singer_bundle_sha256")? == field(&profile["singer_bundle"], "sha256")?
            && field(&job, "vocoder_bundle_sha256")?
                == field(&profile["vocoder_bundle"], "sha256")?,
        "bundle digest mismatch"
    );
    let core = asset_path(cache, &job["runtime_core"])?;
    ensure!(
        digest(&runtime.join("OpenUtau.Core.dll"))? == digest(&core)?,
        "installed OpenUtau core differs"
    );
    let ustx = asset_path(cache, &job["ustx"])?;
    ensure!(host.is_file(), "engine host missing");
    ensure!(
        !output.exists() || fs::read_dir(output)?.next().is_none(),
        "refusing to overwrite engine output"
    );
    fs::create_dir_all(output)?;
    let job_id = field(&job, "job_id")?;
    ensure!(
        job_id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'),
        "invalid job ID"
    );
    let base = output.join(format!("{job_id}.wav"));
    let result = Command::new("pwsh")
        .arg("-NoProfile")
        .arg("-File")
        .arg(host)
        .arg("-Ustx")
        .arg(&ustx)
        .arg("-OutputBase")
        .arg(&base)
        .arg("-OpenUtauRoot")
        .arg(runtime)
        .arg("-SingerId")
        .arg(singer_id)
        .arg("-VoiceColor")
        .arg(field(&job, "voice_color")?)
        .output()?;
    ensure!(
        result.status.success(),
        "OpenUtau host failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let prefix = format!("{job_id}_");
    let mut waves = fs::read_dir(output)?
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "wav")
                && path
                    .file_stem()
                    .is_some_and(|stem| stem.to_string_lossy().starts_with(&prefix))
        })
        .collect::<Vec<_>>();
    ensure!(
        waves.len() == 1,
        "OpenUtau did not return exactly one track WAV"
    );
    let dry = output.join(format!("{job_id}-dry.wav"));
    fs::rename(waves.remove(0), &dry)?;
    let reader = hound::WavReader::open(&dry)?;
    let spec = reader.spec();
    ensure!(
        reader.duration() > 0
            && spec.sample_rate > 0
            && spec.bits_per_sample == 16
            && spec.sample_format == hound::SampleFormat::Int
            && spec.channels > 0,
        "OpenUtau returned unsupported or empty WAV"
    );
    let frames = u64::from(reader.duration());
    let mut peak = 0_f64;
    for sample in reader.into_samples::<i16>() {
        peak = peak.max(f64::from(sample?).abs() / 32768.0);
    }
    ensure!(peak >= 0.001, "OpenUtau rendered silence");
    let vocal = cache_output(cache, &dry)?;
    let receipt = json!({
        "schema": "perform.openutau-receipt.v1", "job_id": job_id,
        "selection_state": "technical-audition-only", "language": field(&job, "language")?,
        "job_sha256": digest(job_path)?, "ustx": job["ustx"], "singer_id": singer_id,
        "singer_model_id": job["singer_model_id"], "voice_color": job["voice_color"],
        "singer_bundle_sha256": job["singer_bundle_sha256"],
        "vocoder_model_id": job["vocoder_model_id"],
        "vocoder_bundle_sha256": job["vocoder_bundle_sha256"], "runtime_core": job["runtime_core"],
        "host_sha256": digest(host)?, "frames": frames,
        "sample_rate": spec.sample_rate, "channels": spec.channels, "peak": peak,
        "dry_vocal": vocal,
    });
    let receipt_path = output.join(format!("{job_id}-receipt.json"));
    ensure!(!receipt_path.exists(), "refusing to overwrite receipt");
    fs::write(
        &receipt_path,
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    cache_output(cache, &receipt_path)?;
    println!("{}", receipt_path.display());
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("render-openutau") => render_openutau(&args),
        Some("suggest-roles") => roles::suggest_roles(&args),
        Some("prepare-score") => score::prepare_score(&args),
        Some("shift-boundary") => score::shift_boundary(&args),
        Some("bind-singer") => singer::bind_singer(&args),
        Some("bind-role") => singer::bind_role(&args),
        Some("review-notes") => notes::review_notes(&args),
        Some("track-pyin") => pitch::track_pyin(&args),
        Some("track-crepe") => crepe::track_crepe(&args),
        Some("compare-phrase") => proof::compare_phrase(&args),
        Some("analyze-rhythm-corpus") => corpus::analyze_rhythm_corpus(&args),
        Some("compare-word-clocks") => word_clock::compare_word_clocks(&args),
        Some("compare-short-slots") => slot_reference::compare_short_slots(&args),
        Some("compare-corpus-slots") => corpus_slots::compare_corpus_slots(&args),
        Some("compare-word-clock-methods") => sensitivity::compare_word_clock_methods(&args),
        Some("calibrate-word-clocks") => calibration::calibrate_word_clocks(&args),
        Some("compare-score-recording-shares") => {
            share_calibration::compare_score_recording_shares(&args)
        }
        Some("summarize-score-share-campaign") => {
            share_campaign::summarize_score_share_campaign(&args)
        }
        Some("crosscheck-reference-campaign") => {
            reference_crosscheck::crosscheck_reference_campaign(&args)
        }
        Some("audit-score-transport") => transport::audit_score_transport(&args),
        Some("audit-dry") => dry::audit_dry(&args),
        Some("mix-passage") => mix::mix_passage(&args),
        Some("assemble-song") => assembly::assemble_song(&args),
        _ => bail!(
            "usage: perform render-openutau JOB PROFILE CACHE RUNTIME HOST OUTPUT_DIR | perform prepare-score SESSION SCORE SCORE_CANDIDATE CACHE OUTPUT_DIR | perform shift-boundary SESSION SCORE CANDIDATE LEFT_NOTE_ID DELTA_MS CACHE OUTPUT_DIR | perform bind-singer SCORE_PREPARATION_RECEIPT PROFILE CACHE OUTPUT_DIR | perform bind-role SCORE_PREPARATION_RECEIPT PROFILE ROLE CACHE OUTPUT_DIR | perform suggest-roles SESSION SCORE EVIDENCE DECISION CACHE CANDIDATE REPORT | perform review-notes SESSION SCORE PITCH_AUDIT CACHE OUTPUT | perform track-pyin SESSION SCORE CACHE START END OUTPUT | perform track-crepe SESSION SCORE MODEL_RECORD RUNTIME_RECORD RUNTIME_DLL CACHE START END OUTPUT | perform compare-phrase SESSION SCORE PYIN_TRACK CREPE_TRACK PHONE_LEDGER HUMAN_FORM CACHE FFMPEG OUTPUT | perform analyze-rhythm-corpus JOB CACHE OUTPUT | perform compare-word-clocks JOB CACHE OUTPUT | perform compare-score-recording-shares JOB CACHE OUTPUT | perform summarize-score-share-campaign JOB CACHE OUTPUT | perform crosscheck-reference-campaign JOB CACHE OUTPUT | perform audit-score-transport JOB CACHE OUTPUT | perform compare-short-slots JOB CACHE OUTPUT | perform compare-corpus-slots CORPUS CACHE OUTPUT | perform compare-word-clock-methods JOB CACHE OUTPUT | perform calibrate-word-clocks JOB CACHE OUTPUT | perform audit-dry SESSION CANDIDATE MIX_JOB CACHE OUTPUT | perform mix-passage SESSION CANDIDATE MIX_JOB CACHE OUTPUT_DIR | perform assemble-song JOB CACHE OUTPUT_DIR"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_cache_locator_before_reading_file() {
        let asset = json!({"sha256": "0".repeat(64), "cache_uri": "cache://sha256/not-the-hash", "bytes": 1});
        assert!(asset_path(Path::new("unused"), &asset).is_err());
    }
    #[test]
    fn rejects_non_normal_bundle_paths() {
        let relative = Path::new("../outside");
        assert!(
            !relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
        );
    }
    #[test]
    fn installed_singer_id_allows_version_dots_without_path_components() {
        assert!(valid_singer_id("Kuroki-Kasori-nJ-0.2.1"));
        for invalid in ["..", ".hidden", "", "../outside", "a/b", "a\\b"] {
            assert!(!valid_singer_id(invalid));
        }
    }
    #[test]
    fn singer_inventory_separates_nested_vocoder_and_rejects_other_extras() {
        let root = std::env::temp_dir().join(format!("perform-split-model-{}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::create_dir_all(root.join("dsvocoder")).unwrap();
        fs::write(root.join("voice.onnx"), b"singer").unwrap();
        fs::write(root.join("dsvocoder").join("vocoder.onnx"), b"vocoder").unwrap();
        let mut singer = HashSet::new();
        collect_files(&root, &root, &mut singer, true).unwrap();
        assert_eq!(singer, HashSet::from([PathBuf::from("voice.onnx")]));
        let mut legacy_singer = HashSet::new();
        collect_files(&root, &root, &mut legacy_singer, false).unwrap();
        assert_eq!(
            legacy_singer,
            HashSet::from([
                PathBuf::from("voice.onnx"),
                PathBuf::from("dsvocoder/vocoder.onnx"),
            ])
        );
        let mut vocoder = HashSet::new();
        collect_files(
            &root.join("dsvocoder"),
            &root.join("dsvocoder"),
            &mut vocoder,
            false,
        )
        .unwrap();
        assert_eq!(vocoder, HashSet::from([PathBuf::from("vocoder.onnx")]));
        fs::write(root.join("unexpected.txt"), b"extra").unwrap();
        singer.clear();
        collect_files(&root, &root, &mut singer, true).unwrap();
        assert!(singer.contains(&PathBuf::from("unexpected.txt")));
        fs::remove_dir_all(root).unwrap();
    }
}
