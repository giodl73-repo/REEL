//! Explicit bounded episode jobs over one frozen source and existing stores.
//! Coordinator planning grants no scene eligibility; the contained worker must
//! obtain fresh owned primary or explicit retained-output references before
//! assembling any movie; retained reuse does not assert upstream production.
use crate::tig_native_job_cli::metadata_wait::{MetadataWait, Waiting};
use crate::{
    media_runtime::{Bindings, BoundPrograms},
    tig_episode::{self, ProtectionBudget},
    tig_inputs::{ArchiveProfile, Source},
    tig_native_job_cli::preparation::Preparation,
    tig_scene,
    tig_scene_production::jobs::{self, Coordination, Identity},
};
use anyhow::{Context, Result, bail};
use reel_assets::jobs as runner;
use reel_job_contract::storage::Config;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tig_core::{
    Digest, LogicalPath, Object, identity,
    tree::{NodeStore, TreeLimits},
};
use tig_git::source::native::{context::ProductionContext, job};
use tig_store::{
    Key,
    metadata::{Checkpoint, MetadataReader, MetadataStore},
    source_claims::{self, Command, Selection, SourceJournal},
};
mod checkpoint_retention;
mod handoff;
mod planning;
mod preparation;
mod presentation;
mod records;
mod repair;
mod source_reuse;
mod worker;
pub use handoff::finish_episode;
pub use preparation::prepare;
pub use repair::bind as bind_repair;
pub use worker::worker;

const SCHEMA: &str = "reel.tig-episode-job.experimental-1";
const TICKET: &str = "reel.tig-episode-worker.experimental-1";

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Purpose {
    #[default]
    Assemble,
    VerifyComponents,
}
impl Purpose {
    fn is_assemble(&self) -> bool {
        *self == Self::Assemble
    }
}
const VERIFICATION_MARKER: &[u8] =
    b"reel.episode-purpose.experimental-1:verify-components;no-assembly;no-delivery-claim";
fn purpose_path() -> Result<LogicalPath> {
    Ok(LogicalPath::parse("input-evidence/verification/purpose")?)
}
fn check_purpose(purpose: Purpose, entries: &BTreeMap<LogicalPath, Object>) -> Result<()> {
    let expected = if purpose == Purpose::VerifyComponents {
        Some(Object::from_bytes(VERIFICATION_MARKER))
    } else {
        None
    };
    if entries.get(&purpose_path()?) != expected.as_ref() {
        bail!("episode retained execution purpose differs");
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    id: String,
    request: tig_scene::Request,
    output_id: String,
    output_definition: String,
    #[serde(default)]
    compiled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expected_master: Option<Object>,
}
impl Scene {
    fn check_master(&self, reference: &jobs::reference::ReferencePlan<'_, '_>) -> Result<()> {
        let selected = reference.selected();
        if self.expected_master.as_ref().is_some_and(|expected| {
            expected.sha256.as_str() != selected.sha256 || expected.bytes != selected.bytes
        }) {
            bail!(
                "episode scene {} selected master differs from its expected output",
                self.id
            );
        }
        Ok(())
    }
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Presentation {
    id: String,
    request: presentation::Request,
    output_id: String,
    output_definition: String,
    #[cfg(windows)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    browser: Option<presentation::Execution>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Inputs {
    #[serde(default, skip_serializing_if = "Purpose::is_assemble")]
    purpose: Purpose,
    source: Value,
    context: Selection,
    request: tig_episode::Request,
    runtime: Bindings,
    scenes: Vec<Scene>,
    presentations: Vec<Presentation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    record_outputs: Vec<crate::tig_native_job_cli::records::Spec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    git_handoff: Option<crate::tig_native_job_cli::handoff::Handoff>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    schema: String,
    inputs: Inputs,
    cache: Config,
    preparation_cache: PathBuf,
    metadata_root: PathBuf,
    metadata_minimum: Checkpoint,
    journal_root: PathBuf,
    journal_minimum: source_claims::Checkpoint,
    source_id: String,
    owner: String,
    expected_revision: u64,
    #[serde(default)]
    reuse_children: Option<Selection>,
    operation: String,
    budget_bytes: u64,
    scratch_bytes: u64,
    #[serde(default)]
    preserve_workspace_on_failure: bool,
    #[serde(default)]
    pause_after_normalized_segments: Option<usize>,
    timeout_seconds: u64,
    reference_staging_bytes: u64,
    reference_picture_processes: u16,
    max_objects: usize,
    max_logical_bytes: u64,
    outputs: BTreeMap<String, u64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ticket {
    schema: String,
    inputs: Inputs,
    metadata_root: PathBuf,
    metadata_minimum: Checkpoint,
    journal_root: PathBuf,
    journal_minimum: source_claims::Checkpoint,
    coordination_root: PathBuf,
    source_id: String,
    owner: String,
    operation: String,
    resources: Selection,
    root_revision: u64,
    recipe: Digest,
    #[serde(default)]
    preserve_workspace_on_failure: bool,
    #[serde(default)]
    pause_after_normalized_segments: Option<usize>,
    reference_staging_bytes: u64,
    reference_picture_processes: u16,
    timeout_seconds: u64,
    max_objects: usize,
    max_logical_bytes: u64,
    outputs: BTreeMap<String, u64>,
    output_roots: Vec<PathBuf>,
    #[serde(default)]
    reused_children: Option<source_reuse::Pool>,
}
fn read<T: DeserializeOwned>(path: &Path, limit: usize, expected: Option<&Object>) -> Result<T> {
    let mut raw = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut raw)?;
    if raw.len() > limit || expected.is_some_and(|pin| pin != &Object::from_bytes(&raw)) {
        bail!("episode admission bytes differ or exceed budget");
    }
    Ok(serde_json::from_value(identity::parse_json(&raw)?)?)
}
fn key(value: &str) -> Result<Key> {
    Ok(Key::parse(value)?)
}
fn runtime(programs: &BoundPrograms) -> Result<BTreeMap<LogicalPath, Object>> {
    programs
        .components()
        .map(|(name, pin)| {
            Ok((
                LogicalPath::parse(Digest::blob(name.as_bytes()).as_str())?,
                Object {
                    sha256: Digest::parse(&pin.sha256)?,
                    bytes: pin.bytes,
                },
            ))
        })
        .collect()
}
fn phase(source: &str, operation: &str, label: &str) -> Result<Key> {
    key(Digest::blob(&identity::canonical_json(
        &json!({"schema":TICKET,"source":source,"operation":operation,"phase":label}),
    )?)
    .as_str())
}
fn restore(
    inputs: &Inputs,
    root: &Path,
    minimum: &Checkpoint,
    wait: &MetadataWait,
) -> Result<(Source, ProductionContext)> {
    let mut reader = Waiting::new(wait.run(|| MetadataReader::open(root, minimum))?, wait);
    tig_episode::restore_composition_context(
        serde_json::from_value(inputs.source.clone())?,
        &inputs.request,
        &inputs.context,
        &mut reader,
        TreeLimits::default(),
    )
}
fn protection(max_objects: usize, max_logical_bytes: u64) -> Result<ProtectionBudget> {
    if max_objects == 0
        || max_objects > 1_000_000
        || max_logical_bytes == 0
        || max_logical_bytes > 9_007_199_254_740_991
    {
        bail!("invalid episode protection budget");
    }
    Ok(ProtectionBudget {
        max_objects,
        max_logical_bytes,
    })
}
fn admit(resources: &job::JobContext, budget: &ProtectionBudget) -> Result<()> {
    if resources.objects().len() > budget.max_objects
        || resources.logical_bytes() > budget.max_logical_bytes
    {
        bail!("episode complete input resource budget exceeded");
    }
    Ok(())
}
fn validate(p: &Profile) -> Result<()> {
    if p.inputs.purpose == Purpose::VerifyComponents
        && (!p.inputs.record_outputs.is_empty() || p.inputs.git_handoff.is_some())
    {
        bail!("component verification cannot emit media records or Git proposals");
    }
    let artifacts = records::limits(&p.inputs)?;
    if p.inputs
        .record_outputs
        .iter()
        .any(|spec| !p.outputs.contains_key(&spec.output))
        || artifacts.len() + p.outputs.len() + 1 > 256
    {
        bail!("episode record mapping names an undeclared output or exceeds budget");
    }
    p.cache
        .capacity
        .validate()
        .map_err(|error| anyhow::anyhow!("episode capacity policy invalid: {error}"))?;
    if p.budget_bytes > p.cache.capacity.max_object_bytes {
        bail!("episode workspace budget exceeds configured operation allowance");
    }
    let budget = protection(p.max_objects, p.max_logical_bytes)?;
    let _ = budget;
    if p.schema != SCHEMA
        || p.inputs.scenes.len() + p.inputs.presentations.len() > 128
        || p.inputs.scenes.is_empty() && p.inputs.presentations.is_empty()
        || !p.cache.cache_roots.contains(&p.preparation_cache)
        || !p.preparation_cache.is_absolute()
        || !p.preparation_cache.join("objects/sha256").is_dir()
        || !p.metadata_root.is_absolute()
        || !p.journal_root.is_absolute()
        || !(1..=runner::MAX_STEP_TIMEOUT_SECONDS).contains(&p.timeout_seconds)
        || p.pause_after_normalized_segments.is_some_and(|count| {
            !p.preserve_workspace_on_failure
                || p.inputs.purpose != Purpose::Assemble
                || !(1..=2047).contains(&count)
        })
        || p.reference_staging_bytes == 0
        || p.reference_staging_bytes > p.scratch_bytes
        || !(2..=130).contains(&p.reference_picture_processes)
        || p.outputs.is_empty()
        || p.outputs.len() > 3
        || !p.outputs.contains_key("receipt.json")
        || p.outputs.iter().any(|(name, max)| {
            !matches!(name.as_str(), "master.mkv" | "episode.mp4" | "receipt.json")
                || *max == 0
                || *max > p.budget_bytes
        })
    {
        bail!("episode profile scope, existing roots or budgets invalid");
    }
    key(&p.source_id)?;
    key(&p.owner)?;
    key(&p.operation)?;
    let root = p
        .cache
        .coordination_root
        .as_ref()
        .context("existing episode coordination root required")?;
    if !root.is_absolute()
        || !root.is_dir()
        || p.cache
            .cache_roots
            .iter()
            .any(|root| !root.is_absolute() || !root.join("objects/sha256").is_dir())
    {
        bail!("existing episode roots required");
    }
    Ok(())
}

/// Explicit execution only. Uses existing stores and runner admission; never
/// initializes caches, changes project bindings or silently approves outputs.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResumeInspection {
    workspace: PathBuf,
    request: Object,
    ticket: Object,
    completed: usize,
}

/// Inspect one explicitly named interrupted workspace. No publication or
/// mutation is performed, even if the full prefix is available.
pub fn describe_resume(profile: &Path, inspection: &Path) -> Result<Value> {
    let p: Profile = read(profile, 256 * 1024, None)?;
    let requested: ResumeInspection = read(inspection, 65536, None)?;
    if !p.preserve_workspace_on_failure || p.inputs.purpose != Purpose::Assemble {
        bail!("episode resume inspection requires checkpoint-enabled assembly");
    }
    let (cache, workspace, id) = runner::quiescent_workspace(&p.cache, &requested.workspace)
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    let guard =
        runner::open_workspace_directory(&workspace).map_err(|error| anyhow::anyhow!("{error}"))?;
    let before = runner::snapshot_owned_workspace(&p.cache, cache, guard.path())
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    let request: Value = read(
        &workspace.join("job.json"),
        256 * 1024,
        Some(&requested.request),
    )?;
    let ticket: Ticket = read(
        &workspace.join("episode-ticket.json"),
        65536,
        Some(&requested.ticket),
    )?;
    if ticket.schema != TICKET
        || !ticket.preserve_workspace_on_failure
        || ticket.pause_after_normalized_segments != p.pause_after_normalized_segments
        || request["preserve_workspace_on_failure"] != true
        || ticket.source_id != p.source_id
        || ticket.owner != p.owner
        || ticket.operation != p.operation
        || ticket.journal_root != p.journal_root
        || ticket.metadata_root != p.metadata_root
        || serde_json::to_value(&ticket.inputs)? != serde_json::to_value(&p.inputs)?
        || request["files"]["episode-ticket.json"]
            .as_str()
            .is_none_or(|raw| Object::from_bytes(raw.as_bytes()) != requested.ticket)
    {
        bail!("episode resume workspace does not belong to this request and ticket");
    }
    let mut journal = SourceJournal::open(&p.journal_root, &ticket.journal_minimum)?;
    worker::check(&ticket, &mut journal)?;
    let prefix = crate::episode_conform::describe_native_prefix(
        &workspace.join("native-normalization"),
        requested.ticket.sha256.as_str(),
        requested.completed,
    )?;
    let after = runner::snapshot_owned_workspace(&p.cache, cache, guard.path())
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    if before != after {
        bail!("episode resume workspace changed during inspection");
    }
    worker::check(&ticket, &mut journal)?;
    let marker = json!({
        "schema":"reel.native-episode-normalization-prefix.v1",
        "ticket":requested.ticket,
        "segments":prefix.segments
    });
    let marker_bytes = identity::canonical_json(&marker)?;
    if marker_bytes.len() > 256 * 1024 {
        bail!("native episode recovery marker exceeds intake bound");
    }
    let marker_path = "native-normalization/resume.json";
    let mut seeds = BTreeMap::new();
    for (path, file) in prefix.files {
        let name = Path::new("native-normalization").join(path);
        let name = name
            .to_str()
            .context("non-UTF8 checkpoint seed path")?
            .replace('\\', "/");
        seeds.insert(name, json!({"sha256":file.sha256,"bytes":file.bytes}));
    }
    let marker_pin = Object::from_bytes(&marker_bytes);
    if seeds
        .insert(marker_path.to_owned(), serde_json::to_value(&marker_pin)?)
        .is_some()
    {
        bail!("native checkpoint seed collides with its prefix marker");
    }
    let descriptor = json!({
        "schema":"reel.native-job-resume.v1",
        "job_sha256":requested.request.sha256,
        "source_job_id":id,
        "start_step":0,
        "files":seeds
    });
    if identity::canonical_json(&descriptor)?.len() > 256 * 1024 {
        bail!("native episode recovery descriptor exceeds runner intake bound");
    }
    Ok(json!({
        "schema":"reel.native-episode-resume-inspection.v1",
        "request":requested.request,
        "marker":{"path":marker_path,"object":marker_pin,
            "utf8":std::str::from_utf8(&marker_bytes)?},
        "descriptor":descriptor,
        "retained":false,
        "workspace_retained":true
    }))
}

pub fn retain_resume(profile: &Path, inspection: &Path) -> Result<Value> {
    checkpoint_retention::retain(profile, inspection)
}

pub fn resume_episode(profile: &Path, inspection: &Path, retained: &Path) -> Result<Value> {
    checkpoint_retention::resume(profile, inspection, retained)
}

pub fn run(path: &Path) -> Result<Value> {
    run_for(path, Purpose::Assemble)
}
/// Explicit contained component checks; no parent movie or delivery record.
pub fn verify_components(path: &Path) -> Result<Value> {
    run_for(path, Purpose::VerifyComponents)
}
fn run_for(path: &Path, purpose: Purpose) -> Result<Value> {
    let p: Profile = read(path, 128 * 1024, None)?;
    validate(&p)?;
    if p.inputs.purpose != purpose {
        bail!("episode profile purpose differs from command");
    }
    let wait = MetadataWait::default();
    let programs = BoundPrograms::bind(&p.inputs.runtime)?;
    let coordination = Coordination {
        root: p
            .cache
            .coordination_root
            .clone()
            .context("coordination root missing")?,
    };
    let identity = Identity {
        source: key(&p.source_id)?,
        owner: key(&p.owner)?,
    };
    let mut journal =
        wait.run_source(|| SourceJournal::open(&p.journal_root, &p.journal_minimum))?;
    let prepare_operation = phase(&p.source_id, &p.operation, "prepare")?;
    if let Some(current) = wait.run_source(|| journal.source(&identity.source))? {
        if current.owner != identity.owner {
            bail!("episode source owner differs");
        }
        if let Some(pending) = current.pending {
            // Only a recorded prepare for this exact operation may proceed.
            // The subsequent prepare replays against the rebuilt resource root.
            let command = Command::Prepare {
                source: identity.source.clone(),
                owner: identity.owner.clone(),
                expected_revision: p.expected_revision,
                selection: pending.selection,
            };
            let recorded = wait.run_source(|| {
                SourceJournal::acknowledge(
                    &p.journal_root,
                    &p.journal_minimum,
                    prepare_operation.clone(),
                    command.clone(),
                )
            })?;
            if recorded.reference != pending.reference
                || recorded.source_revision != current.revision
            {
                bail!("episode pending prepare differs from original operation");
            }
        } else if current.revision != p.expected_revision {
            bail!("episode source revision differs");
        }
    } else if p.expected_revision != 0 {
        bail!("episode source missing");
    }
    let reused_children = source_reuse::resolve(&p)?;
    source_reuse::check_retired(&p, reused_children.as_ref(), &mut journal)?;
    let preparation = Preparation::open_on(
        &p.cache,
        &p.journal_root,
        &p.preparation_cache,
        2 * (p.inputs.scenes.len() + p.inputs.presentations.len()) as u64 + 2,
    )?;
    let (mut source, context) = restore(&p.inputs, &p.metadata_root, &p.metadata_minimum, &wait)?;
    records::prepare(
        &p.inputs,
        &p.metadata_root,
        &p.metadata_minimum,
        &context,
        &p.cache.cache_roots,
    )?;
    // Availability is independent of eligibility. Catch missing retained masters
    // before compiling every child or adopting any source. The worker still
    // obtains its own guarded bytes and fresh primary-reference proofs.
    for component in tig_episode::plan(&mut source, &p.inputs.request)?.components {
        let selected = crate::scene_delivery::FileRef {
            path: component.record.id.clone().into(),
            sha256: component.selected.sha256.as_str().into(),
            bytes: component.selected.bytes,
        };
        source
            .prepare_files(std::slice::from_ref(&selected))
            .with_context(|| {
                format!(
                    "episode component {} selected object {} ({} bytes) unavailable",
                    component.segment_id,
                    component.selected.sha256.as_str(),
                    component.selected.bytes,
                )
            })?;
    }
    let mut store = Waiting::new(
        wait.run(|| MetadataStore::open(&p.metadata_root, &p.metadata_minimum))?,
        &wait,
    );
    let root = planning::freeze(
        &p.inputs,
        &mut source,
        &context,
        &programs,
        &mut store,
        preparation.path(),
    )?;
    if !p.outputs.keys().eq(root.outputs.iter()) {
        bail!("episode output names differ from source contract");
    }
    admit(
        &root.resources,
        &protection(p.max_objects, p.max_logical_bytes)?,
    )?;
    let minimum = wait.run(|| store.inner.finish())?;
    drop(store);
    let mut reader = Waiting::new(
        wait.run(|| MetadataReader::open(&p.metadata_root, &minimum))?,
        &wait,
    );
    planning::readback(&p.inputs, &source, &context, &programs, &root, &mut reader)?;
    preparation.finish()?;
    let mut ticket = json!({"schema":TICKET,"inputs":p.inputs,
        "metadata_root":p.metadata_root,"metadata_minimum":minimum,"journal_root":p.journal_root,
        "journal_minimum":journal.checkpoint(),"coordination_root":coordination.root,
        "source_id":p.source_id,"owner":p.owner,"operation":p.operation,
        "resources":root.resources.selection(),"recipe":root.recipe.fingerprint(),
        "root_revision":p.expected_revision.checked_add(2).context("episode root revision overflow")?,
        "reference_staging_bytes":p.reference_staging_bytes,"reference_picture_processes":p.reference_picture_processes,
        "timeout_seconds":p.timeout_seconds,"max_objects":p.max_objects,"max_logical_bytes":p.max_logical_bytes,"outputs":p.outputs,"output_roots":p.cache.cache_roots});
    if let Some(pool) = &reused_children {
        ticket["reused_children"] = serde_json::to_value(pool)?;
    }
    if p.preserve_workspace_on_failure && purpose == Purpose::Assemble {
        ticket["preserve_workspace_on_failure"] = json!(true);
    }
    if let Some(count) = p.pause_after_normalized_segments {
        ticket["pause_after_normalized_segments"] = json!(count);
    }
    let ticket = identity::canonical_json(&ticket)?;
    if ticket.len() > 65536 {
        bail!("episode worker ticket exceeds budget");
    }
    let ticket_pin = Object::from_bytes(&ticket);
    let mut outputs = p
        .outputs
        .iter()
        .map(|(name, max)| {
            (
                format!("native/{name}"),
                json!({"path":format!("native/{name}"),"max_bytes":max}),
            )
        })
        .collect::<BTreeMap<_, _>>();
    if purpose == Purpose::VerifyComponents {
        outputs.clear();
    }
    outputs.insert(
        "worker.json".into(),
        json!({"path":"worker.json","max_bytes":65536}),
    );
    for (name, max) in records::limits(&p.inputs)? {
        outputs.insert(name.clone(), json!({"path":name,"max_bytes":max}));
    }
    let mut request = json!({"output_count_limit":256,"budget_bytes":p.budget_bytes,"scratch_bytes":p.scratch_bytes,"step_timeout_limit_seconds":p.timeout_seconds,
        "inputs":{},"tools":{},"installed_tools":{"worker":{"path":std::env::current_exe()?.canonicalize()?,"sha256":p.inputs.runtime.host.sha256,"bytes":p.inputs.runtime.host.bytes}},
        "files":{"episode-ticket.json":std::str::from_utf8(&ticket)?},"prepare_output_parents":false,
        "steps":[{"tool":"worker","args":["episode-worker","episode-ticket.json","--sha256",ticket_pin.sha256,"--bytes",ticket_pin.bytes.to_string()],"timeout_seconds":p.timeout_seconds}],"outputs":outputs});
    if p.preserve_workspace_on_failure && purpose == Purpose::Assemble {
        request["preserve_workspace_on_failure"] = json!(true);
    }
    let request = identity::canonical_json(&request)?;
    runner::check_request(&request)
        .map_err(|error| anyhow::anyhow!("episode runner admission: {error}"))?;
    // Explicit request validation precedes source-journal adoption.
    let _fence = jobs::fence(&coordination, &journal, &identity)?;
    source_reuse::check_retired(&p, reused_children.as_ref(), &mut journal)?;
    let prepared = wait.apply_source(
        &mut journal,
        prepare_operation,
        Command::Prepare {
            source: identity.source.clone(),
            owner: identity.owner.clone(),
            expected_revision: p.expected_revision,
            selection: root.resources.selection().clone(),
        },
    )?;
    let adopted = wait.apply_source(
        &mut journal,
        phase(&p.source_id, &p.operation, "adopt")?,
        Command::Adopt {
            source: identity.source.clone(),
            owner: identity.owner.clone(),
            expected_revision: prepared.source_revision,
            prepared: prepared.reference,
        },
    )?;
    drop(_fence);
    let mut manifest = tempfile::Builder::new()
        .prefix("tig-episode-request-")
        .tempfile_in(&coordination.root)?;
    manifest.write_all(&request)?;
    manifest.as_file_mut().sync_all()?;
    let result = crate::tig_job_runner::run_with_dependencies(
        &p.journal_root,
        manifest.path(),
        &root.resources,
        &mut journal,
        &crate::tig_job_runner::Profile {
            config: &p.cache,
            coordination: &coordination,
            identity,
            expected_revision: adopted.source_revision,
            operation: phase(&p.source_id, &p.operation, "retain")?,
            metadata_root: &p.metadata_root,
            metadata_minimum: &minimum,
            tree_limits: TreeLimits::default(),
        },
    );
    finish_run(
        &p,
        purpose,
        &mut journal,
        result,
        Object::from_bytes(&request),
        ticket_pin,
    )
}

fn finish_run(
    p: &Profile,
    purpose: Purpose,
    journal: &mut SourceJournal,
    result: Result<Value>,
    request: Object,
    ticket_pin: Object,
) -> Result<Value> {
    if let Some(preserved) = result
        .as_ref()
        .err()
        .and_then(|error| error.downcast_ref::<runner::WorkspacePreserved>())
    {
        // Retention has not moved the source selection. Preserve the original
        // root and temporary component owners for explicit recovery.
        return Ok(json!({
            "schema":"reel.tig-episode-job-result.experimental-1",
            "succeeded":false,
            "result":{
                "schema":"reel.failed-job-result.v1",
                "error":preserved.to_string(),
                "job_id":preserved.job_id(),
                "request":request,
                "ticket":ticket_pin,
                "workspace_retained":true,
                "outputs":{},
                "production_claim":null
            },
            "journal_checkpoint":journal.checkpoint(),
            "production_claim":null,
            "approval":false,
            "bindings_changed":false,
            "handoff":null,
            "temporary_owner_cleanup_required":true
        }));
    }
    // A contained worker failure still returns an error after its diagnostic
    // result was durably retained. Cleanup follows that authoritative retained
    // outcome, never the presence/absence of a success report or error wording.
    let handoff = handoff::finish(p, journal).with_context(|| {
        result.as_ref().err().map_or_else(
            || "episode retained-context handoff incomplete".to_owned(),
            |error| {
                format!("episode retained-context handoff incomplete after worker error: {error}")
            },
        )
    })?;
    let succeeded = result.is_ok() && handoff["succeeded"] == true;
    let result = result.unwrap_or_else(|error| json!({"schema":"reel.failed-job-result.v1","error":error.to_string(),"outputs":{},"production_claim":null}));
    let mut response = json!({"schema":"reel.tig-episode-job-result.experimental-1","succeeded":succeeded,"result":result,"journal_checkpoint":journal.checkpoint(),
        "production_claim":null,"approval":false,"bindings_changed":false,"handoff":handoff,"temporary_owner_cleanup_required":false});
    if purpose == Purpose::VerifyComponents {
        response["schema"] =
            json!("reel.tig-episode-component-verification-job-result.experimental-1");
        response["purpose"] = json!(purpose);
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verification_purpose_requires_the_exact_input_evidence_marker() {
        let mut entries = BTreeMap::new();
        assert!(check_purpose(Purpose::Assemble, &entries).is_ok());
        assert!(check_purpose(Purpose::VerifyComponents, &entries).is_err());
        let marker = Object::from_bytes(VERIFICATION_MARKER);
        entries.insert(
            LogicalPath::parse("evidence/verification/purpose").unwrap(),
            marker.clone(),
        );
        assert!(
            check_purpose(Purpose::VerifyComponents, &entries).is_err(),
            "output evidence cannot substitute for input obligations"
        );
        entries.insert(purpose_path().unwrap(), marker);
        assert!(check_purpose(Purpose::VerifyComponents, &entries).is_ok());
        assert!(check_purpose(Purpose::Assemble, &entries).is_err());
        entries.insert(
            purpose_path().unwrap(),
            Object::from_bytes(b"foreign purpose"),
        );
        assert!(check_purpose(Purpose::VerifyComponents, &entries).is_err());
    }
    #[test]
    fn changed_episode_ticket_refuses_before_runtime_store_or_media_access() {
        let root = tempfile::tempdir().unwrap();
        let ticket = root.path().join("ticket.json");
        fs::write(&ticket, b"{}").unwrap();
        let expected = Object::from_bytes(b"the admitted episode worker ticket");
        let error = worker(&ticket, &expected).unwrap_err().to_string();
        assert!(error.contains("admission bytes differ"));
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
