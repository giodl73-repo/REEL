//! Music-side operations shared by score rendering and verification.

use std::path::Path;

use anyhow::Result;

use crate::{
    export::{PlanReport, ScoreExportPlan},
    model::{MusicModel, ValidationReport},
    validation_input::ValidationInput,
};

pub type ValidateExportPlan = fn(&Path, &Path, &mut dyn ValidationInput) -> Result<PlanReport>;

pub struct ScoreValidationOperations {
    pub validate_plan: ValidateExportPlan,
    pub load_plan: fn(&Path, &mut dyn ValidationInput) -> Result<ScoreExportPlan>,
    pub validate_model: fn(&Path, &mut dyn ValidationInput) -> Result<ValidationReport>,
    pub load_model: fn(&Path, &mut dyn ValidationInput) -> Result<MusicModel>,
}
