//! Bind a prepared score to one registered local synthetic singer.

use crate::{asset_path, cache_output, digest, field, read_json};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn checked_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn bind(preparation: &Value, profile: &Value, cache: &Path) -> Result<(Value, Value)> {
    ensure!(
        field(preparation, "schema")? == "perform.score-preparation-receipt.v1"
            && field(preparation, "selection_state")? == "technical-audition-only",
        "invalid score preparation receipt"
    );
    for key in [
        "session",
        "imported_score",
        "score_candidate",
        "effective_score",
        "singer_free_ustx",
    ] {
        asset_path(cache, &preparation[key])?;
    }
    ensure!(
        field(profile, "schema")? == "perform.openutau-preview-profile.v1"
            && field(profile, "selection_state")? == "technical-audition-only"
            && field(profile, "voice_kind")? == "synthetic"
            && field(profile, "engine_id")? == "openutau-diffsinger"
            && field(profile, "processing_mode")? == "local"
            && field(profile, "license_scope")? == "private-technical-audition-only",
        "only a scoped local synthetic singer is supported"
    );
    ensure!(
        matches!(field(profile, "language")?, "es" | "en")
            && profile["language"] == preparation["language"],
        "singer language differs from prepared score"
    );
    let singer_id = field(profile, "singer_id")?;
    ensure!(
        checked_id(singer_id) && checked_id(field(profile, "profile_id")?),
        "invalid singer/profile ID"
    );
    let phonemizer = field(profile, "phonemizer")?;
    ensure!(
        phonemizer.starts_with("OpenUtau.Core.") && !phonemizer.contains(['\n', '\r']),
        "invalid phonemizer"
    );
    ensure!(
        !field(profile, "voice_color")?.trim().is_empty(),
        "missing voice color"
    );
    ensure!(
        profile["vocal_gain"]
            .as_f64()
            .is_some_and(|gain| gain.is_finite() && (0.0..=4.0).contains(&gain)),
        "invalid vocal gain"
    );
    for key in ["runtime_core", "terms"] {
        asset_path(cache, &profile[key])?;
    }
    let singer: Value = read_json(&asset_path(cache, &profile["singer_bundle"])?)?;
    let vocoder: Value = read_json(&asset_path(cache, &profile["vocoder_bundle"])?)?;
    ensure!(
        field(&singer, "schema")? == "perform.model-bundle.v1"
            && field(&singer, "component_kind")? == "singer"
            && field(&singer, "voice_kind")? == "synthetic"
            && field(&singer, "selection_state")? == "technical-audition-only"
            && field(&vocoder, "schema")? == "perform.model-bundle.v1"
            && field(&vocoder, "component_kind")? == "vocoder"
            && field(&vocoder, "selection_state")? == "technical-audition-only",
        "invalid synthetic model bundles"
    );
    let source: Value = serde_yaml::from_str(&fs::read_to_string(asset_path(
        cache,
        &preparation["singer_free_ustx"],
    )?)?)?;
    let tracks = source["tracks"].as_array().context("missing USTX tracks")?;
    let parts = source["voice_parts"]
        .as_array()
        .context("missing USTX voice parts")?;
    ensure!(
        tracks.len() == 1 && parts.len() == 1 && parts[0]["track_no"] == 0,
        "single-lane singer binding required"
    );
    ensure!(
        tracks[0]["singer"] == "" && tracks[0]["phonemizer"] == "",
        "USTX is already singer-bound"
    );
    let mut bound = source.clone();
    bound["tracks"][0]["singer"] = json!(singer_id);
    bound["tracks"][0]["phonemizer"] = json!(phonemizer);
    bound["tracks"][0]["track_name"] = json!(format!("{singer_id} · technical audition"));
    let metadata = json!({"singer_model_id":field(&singer,"model_id")?,"vocoder_model_id":field(&vocoder,"model_id")?});
    Ok((bound, metadata))
}

pub fn bind_singer(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 5,
        "usage: perform bind-singer SCORE_PREPARATION_RECEIPT PROFILE CACHE OUTPUT_DIR"
    );
    let receipt_path = Path::new(&args[1]);
    let profile_path = Path::new(&args[2]);
    let cache = Path::new(&args[3]);
    let output = Path::new(&args[4]);
    ensure!(
        !output.exists(),
        "refusing to overwrite singer binding output"
    );
    let receipt_sha = digest(receipt_path)?;
    let profile_sha = digest(profile_path)?;
    let receipt = read_json(receipt_path)?;
    let profile = read_json(profile_path)?;
    let receipt_asset = asset_path(
        cache,
        &json!({"sha256":receipt_sha,"bytes":fs::metadata(receipt_path)?.len(),"cache_uri":format!("cache://sha256/{receipt_sha}")}),
    )?;
    let profile_asset = asset_path(
        cache,
        &json!({"sha256":profile_sha,"bytes":fs::metadata(profile_path)?.len(),"cache_uri":format!("cache://sha256/{profile_sha}")}),
    )?;
    ensure!(
        receipt_asset.is_file() && profile_asset.is_file(),
        "binding inputs unavailable"
    );
    let (bound, metadata) = bind(&receipt, &profile, cache)?;
    fs::create_dir_all(output)?;
    let ustx_path = output.join("singer.ustx");
    fs::write(&ustx_path, serde_yaml::to_string(&bound)?)?;
    let mut ustx_asset = cache_output(cache, &ustx_path)?;
    let ustx_id = format!("bind-{}-singer-ustx", &field(&ustx_asset, "sha256")?[..20]);
    ustx_asset["logical_id"] = json!(ustx_id);
    let job = json!({"schema":"perform.openutau-job.v1","job_id":format!("bind-{}", &digest(&ustx_path)?[..20]),
        "selection_state":"technical-audition-only","language":profile["language"],
        "singer_id":profile["singer_id"],"voice_color":profile["voice_color"],
        "singer_model_id":metadata["singer_model_id"],"vocoder_model_id":metadata["vocoder_model_id"],
        "singer_bundle_sha256":profile["singer_bundle"]["sha256"],
        "vocoder_bundle_sha256":profile["vocoder_bundle"]["sha256"],
        "ustx":ustx_asset,"runtime_core":profile["runtime_core"]});
    let job_path = output.join("engine-job.json");
    fs::write(
        &job_path,
        format!("{}\n", serde_json::to_string_pretty(&job)?),
    )?;
    let job_asset = cache_output(cache, &job_path)?;
    let binding = json!({"schema":"perform.singer-binding-receipt.v1","selection_state":"technical-audition-only",
        "score_preparation":{"sha256":receipt_sha,"bytes":fs::metadata(receipt_path)?.len(),"cache_uri":format!("cache://sha256/{receipt_sha}")},
        "profile":{"sha256":profile_sha,"bytes":fs::metadata(profile_path)?.len(),"cache_uri":format!("cache://sha256/{profile_sha}")},
        "singer_ustx":ustx_asset,"engine_job":job_asset,
        "claim_boundary":"Local synthetic singer job only; no score, singer, performance or release approval."});
    let binding_path = output.join("receipt.json");
    fs::write(
        &binding_path,
        format!("{}\n", serde_json::to_string_pretty(&binding)?),
    )?;
    cache_output(cache, &binding_path)?;
    println!("{}", binding_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cached(cache: &Path, bytes: &[u8]) -> Value {
        use sha2::{Digest, Sha256};
        let sha = format!("{:x}", Sha256::digest(bytes));
        let path = cache
            .join("objects")
            .join("sha256")
            .join(&sha[..2])
            .join(&sha);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        json!({"sha256":sha,"bytes":bytes.len(),"cache_uri":format!("cache://sha256/{sha}")})
    }

    #[test]
    fn synthetic_single_lane_binds_and_rejects_role_or_rights_mismatch() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("perform-bind-{}-{nonce}", std::process::id()));
        let cache = root.join("cache");
        let common = cached(&cache, b"fixture");
        let free = cached(&cache, b"tracks:\n  - singer: ''\n    phonemizer: ''\nvoice_parts:\n  - track_no: 0\n    notes: []\n");
        let singer = cached(&cache, serde_json::to_string(&json!({"schema":"perform.model-bundle.v1","component_kind":"singer","voice_kind":"synthetic","selection_state":"technical-audition-only","model_id":"test-singer"})).unwrap().as_bytes());
        let vocoder = cached(&cache, serde_json::to_string(&json!({"schema":"perform.model-bundle.v1","component_kind":"vocoder","selection_state":"technical-audition-only","model_id":"test-vocoder"})).unwrap().as_bytes());
        let preparation = json!({"schema":"perform.score-preparation-receipt.v1","selection_state":"technical-audition-only","language":"es",
            "session":common,"imported_score":common,"score_candidate":common,"effective_score":common,"singer_free_ustx":free});
        let profile = json!({"schema":"perform.openutau-preview-profile.v1","profile_id":"test","selection_state":"technical-audition-only",
            "voice_kind":"synthetic","engine_id":"openutau-diffsinger","processing_mode":"local","license_scope":"private-technical-audition-only",
            "language":"es","singer_id":"singer1","phonemizer":"OpenUtau.Core.DiffSinger.Phonemizer","voice_color":"default","vocal_gain":1.0,
            "runtime_core":common,"terms":common,"singer_bundle":singer,"vocoder_bundle":vocoder});
        let (ustx, models) = bind(&preparation, &profile, &cache).unwrap();
        assert_eq!(ustx["tracks"][0]["singer"], "singer1");
        assert_eq!(models["singer_model_id"], "test-singer");
        let mut bad = profile.clone();
        bad["voice_kind"] = json!("human");
        assert!(bind(&preparation, &bad, &cache).is_err());
        bad = profile.clone();
        bad["language"] = json!("en");
        assert!(bind(&preparation, &bad, &cache).is_err());
        let two = cached(&cache, b"tracks:\n  - singer: ''\n    phonemizer: ''\n  - singer: ''\n    phonemizer: ''\nvoice_parts:\n  - track_no: 0\n    notes: []\n  - track_no: 1\n    notes: []\n");
        let mut two_lanes = preparation;
        two_lanes["singer_free_ustx"] = two;
        assert!(bind(&two_lanes, &profile, &cache).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
