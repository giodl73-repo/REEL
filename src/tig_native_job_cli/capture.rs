//! Explicit bounded source capture. No implicit initialization or job adoption.
use super::metadata_wait::{MetadataWait, Waiting};
use super::*;
use anyhow::Context;
use reel_assets::admission;
use tig_core::tree::NodeStore;
use tig_git::source::native::context::ProductionContext;

mod budget;
pub use budget::inspect_capture_budget;

const SCHEMA: &str = "reel.tig-native-capture-profile.experimental-1";
const EPISODE_SCHEMA: &str = "reel.tig-episode-capture-profile.experimental-1";
const DELIVERY_SCHEMA: &str = "reel.tig-delivery-capture-profile.experimental-1";
const BROWSER_SCHEMA: &str = "reel.tig-browser-capture-profile.experimental-1";
const PRESENTATION_SCHEMA: &str = "reel.tig-presentation-capture-profile.experimental-1";
const MAX_OUTPUT: usize = 65_536;

#[derive(Debug)]
struct CaptureStage(&'static str);
impl std::fmt::Display for CaptureStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    schema: String,
    source: Value,
    request: Value,
    metadata_root: PathBuf,
    metadata_minimum: Checkpoint,
    metadata_cache: PathBuf,
    #[serde(default)]
    preparation_cache: Option<PathBuf>,
    cache: Config,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Contract {
    Scene(Request),
    Episode(crate::tig_episode::Request),
    Delivery(crate::tig_delivery_template::Request),
    Browser(crate::tig_browser::Request),
    Presentation(crate::tig_presentation::Request),
}
impl Contract {
    fn freeze(
        &self,
        source: &mut crate::tig_inputs::Source,
        before: Option<&Path>,
        store: &mut impl NodeStore,
    ) -> Result<ProductionContext> {
        let limits = TreeLimits::default();
        match self {
            Self::Presentation(request) => {
                crate::tig_presentation::freeze_context(source, request, store, limits)
            }
            Self::Browser(request) => {
                crate::tig_browser::freeze_context(source, request, store, limits)
                    .map(|(_, context)| context)
            }
            Self::Scene(request) => tig_scene::freeze_render_context(
                source,
                request,
                before.ok_or_else(|| anyhow::anyhow!("scene preparation missing"))?,
                store,
                limits,
            ),
            Self::Episode(request) => {
                crate::tig_episode::freeze_composition_context(source, request, store, limits)
            }
            Self::Delivery(request) => {
                crate::tig_delivery_template::freeze_context(source, request, store, limits)
                    .map(|(_, context)| context)
            }
        }
    }

    fn parse(schema: &str, value: Value) -> Result<Self> {
        match schema {
            PRESENTATION_SCHEMA => {
                let request: crate::tig_presentation::Request = serde_json::from_value(value)?;
                request.validate()?;
                Ok(Self::Presentation(request))
            }
            BROWSER_SCHEMA => {
                let request: crate::tig_browser::Request = serde_json::from_value(value)?;
                request.validate()?;
                Ok(Self::Browser(request))
            }
            DELIVERY_SCHEMA => {
                let request: crate::tig_delivery_template::Request = serde_json::from_value(value)?;
                request.validate()?;
                Ok(Self::Delivery(request))
            }
            SCHEMA => {
                let request: Request = serde_json::from_value(value)?;
                request.validate()?;
                Ok(Self::Scene(request))
            }
            EPISODE_SCHEMA => {
                let request: crate::tig_episode::Request = serde_json::from_value(value)?;
                request.validate()?;
                Ok(Self::Episode(request))
            }
            _ => bail!("unsupported capture profile"),
        }
    }
}

fn existing_absolute(path: &Path) -> Result<()> {
    if !path.is_absolute() || !path.is_dir() {
        bail!("capture requires existing absolute directories");
    }
    Ok(())
}

fn capture(profile: &Path, output: &Path) -> Result<Value> {
    let capture: Capture = read(profile, 128 * 1024, None)
        .map_err(|_| anyhow::anyhow!("invalid bounded capture profile"))?;
    let contract = Contract::parse(&capture.schema, capture.request.clone())?;
    let source_profile: crate::tig_inputs::Profile = serde_json::from_value(capture.source.clone())
        .map_err(|_| anyhow::anyhow!("invalid committed-source profile"))?;
    if source_profile.schema != crate::tig_inputs::PROFILE_SCHEMA {
        bail!("capture requires a committed-source profile");
    }
    // Explicit shared coordination, never a new fallback cache namespace.
    let coordination = capture
        .cache
        .coordination_root
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("capture requires shared coordination"))?;
    let delivery = matches!(&contract, Contract::Delivery(_));
    let browser = matches!(&contract, Contract::Browser(_));
    let presentation = matches!(&contract, Contract::Presentation(_));
    if (delivery || browser || presentation) == capture.preparation_cache.is_some() {
        bail!("only scene/episode capture requires a preparation cache");
    }
    for root in [
        coordination,
        capture.metadata_root.as_path(),
        capture.metadata_cache.as_path(),
    ]
    .into_iter()
    .chain(capture.preparation_cache.as_deref())
    {
        existing_absolute(root)?;
    }
    if !output.is_absolute() || output.file_name().is_none() || output.symlink_metadata().is_ok() {
        bail!("capture output must be a new absolute file");
    }
    let parent = output
        .parent()
        .ok_or_else(|| anyhow::anyhow!("capture output parent required"))?;
    existing_absolute(parent)?;
    if !capture.cache.cache_roots.contains(&capture.metadata_cache)
        || capture
            .preparation_cache
            .as_ref()
            .is_some_and(|root| !capture.cache.cache_roots.contains(root))
    {
        bail!("capture roots must be explicitly configured active caches");
    }
    let volume_of = |path: &Path| {
        reel_volume_kit::volume_id(path)
            .map_err(|_| anyhow::anyhow!("capture volume geometry unavailable"))
    };
    let volume = volume_of(&capture.metadata_cache)?;
    if volume_of(&capture.metadata_root)? != volume || volume_of(parent)? != volume {
        bail!("metadata and capture output must share the admitted volume");
    }
    let wait = MetadataWait::default();
    let reader = wait
        .run(|| MetadataReader::open(&capture.metadata_root, &capture.metadata_minimum))
        .context(CaptureStage("metadata read"))?;
    let bounds = reader.limits();
    let minimum = reader.checkpoint().clone();
    drop(reader);
    // Worst-case bounded database plus rollback, page/header and small output
    // allowance. Existing bytes may be charged twice: never assume exclusive
    // ownership, sparse allocation or that logical bytes imply physical space.
    let metadata_bytes = preparation::metadata_allowance(
        &capture.metadata_cache,
        bounds.database_bytes,
        1024 * 1024,
    )?;
    let _metadata_reservation = admission::reserve_on(
        &capture.metadata_root,
        &capture.cache,
        &capture.metadata_cache,
        metadata_bytes,
    )
    .map_err(|_| anyhow::Error::msg(CaptureStage("metadata capacity")))?;
    let preparation = capture
        .preparation_cache
        .as_deref()
        .map(|root| {
            preparation::Preparation::open_on(&capture.cache, &capture.metadata_root, root, 2)
        })
        .transpose()
        .context(CaptureStage("preparation"))?;
    let mut source = crate::tig_inputs::Source::open(source_profile)
        .context(CaptureStage("committed source"))?;
    let mut store = Waiting::new(
        wait.run(|| MetadataStore::open(&capture.metadata_root, &minimum))
            .context(CaptureStage("metadata open"))?,
        &wait,
    );
    if store.inner.limits() != bounds {
        bail!("metadata bounds changed before capture");
    }
    let before = preparation.as_ref().map(|p| p.path().join("capture"));
    let context = contract
        .freeze(&mut source, before.as_deref(), &mut store)
        .context(CaptureStage("native freeze"))?;
    let mut archive = json!({
        "schema": crate::tig_inputs::ARCHIVE_PROFILE_SCHEMA,
        "archive": context.archive(), "checkpoint": source.checkpoint(),
        "admitted": capture.source["admitted"],
        "byte_source": capture.source["byte_source"],
    });
    if let Some(limits) = capture.source.get("limits") {
        archive["limits"] = limits.clone();
    }
    let witness = wait
        .run(|| store.inner.finish())
        .context(CaptureStage("metadata finish"))?;
    drop(store);
    let capture_reads = source.byte_requests();
    drop(source);
    let mut reader = Waiting::new(
        wait.run(|| MetadataReader::open(&capture.metadata_root, &witness))
            .context(CaptureStage("readback open"))?,
        &wait,
    );
    let (replayed_source, restored) = match &contract {
        Contract::Presentation(request) => crate::tig_presentation::restore_context(
            serde_json::from_value(archive.clone())?,
            request,
            context.selection(),
            &mut reader,
            TreeLimits::default(),
        ),
        Contract::Browser(request) => crate::tig_browser::restore_context(
            serde_json::from_value(archive.clone())?,
            request,
            context.selection(),
            &mut reader,
            TreeLimits::default(),
        ),
        Contract::Scene(request) => tig_scene::restore_render_context(
            serde_json::from_value(archive.clone())?,
            request,
            context.selection(),
            &preparation
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("scene preparation missing"))?
                .path()
                .join("readback"),
            &mut reader,
            TreeLimits::default(),
        ),
        Contract::Episode(request) => crate::tig_episode::restore_composition_context(
            serde_json::from_value(archive.clone())?,
            request,
            context.selection(),
            &mut reader,
            TreeLimits::default(),
        ),
        Contract::Delivery(request) => crate::tig_delivery_template::restore_context(
            serde_json::from_value(archive.clone())?,
            request,
            context.selection(),
            &mut reader,
            TreeLimits::default(),
        ),
    }
    .context(CaptureStage("native readback"))?;
    if presentation && (capture_reads != 0 || replayed_source.byte_requests() != 0) {
        bail!("presentation capture must not open primary bytes");
    }
    drop(replayed_source);
    if restored.selection() != context.selection()
        || restored.descriptor() != context.descriptor()
        || restored.requirements() != context.requirements()
        || restored.archive() != context.archive()
    {
        bail!("frozen context differs from committed source");
    }
    if matches!(&contract, Contract::Scene(_)) {
        for name in ["production.json", "contract.json", "job.json"] {
            if read_bytes(
                &before
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("scene preparation missing"))?
                    .join("delivery")
                    .join(name),
                crate::tig_inputs::JOB_BYTES_MAX,
                None,
            )? != read_bytes(
                &preparation
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("scene preparation missing"))?
                    .path()
                    .join("readback/delivery")
                    .join(name),
                crate::tig_inputs::JOB_BYTES_MAX,
                None,
            )? {
                bail!("capture contracts differ on readback");
            }
        }
    }
    let mut fragment = json!({"metadata_root":capture.metadata_root,
        "metadata_minimum":witness, "source":archive, "context":context.selection(),
        "request":contract});
    if matches!(&contract, Contract::Scene(_)) {
        fragment["context_mode"] = json!("compiled");
    }
    if delivery {
        fragment["context_mode"] = json!("delivery");
    }
    if browser {
        fragment["context_mode"] = json!("browser");
    }
    if presentation {
        fragment["context_mode"] = json!("presentation");
    }
    let bytes = serde_json::to_vec(&fragment)?;
    if bytes.len() > MAX_OUTPUT {
        bail!("capture fragment exceeds budget");
    }
    // Clean only our scratch before publishing a usable fragment. Failed cleanup
    // retains conservative preparation accounting via the existing guard.
    if let Some(preparation) = preparation {
        preparation
            .finish()
            .context(CaptureStage("preparation cleanup"))?;
    }
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(output)
        .map_err(|_| anyhow::anyhow!("capture output publication refused"))?;
    Ok(
        json!({"schema":"reel.tig-native-capture-summary.experimental-1",
        "context_kind":match contract {Contract::Scene(_)=>"scene",Contract::Episode(_)=>"episode",Contract::Delivery(_)=>"delivery",Contract::Browser(_)=>"browser",Contract::Presentation(_)=>"presentation"},
        "readback_equal":true, "fragment_bytes":bytes.len(),
        "roots":context.roots().len(), "primary":context.requirements().primary().len(),
        "controls":context.requirements().controls().len(), "media_rendered":false,
        "job_adopted":false, "authorizes_eviction":false}),
    )
}

/// Explicit write action. Existing stores/coordination only, private output;
/// public diagnostics omit source identity, paths and raw compiler errors.
pub fn capture_context(profile: &Path, output: &Path) -> Result<Value> {
    capture(profile, output).map_err(capture_failure)
}

fn capture_failure(error: anyhow::Error) -> anyhow::Error {
    // Only our bounded stage names are public. Lower-level provider/IO errors
    // may contain private paths; do not format their error chain.
    let budget = matches!(
        error.downcast_ref::<tig_git::source::Error>(),
        Some(tig_git::source::Error::Budget)
    ) || matches!(
        error.downcast_ref::<tig_core::tree::TreeError>(),
        Some(tig_core::tree::TreeError::Budget)
    ) || matches!(
        error.downcast_ref::<tig_store::metadata::Error>(),
        Some(tig_store::metadata::Error::Budget)
    );
    match (error.downcast_ref::<CaptureStage>(), budget) {
        (Some(stage), true) => anyhow::anyhow!(
            "source capture refused during {stage}: bounded resource budget exceeded"
        ),
        (None, true) => anyhow::anyhow!("source capture refused: bounded resource budget exceeded"),
        (Some(stage), false) => anyhow::anyhow!(
            "source capture refused during {stage}; verify profile, roots, capacity and source contracts"
        ),
        (None, false) => anyhow::anyhow!(
            "source capture refused; verify profile, roots, capacity and source contracts"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_budget_refusals_keep_the_public_stage_without_private_error_context() {
        let errors = [
            anyhow::Error::new(tig_git::source::Error::Budget),
            anyhow::Error::new(tig_core::tree::TreeError::Budget),
            anyhow::Error::new(tig_store::metadata::Error::Budget),
        ];
        for error in errors {
            let error = error
                .context("private/source/path and private artifact text")
                .context(CaptureStage("native freeze"));
            let public = format!("{:#}", capture_failure(error));
            assert_eq!(
                public,
                "source capture refused during native freeze: bounded resource budget exceeded"
            );
        }
    }

    #[test]
    fn arbitrary_error_text_does_not_become_a_public_budget_or_private_diagnostic() {
        let error = anyhow::anyhow!("Budget: private/source/path and private artifact text")
            .context(CaptureStage("native freeze"));
        assert_eq!(
            format!("{:#}", capture_failure(error)),
            "source capture refused during native freeze; verify profile, roots, capacity and source contracts"
        );
        assert_eq!(
            format!(
                "{:#}",
                capture_failure(anyhow::Error::new(tig_store::metadata::Error::Budget))
            ),
            "source capture refused: bounded resource budget exceeded"
        );
    }
    #[test]
    fn delivery_capture_requires_its_own_schema_and_bounded_request_before_store_access() {
        let mut value = json!({"schema":crate::tig_delivery_template::SCHEMA,"root_id":"delivery/source",
            "root_definition":"types/root","primary_definitions":["types/media"],"control_definitions":["types/control"]});
        assert!(matches!(
            Contract::parse(DELIVERY_SCHEMA, value.clone()).unwrap(),
            Contract::Delivery(_)
        ));
        assert!(Contract::parse(SCHEMA, value.clone()).is_err());
        value["primary_definitions"] = json!([]);
        assert!(Contract::parse(DELIVERY_SCHEMA, value).is_err());
    }
    #[test]
    fn capture_schema_selects_one_strict_request_family_before_store_access() {
        let episode = json!({"schema":crate::tig_episode::SCHEMA,"assembly_id":"assembly/es","assembly_definition":"types/assembly",
            "episode_definition":"types/episode","scene_definitions":["types/scene"],"component_definitions":["types/output"]});
        assert!(matches!(
            Contract::parse(EPISODE_SCHEMA, episode.clone()).unwrap(),
            Contract::Episode(_)
        ));
        assert!(Contract::parse(SCHEMA, episode.clone()).is_err());
        assert!(Contract::parse("unknown", episode.clone()).is_err());
        let mut ambiguous = episode;
        ambiguous["component_definitions"] = json!(["types/scene"]);
        assert!(Contract::parse(EPISODE_SCHEMA, ambiguous).is_err());
        let scene = json!({"schema":tig_scene::SCHEMA,"scene_id":"scene/a","scene_definition":"types/scene",
            "primary_definitions":["types/media"],"language":"es","controls":{"catalog":"catalog","episode":"episode","policy":"policy","profile":"profile","template_receipt":null},
            "delivery_id":"scene-a","delivery_title":"synthetic"});
        assert!(matches!(
            Contract::parse(SCHEMA, scene.clone()).unwrap(),
            Contract::Scene(_)
        ));
        assert!(Contract::parse(EPISODE_SCHEMA, scene).is_err());
    }
}
