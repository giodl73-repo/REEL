use std::path::Path;

use anyhow::Result;
use reel_music::arrangement_validation::filesystem_operations;

use super::{ValidationReport, validate_with_operations};

pub fn validate(path: &Path) -> Result<ValidationReport> {
    validate_with_operations(&filesystem_operations(), path)
}
