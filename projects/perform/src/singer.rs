//! Bind a prepared score to one registered local synthetic singer.

use crate::{
    asset_path, cache_output, digest, field, read_json, score::ustx_note_clock, valid_singer_id,
};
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

pub(crate) fn verify_singer_role(
    profile: &Value,
    singer: &Value,
    cache: &Path,
) -> Result<Option<String>> {
    let Some(role) = profile.get("role").and_then(Value::as_str) else {
        return Ok(None);
    };
    ensure!(
        matches!(role, "male" | "female"),
        "unsupported singer profile role"
    );
    ensure!(
        singer["vocal_role"] == role,
        "singer model role differs from profile"
    );
    let evidence: Value = read_json(&asset_path(cache, &singer["role_evidence"])?)?;
    ensure!(
        field(&evidence, "schema")? == "perform.singer-role-evidence.v1"
            && evidence["vocal_role"] == role
            && evidence["model_id"] == singer["model_id"]
            && evidence["singer_id"] == profile["singer_id"]
            && field(&evidence, "evidence_state")? == "provider-source-recorded",
        "singer role evidence differs from model or profile"
    );
    let sources = evidence["provider_sources"]
        .as_array()
        .context("missing provider role sources")?;
    ensure!(!sources.is_empty(), "missing provider role sources");
    for source in sources {
        ensure!(
            field(source, "url")?.starts_with("https://"),
            "invalid provider role source URL"
        );
        asset_path(cache, &source["snapshot"])?;
    }
    Ok(Some(role.to_owned()))
}

fn bind(
    preparation: &Value,
    profile: &Value,
    cache: &Path,
    role: Option<&str>,
) -> Result<(Value, Value)> {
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
        valid_singer_id(singer_id) && checked_id(field(profile, "profile_id")?),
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
    verify_singer_role(profile, &singer, cache)?;
    let source: Value = serde_yaml::from_str(&fs::read_to_string(asset_path(
        cache,
        &preparation["singer_free_ustx"],
    )?)?)?;
    let tracks = source["tracks"].as_array().context("missing USTX tracks")?;
    let parts = source["voice_parts"]
        .as_array()
        .context("missing USTX voice parts")?;
    let effective = read_json(&asset_path(cache, &preparation["effective_score"])?)?;
    ensure!(
        field(&effective, "schema")? == "perform.performance-score.v1",
        "invalid effective score"
    );
    let notes = effective["notes"]
        .as_array()
        .context("missing effective score notes")?;
    let session = read_json(&asset_path(cache, &preparation["session"])?)?;
    let passage_start = session["passage"]["start"]
        .as_f64()
        .context("missing session passage start")?;
    ensure!(passage_start.is_finite(), "invalid session passage start");
    let mut lanes = Vec::<&str>::new();
    for note in notes {
        let lane = field(note, "lane")?;
        if !lanes.contains(&lane) {
            lanes.push(lane);
        }
    }
    let selected = if let Some(role) = role {
        ensure!(
            matches!(role, "male" | "female"),
            "role binding currently supports male or female solo lanes"
        );
        ensure!(
            profile["role"] == role,
            "singer profile role differs from requested score lane"
        );
        ensure!(
            tracks.len() == lanes.len() && parts.len() == lanes.len(),
            "score and USTX lane counts differ"
        );
        let index = lanes
            .iter()
            .position(|lane| *lane == role)
            .context("requested role absent from score")?;
        ensure!(
            field(&tracks[index], "track_name")?.starts_with(&format!("{role} ·")),
            "USTX track role differs from score"
        );
        index
    } else {
        ensure!(
            tracks.len() == 1 && parts.len() == 1 && lanes.len() == 1,
            "single-lane singer binding required"
        );
        if let Some(declared_role) = profile.get("role").and_then(Value::as_str) {
            ensure!(
                matches!(declared_role, "male" | "female"),
                "unsupported profile role"
            );
            ensure!(
                !notes.is_empty() && notes.iter().all(|note| note["lane"] == declared_role),
                "singer profile role differs from prepared score lane"
            );
        }
        0
    };
    let selected_lane = lanes[selected];
    let part_notes = parts[selected]["notes"]
        .as_array()
        .context("missing USTX selected notes")?;
    let score_notes = notes
        .iter()
        .filter(|note| note["lane"] == selected_lane)
        .collect::<Vec<_>>();
    ensure!(
        !score_notes.is_empty() && part_notes.len() == score_notes.len(),
        "USTX selected note count differs from score"
    );
    for (part_note, score_note) in part_notes.iter().zip(score_notes) {
        let (position, duration) = ustx_note_clock(score_note, passage_start)?;
        ensure!(
            part_note["lyric"] == score_note["lyric"]
                && part_note["tone"] == score_note["pitch"]
                && part_note["position"] == position
                && part_note["duration"] == duration,
            "USTX selected note differs from score"
        );
    }
    ensure!(
        parts[selected]["track_no"] == selected
            && tracks[selected]["singer"] == ""
            && tracks[selected]["phonemizer"] == "",
        "selected USTX lane is not singer-free"
    );
    let mut bound = source.clone();
    bound["tracks"] = json!([tracks[selected].clone()]);
    let mut part = parts[selected].clone();
    part["track_no"] = json!(0);
    bound["voice_parts"] = json!([part]);
    bound["tracks"][0]["singer"] = json!(singer_id);
    bound["tracks"][0]["phonemizer"] = json!(phonemizer);
    bound["tracks"][0]["track_name"] = json!(format!("{singer_id} · technical audition"));
    let metadata = json!({"singer_model_id":field(&singer,"model_id")?,"vocoder_model_id":field(&vocoder,"model_id")?});
    Ok((bound, metadata))
}

pub fn bind_singer(args: &[String]) -> Result<()> {
    bind_singer_impl(args, None)
}

pub fn bind_role(args: &[String]) -> Result<()> {
    ensure!(
        args.len() == 6,
        "usage: perform bind-role SCORE_PREPARATION_RECEIPT PROFILE ROLE CACHE OUTPUT_DIR"
    );
    bind_singer_impl(
        &[
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[4].clone(),
            args[5].clone(),
        ],
        Some(&args[3]),
    )
}

fn bind_singer_impl(args: &[String], role: Option<&str>) -> Result<()> {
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
    let (bound, metadata) = bind(&receipt, &profile, cache, role)?;
    fs::create_dir_all(output)?;
    let ustx_path = output.join("singer.ustx");
    fs::write(&ustx_path, serde_yaml::to_string(&bound)?)?;
    let mut ustx_asset = cache_output(cache, &ustx_path)?;
    let ustx_id = format!("bind-{}-singer-ustx", &field(&ustx_asset, "sha256")?[..20]);
    ustx_asset["logical_id"] = json!(ustx_id);
    let job = json!({"schema":"perform.openutau-job.v1","job_id":format!("bind-{}", &digest(&ustx_path)?[..20]),
        "selection_state":"technical-audition-only","language":profile["language"],
        "role":profile["role"],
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
    let mut binding = json!({"schema":"perform.singer-binding-receipt.v1","selection_state":"technical-audition-only",
        "score_preparation":{"sha256":receipt_sha,"bytes":fs::metadata(receipt_path)?.len(),"cache_uri":format!("cache://sha256/{receipt_sha}")},
        "profile":{"sha256":profile_sha,"bytes":fs::metadata(profile_path)?.len(),"cache_uri":format!("cache://sha256/{profile_sha}")},
        "singer_ustx":ustx_asset,"engine_job":job_asset,
        "claim_boundary":"Local synthetic singer job only; no score, singer, performance or release approval."});
    if let Some(role) = role {
        binding["role"] = json!(role);
    }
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
        let free = cached(&cache, b"tracks:\n  - singer: ''\n    phonemizer: ''\nvoice_parts:\n  - track_no: 0\n    notes:\n      - lyric: sol\n        tone: 55\n        position: 0\n        duration: 480\n");
        let singer = cached(&cache, serde_json::to_string(&json!({"schema":"perform.model-bundle.v1","component_kind":"singer","voice_kind":"synthetic","selection_state":"technical-audition-only","model_id":"test-singer"})).unwrap().as_bytes());
        let vocoder = cached(&cache, serde_json::to_string(&json!({"schema":"perform.model-bundle.v1","component_kind":"vocoder","selection_state":"technical-audition-only","model_id":"test-vocoder"})).unwrap().as_bytes());
        let session = cached(&cache, br#"{"passage":{"start":10.0}}"#);
        let single_score = cached(&cache, br#"{"schema":"perform.performance-score.v1","notes":[{"lane":"male","lyric":"sol","pitch":55,"start":10.0,"end":10.5}]}"#);
        let preparation = json!({"schema":"perform.score-preparation-receipt.v1","selection_state":"technical-audition-only","language":"es",
            "session":session,"imported_score":common,"score_candidate":common,"effective_score":single_score,"singer_free_ustx":free});
        let profile = json!({"schema":"perform.openutau-preview-profile.v1","profile_id":"test","selection_state":"technical-audition-only",
            "voice_kind":"synthetic","engine_id":"openutau-diffsinger","processing_mode":"local","license_scope":"private-technical-audition-only",
            "language":"es","singer_id":"singer1","phonemizer":"OpenUtau.Core.DiffSinger.Phonemizer","voice_color":"default","vocal_gain":1.0,
            "runtime_core":common,"terms":common,"singer_bundle":singer,"vocoder_bundle":vocoder});
        let (ustx, models) = bind(&preparation, &profile, &cache, None).unwrap();
        assert_eq!(ustx["tracks"][0]["singer"], "singer1");
        assert_eq!(models["singer_model_id"], "test-singer");
        let mut bad = profile.clone();
        bad["voice_kind"] = json!("human");
        assert!(bind(&preparation, &bad, &cache, None).is_err());
        bad = profile.clone();
        bad["language"] = json!("en");
        assert!(bind(&preparation, &bad, &cache, None).is_err());
        bad = profile.clone();
        bad["role"] = json!("female");
        assert!(bind(&preparation, &bad, &cache, None).is_err());
        let two = cached(&cache, "tracks:\n  - singer: ''\n    phonemizer: ''\n    track_name: 'male · es · unselected'\n  - singer: ''\n    phonemizer: ''\n    track_name: 'female · es · unselected'\nvoice_parts:\n  - track_no: 0\n    notes:\n      - lyric: sol\n        tone: 55\n        position: 0\n        duration: 480\n  - track_no: 1\n    notes:\n      - lyric: luz\n        tone: 62\n        position: 480\n        duration: 480\n".as_bytes());
        let mut two_lanes = preparation;
        two_lanes["singer_free_ustx"] = two;
        two_lanes["session"] = cached(&cache, br#"{"passage":{"start":10.0}}"#);
        assert!(bind(&two_lanes, &profile, &cache, None).is_err());
        two_lanes["effective_score"] = cached(
            &cache,
            serde_json::to_string(&json!({
                "schema":"perform.performance-score.v1","notes":[
                    {"lane":"male","lyric":"sol","pitch":55,"start":10.0,"end":10.5},{"lane":"female","lyric":"luz","pitch":62,"start":10.5,"end":11.0}]
            }))
            .unwrap()
            .as_bytes(),
        );
        let mut female = profile.clone();
        female["role"] = json!("female");
        let evidence = cached(&cache, serde_json::to_string(&json!({
            "schema":"perform.singer-role-evidence.v1","evidence_state":"provider-source-recorded",
            "singer_id":"singer1","model_id":"test-singer","vocal_role":"female",
            "provider_sources":[{"url":"https://example.org/singer","snapshot":common}]
        })).unwrap().as_bytes());
        female["singer_bundle"] = cached(&cache, serde_json::to_string(&json!({
            "schema":"perform.model-bundle.v1","component_kind":"singer","voice_kind":"synthetic",
            "selection_state":"technical-audition-only","model_id":"test-singer",
            "vocal_role":"female","role_evidence":evidence
        })).unwrap().as_bytes());
        let (female_ustx, _) = bind(&two_lanes, &female, &cache, Some("female")).unwrap();
        assert_eq!(female_ustx["tracks"].as_array().unwrap().len(), 1);
        assert_eq!(female_ustx["voice_parts"][0]["track_no"], 0);
        assert_eq!(female_ustx["voice_parts"][0]["notes"][0]["lyric"], "luz");
        let mut wrong_clock = two_lanes.clone();
        wrong_clock["effective_score"] = cached(
            &cache,
            serde_json::to_string(&json!({
                "schema":"perform.performance-score.v1","notes":[
                    {"lane":"male","lyric":"sol","pitch":55,"start":10.0,"end":10.5},
                    {"lane":"female","lyric":"luz","pitch":62,"start":10.5,"end":11.25}]
            }))
            .unwrap()
            .as_bytes(),
        );
        assert!(bind(&wrong_clock, &female, &cache, Some("female")).is_err());
        let mut displaced_ustx = two_lanes.clone();
        let shifted =
            fs::read_to_string(asset_path(&cache, &two_lanes["singer_free_ustx"]).unwrap())
                .unwrap()
                .replace("position: 480", "position: 481");
        displaced_ustx["singer_free_ustx"] = cached(&cache, shifted.as_bytes());
        assert!(bind(&displaced_ustx, &female, &cache, Some("female")).is_err());
        let mut wrong_score = two_lanes.clone();
        wrong_score["effective_score"] = cached(&cache, serde_json::to_string(&json!({
            "schema":"perform.performance-score.v1","notes":[
                {"lane":"male","lyric":"sol","pitch":55,"start":10.0,"end":10.5},{"lane":"female","lyric":"luz","pitch":63,"start":10.5,"end":11.0}]
        })).unwrap().as_bytes());
        assert!(bind(&wrong_score, &female, &cache, Some("female")).is_err());
        let mut wrong_role = female.clone();
        wrong_role["role"] = json!("male");
        assert!(bind(&two_lanes, &wrong_role, &cache, Some("female")).is_err());
        assert!(bind(&two_lanes, &female, &cache, Some("chorus")).is_err());
        assert!(bind(&two_lanes, &female, &cache, Some("duet")).is_err());
        let mut false_male = female.clone();
        false_male["role"] = json!("male");
        assert!(bind(&two_lanes, &false_male, &cache, Some("male")).is_err());
        let mut missing_evidence = female.clone();
        missing_evidence["singer_bundle"] = singer;
        assert!(bind(&two_lanes, &missing_evidence, &cache, Some("female")).is_err());
        let receipt_path = root.join("score-preparation.json");
        let profile_path = root.join("female-profile.json");
        fs::write(&receipt_path, serde_json::to_vec(&two_lanes).unwrap()).unwrap();
        fs::write(&profile_path, serde_json::to_vec(&female).unwrap()).unwrap();
        cached(&cache, &fs::read(&receipt_path).unwrap());
        cached(&cache, &fs::read(&profile_path).unwrap());
        let output = root.join("female-output");
        bind_role(&[
            "bind-role".to_owned(),
            receipt_path.display().to_string(),
            profile_path.display().to_string(),
            "female".to_owned(),
            cache.display().to_string(),
            output.display().to_string(),
        ])
        .unwrap();
        let binding = read_json(&output.join("receipt.json")).unwrap();
        assert_eq!(binding["role"], "female");
        let job = read_json(&output.join("engine-job.json")).unwrap();
        assert_eq!(job["language"], "es");
        assert_eq!(job["singer_id"], "singer1");
        assert_eq!(job["role"], "female");
        assert!(
            bind_role(&[
                "bind-role".to_owned(),
                receipt_path.display().to_string(),
                profile_path.display().to_string(),
                "female".to_owned(),
                cache.display().to_string(),
                output.display().to_string(),
            ])
            .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
}
