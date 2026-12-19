//! Recorded directory identities for bounded workspace comparisons.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceEntry {
    pub identity: String,
    pub directory: bool,
    pub bytes: u64,
    pub modified: String,
}
impl WorkspaceEntry {
    pub fn same_survivor(&self, original: &Self) -> bool {
        self.identity == original.identity
            && self.directory == original.directory
            && (self.directory
                || (self.bytes == original.bytes && self.modified == original.modified))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceSnapshot {
    pub root: WorkspaceEntry,
    pub entries: BTreeMap<String, WorkspaceEntry>,
}

impl WorkspaceSnapshot {
    pub fn is_survivor_of(&self, original: &Self) -> bool {
        self.root.same_survivor(&original.root)
            && self.entries.iter().all(|(name, entry)| {
                original
                    .entries
                    .get(name)
                    .is_some_and(|old| entry.same_survivor(old))
            })
    }
}
