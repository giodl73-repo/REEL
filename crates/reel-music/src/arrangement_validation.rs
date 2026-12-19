//! Filesystem operations for arrangement candidate verification.

use std::path::Path;

use anyhow::Result;
use reel_music_contract::arrangement_validation::ArrangementValidationOperations;

use crate::{arrangement_plan, export, model, model_draft};

pub fn filesystem_operations() -> ArrangementValidationOperations {
    ArrangementValidationOperations {
        validate_plan: arrangement_plan::validate,
        load_plan: arrangement_plan::load,
        validate_model: model::validate,
        load_model: model::load,
        load_draft_source_model,
        load_export_plan: export::load,
    }
}

fn load_draft_source_model(draft_path: &Path) -> Result<model::MusicModel> {
    let draft = model_draft::load(draft_path)?;
    let model_path = draft_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(&draft.model.manifest);
    model::load(&model_path)
}
