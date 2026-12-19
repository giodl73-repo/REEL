//! Inputs shared by managed job callers and execution providers.

use crate::{resource_authority::ResourceAuthority, storage::Config};
use std::path::Path;

/// Inputs for explicitly authorized recovery of an unpublished workspace.
pub struct Salvage<'a> {
    pub workspace: &'a Path,
    pub request_sha256: &'a str,
    pub max_workspace_bytes: u64,
    pub apply: bool,
}

/// Caller-provided configuration, resource authority and retention provider.
/// The executor owns the batch type accepted by the retention provider.
pub struct RunContext<'a, R: ?Sized> {
    pub config: &'a Config,
    pub authority: &'a dyn ResourceAuthority,
    pub retention: &'a mut R,
}
