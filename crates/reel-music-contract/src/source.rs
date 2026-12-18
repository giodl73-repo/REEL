//! Music source and PCM identity records.

use std::path::PathBuf;

use crate::{
    AuthorityRef,
    time::{AudioTimebase, MusicalTimebase},
};

use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "reel.music-source.v0.1";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceManifest {
    pub schema: String,
    pub source_id: String,
    pub media: Media,
    pub musical_timebase: MusicalTimebase,
    pub authority: AuthorityRef,
    pub egress: Egress,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Media {
    pub path: PathBuf,
    pub sha256: String,
    pub format: RawPcmFormat,
    pub timebase: AudioTimebase,
    pub decoded_pcm_sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RawPcmFormat {
    RawPcmU8,
    RawPcmS16le,
    RawPcmS24le,
    RawPcmS32le,
    RawPcmF32le,
}

impl RawPcmFormat {
    pub fn bytes_per_sample(self) -> u64 {
        match self {
            Self::RawPcmU8 => 1,
            Self::RawPcmS16le => 2,
            Self::RawPcmS24le => 3,
            Self::RawPcmS32le | Self::RawPcmF32le => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Egress {
    pub private: bool,
    pub network_policy: NetworkPolicy,
    pub third_party_upload: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum NetworkPolicy {
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationReport {
    pub schema: String,
    pub source_id: String,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub media_sha256: String,
    pub decoded_pcm_sha256: String,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub samples_per_channel: u64,
    pub bytes: u64,
    pub private: bool,
    pub shareable: bool,
    pub verified: bool,
}
