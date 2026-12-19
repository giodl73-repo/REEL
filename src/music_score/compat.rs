use std::path::Path;

use anyhow::Result;
use reel_music::{score_validation::operations, validation_inputs::ValidationInputs};

use super::{ExportReport, check_with_operations, render_with_operations};

pub fn render(plan_path: &Path, model_path: &Path, output_dir: &Path) -> Result<ExportReport> {
    render_with_operations(
        &operations(),
        &mut ValidationInputs::filesystem(),
        plan_path,
        model_path,
        output_dir,
    )
}

pub fn check(
    receipt_path: &Path,
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
) -> Result<ExportReport> {
    check_with_inputs(
        receipt_path,
        plan_path,
        model_path,
        output_dir,
        &mut ValidationInputs::filesystem(),
    )
}

pub fn check_with_inputs(
    receipt_path: &Path,
    plan_path: &Path,
    model_path: &Path,
    output_dir: &Path,
    inputs: &mut ValidationInputs<'_>,
) -> Result<ExportReport> {
    check_with_operations(
        &operations(),
        receipt_path,
        plan_path,
        model_path,
        output_dir,
        inputs,
    )
}
