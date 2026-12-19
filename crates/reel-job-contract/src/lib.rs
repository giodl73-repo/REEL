//! Bounded job request records and structural validation shared by producers and runners.

pub mod execution;
pub mod quiet;
pub mod resource_authority;
pub mod storage;
pub mod workspace;

use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Explicit trusted-job deadlines remain finite; legacy requests default to one hour.
pub use reel_process_kit::MAX_STEP_TIMEOUT_SECONDS;
fn step_timeout_limit_default() -> u64 {
    3600
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub sha256: String,
    pub bytes: u64,
}

/// Installed runtimes need their neighboring DLLs and environment. Execute an
/// explicitly registered, hash-pinned installation instead of copying its EXE.
/// This remains a trusted-job contract, not a sandbox for arbitrary commands.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledTool {
    pub path: PathBuf,
    pub sha256: String,
    pub bytes: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub path: String,
    pub max_bytes: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub tool: String,
    pub args: Vec<String>,
    pub timeout_seconds: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    #[serde(default = "step_timeout_limit_default")]
    pub step_timeout_limit_seconds: u64,
    #[serde(default = "output_count_default")]
    pub output_count_limit: u16,
    pub budget_bytes: u64,
    pub scratch_bytes: u64,
    pub inputs: BTreeMap<String, Asset>,
    pub tools: BTreeMap<String, Asset>,
    #[serde(default)]
    pub installed_tools: BTreeMap<String, InstalledTool>,
    /// Only these inputs receive writable private copies. Others are pinned read-only views.
    #[serde(default)]
    pub writable_inputs: BTreeSet<String>,
    /// Explicit diagnostics exception; normal jobs publish and retire their workspace.
    #[serde(default)]
    pub retain_workspace: bool,
    /// Keep interrupted staging available for an explicitly authorized recovery.
    #[serde(default)]
    pub preserve_workspace_on_failure: bool,
    /// Native no-clobber producers create their own new output directories.
    #[serde(default = "prepare_output_parents_default")]
    pub prepare_output_parents: bool,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    pub steps: Vec<Step>,
    pub outputs: BTreeMap<String, Output>,
}

fn prepare_output_parents_default() -> bool {
    true
}
fn output_count_default() -> u16 {
    64
}

pub fn relative(name: &str) -> Result<PathBuf> {
    if name.is_empty() || name.len() > 200 || name.contains('\\') || name.contains(':') {
        return Err("Job path must be a bounded portable relative path".into());
    }
    for part in name.split('/') {
        let base = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with('.')
            || part.trim() != part
            || !part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_. ".contains(&c))
            || [
                "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
                "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8",
                "LPT9",
            ]
            .contains(&base.as_str())
        {
            return Err("Unsafe job path component".into());
        }
    }
    Ok(PathBuf::from(name))
}

pub fn add(total: &mut u64, amount: u64) -> Result<()> {
    *total = total.checked_add(amount).ok_or("Job budget overflow")?;
    Ok(())
}
pub fn validate(job: &Job) -> Result<()> {
    if !(1..=MAX_STEP_TIMEOUT_SECONDS).contains(&job.step_timeout_limit_seconds) {
        return Err("Invalid explicit job step deadline limit".into());
    }
    if job.steps.is_empty()
        || job.steps.len() > 64
        || job.outputs.is_empty()
        || !(1..=512).contains(&job.output_count_limit)
        || job.outputs.len() > usize::from(job.output_count_limit)
    {
        return Err("Job requires bounded steps and declared outputs".into());
    }
    let mut total = job.scratch_bytes;
    let mut paths = BTreeSet::from([
        "job.json".to_owned(),
        "result.json".to_owned(),
        "job-retirement-request.json".into(),
        "job-retirement-evidence.json.gz".into(),
        "job-retirement-register.json".into(),
    ]);
    if job
        .writable_inputs
        .iter()
        .any(|name| !job.inputs.contains_key(name))
    {
        return Err("Writable inputs must name declared inputs only".into());
    }
    for (name, asset) in job.inputs.iter().chain(job.tools.iter()) {
        relative(name)?;
        if !paths.insert(name.to_ascii_lowercase()) || !valid_oid(&asset.sha256) {
            return Err("Invalid or duplicate job input".into());
        }
        add(&mut total, asset.bytes)?;
    }
    for (name, tool) in &job.installed_tools {
        relative(name)?;
        if !paths.insert(name.to_ascii_lowercase())
            || !tool.path.is_absolute()
            || !valid_oid(&tool.sha256)
            || tool.bytes == 0
        {
            return Err("Invalid or conflicting installed tool".into());
        }
    }
    for (name, text) in &job.files {
        relative(name)?;
        if !paths.insert(name.to_ascii_lowercase()) || text.len() > 64 * 1024 {
            return Err("Invalid job control file".into());
        }
        add(&mut total, text.len() as u64)?;
    }
    for output in job.outputs.values() {
        relative(&output.path)?;
        if !paths.insert(output.path.to_ascii_lowercase()) || output.max_bytes == 0 {
            return Err("Invalid job output".into());
        }
        // Retained output plus the atomic publication copy coexist temporarily.
        add(
            &mut total,
            output
                .max_bytes
                .checked_mul(2)
                .ok_or("Output budget overflow")?,
        )?;
    }
    if total > job.budget_bytes {
        return Err(
            "Job budget does not cover inputs, scratch and atomic output publication".into(),
        );
    }
    for step in &job.steps {
        if !(job.tools.contains_key(&step.tool) || job.installed_tools.contains_key(&step.tool))
            || step.timeout_seconds == 0
            || step.timeout_seconds > job.step_timeout_limit_seconds
            || step.args.len() > 256
            || step.args.iter().any(|a| a.len() > 8192 || a.contains('\0'))
        {
            return Err("Invalid bounded job step".into());
        }
    }
    Ok(())
}

pub fn valid_oid(oid: &str) -> bool {
    oid.len() == 64
        && oid
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Bounded structural/budget preflight only; no admission, execution or IO.
pub fn check_request(bytes: &[u8]) -> Result<()> {
    parse_job(bytes).map(|_| ())
}
pub fn parse_job(bytes: &[u8]) -> Result<Job> {
    if bytes.len() > 256 * 1024 {
        return Err("Job manifest exceeds intake budget".into());
    }
    let job: Job =
        serde_json::from_str(std::str::from_utf8(bytes)?.trim_start_matches('\u{feff}'))?;
    validate(&job)?;
    Ok(job)
}
