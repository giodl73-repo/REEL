//! Storage configuration and capacity rules shared by job adapters.

use crate::Result;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PathPolicy {
    /// Compatibility for existing consumers that have not adopted a generic profile.
    #[default]
    LegacyCaminos,
    /// Tier roles and explicit configured roots define placement, independent of drive letters.
    ConfiguredLocalRoots,
}

#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub path_policy: PathPolicy,
    pub cache_roots: Vec<PathBuf>,
    #[serde(default)]
    pub archive_roots: Vec<PathBuf>,
    #[serde(default)]
    pub capacity: Policy,
    #[serde(default)]
    pub coordination_root: Option<PathBuf>,
    #[serde(default)]
    pub transfer_cache: Option<PathBuf>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub minimum_free_bytes: u64,
    pub minimum_free_basis_points: u64,
    pub max_object_bytes: u64,
    pub tier_minimum_free_bytes: BTreeMap<PathBuf, u64>,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            minimum_free_bytes: 10 * 1024 * 1024 * 1024,
            minimum_free_basis_points: 500,
            max_object_bytes: 8 * 1024 * 1024 * 1024,
            tier_minimum_free_bytes: BTreeMap::new(),
        }
    }
}
impl Policy {
    pub fn validate(&self) -> Result<()> {
        if self.minimum_free_basis_points > 10_000 || self.max_object_bytes == 0 {
            return Err("Invalid capacity policy".into());
        }
        Ok(())
    }
    pub fn fits(&self, free: u64, total: u64, reserved: u64, budget: u64) -> bool {
        let fraction =
            (u128::from(total) * u128::from(self.minimum_free_basis_points) / 10_000) as u64;
        let reserve = self.minimum_free_bytes.max(fraction);
        free.saturating_sub(reserve).saturating_sub(reserved) >= budget
            && budget <= self.max_object_bytes
    }
}
