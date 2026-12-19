use reel_music_contract::validation_input::ValidationInput;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::{hash::canonical_sha256, nonempty, validate_authority, validate_sha256};

pub fn load_with_inputs(
    path: &Path,
    inputs: &mut crate::validation_inputs::ValidationInputs<'_>,
) -> Result<SourceManifest> {
    load_from(path, inputs)
}

pub fn validate_with_inputs(
    path: &Path,
    inputs: &mut crate::validation_inputs::ValidationInputs<'_>,
) -> Result<ValidationReport> {
    validate_from(path, inputs)
}

pub use reel_music_contract::source::{
    Egress, Media, NetworkPolicy, RawPcmFormat, SCHEMA, SourceManifest, ValidationReport,
};

pub fn load(path: &Path) -> Result<SourceManifest> {
    load_from(
        path,
        &mut crate::validation_inputs::ValidationInputs::filesystem(),
    )
}
pub(crate) fn load_from(path: &Path, inputs: &mut dyn ValidationInput) -> Result<SourceManifest> {
    let bytes = inputs
        .read(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    serde_yaml::from_slice(&bytes)
        .with_context(|| format!("music source is not valid YAML: {}", path.display()))
}

pub fn validate(path: &Path) -> Result<ValidationReport> {
    validate_from(
        path,
        &mut crate::validation_inputs::ValidationInputs::filesystem(),
    )
}
pub(crate) fn validate_from(
    path: &Path,
    inputs: &mut dyn ValidationInput,
) -> Result<ValidationReport> {
    let manifest = load_from(path, inputs)?;
    validate_loaded_with_inputs(path, &manifest, inputs)
}

pub fn validate_loaded(path: &Path, manifest: &SourceManifest) -> Result<ValidationReport> {
    validate_loaded_with_inputs(
        path,
        manifest,
        &mut crate::validation_inputs::ValidationInputs::filesystem(),
    )
}
fn validate_loaded_with_inputs(
    path: &Path,
    manifest: &SourceManifest,
    inputs: &mut dyn ValidationInput,
) -> Result<ValidationReport> {
    if manifest.schema != SCHEMA {
        bail!("music source schema must be {SCHEMA}");
    }
    nonempty("source_id", &manifest.source_id)?;
    validate_sha256("media.sha256", &manifest.media.sha256)?;
    validate_sha256(
        "media.decoded_pcm_sha256",
        &manifest.media.decoded_pcm_sha256,
    )?;
    manifest.media.timebase.validate()?;
    manifest.musical_timebase.validate()?;
    validate_authority(&manifest.authority)?;
    if !manifest.egress.private {
        bail!("egress.private must be true for the foundation contract");
    }
    if manifest.egress.third_party_upload {
        bail!("egress.third_party_upload must be false");
    }
    let media_path = resolve(path, &manifest.media.path);
    let media_hash = inputs.sha256(&media_path)?;
    if media_hash != manifest.media.sha256.to_lowercase() {
        bail!("media sha256 does not match media.sha256");
    }
    if media_hash != manifest.media.decoded_pcm_sha256.to_lowercase() {
        bail!("raw PCM source must have identical media and decoded PCM hashes");
    }
    let bytes = inputs.len(&media_path)?;
    let expected = manifest
        .media
        .timebase
        .samples_per_channel
        .checked_mul(u64::from(manifest.media.timebase.channels))
        .and_then(|value| value.checked_mul(manifest.media.format.bytes_per_sample()))
        .ok_or_else(|| anyhow::anyhow!("raw PCM byte count overflows u64"))?;
    if bytes != expected {
        bail!("raw PCM byte count {bytes} does not match declared timebase {expected}");
    }
    Ok(ValidationReport {
        schema: SCHEMA.into(),
        source_id: manifest.source_id.clone(),
        manifest_sha256: inputs.sha256(path)?,
        contract_sha256: canonical_sha256(manifest)?,
        media_sha256: media_hash.clone(),
        decoded_pcm_sha256: media_hash,
        sample_rate_hz: manifest.media.timebase.sample_rate_hz,
        channels: manifest.media.timebase.channels,
        samples_per_channel: manifest.media.timebase.samples_per_channel,
        bytes,
        private: manifest.egress.private,
        shareable: false,
        verified: true,
    })
}

pub(crate) fn resolve(manifest_path: &Path, value: &Path) -> PathBuf {
    if value.is_absolute() {
        value.to_path_buf()
    } else {
        manifest_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(value)
    }
}
