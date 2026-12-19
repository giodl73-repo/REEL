//! Music-side operations required to check an arrangement candidate.

use std::path::Path;

use anyhow::Result;

use crate::{arrangement_plan, export::ScoreExportPlan, model};

pub struct ArrangementValidationOperations {
    pub validate_plan: fn(&Path) -> Result<arrangement_plan::ValidationReport>,
    pub load_plan: fn(&Path) -> Result<arrangement_plan::ArrangementPlan>,
    pub validate_model: fn(&Path) -> Result<model::ValidationReport>,
    pub load_model: fn(&Path) -> Result<model::MusicModel>,
    pub load_draft_source_model: fn(&Path) -> Result<model::MusicModel>,
    pub load_export_plan: fn(&Path) -> Result<ScoreExportPlan>,
}
