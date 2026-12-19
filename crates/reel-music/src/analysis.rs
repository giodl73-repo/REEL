use reel_music_contract::validation_input::ValidationInput;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::{
    DecisionRef,
    hash::{canonical_sha256, sha256_path},
    nonempty, semantic_import,
    source::{self, NetworkPolicy, RawPcmFormat},
    status_requires_decision,
    time::{AudioTimebase, SampleRange},
    unique_nonempty, validate_sha256,
};

pub fn load_with_inputs(
    path: &Path,
    inputs: &mut crate::validation_inputs::ValidationInputs<'_>,
) -> Result<AnalysisManifest> {
    load_from(path, inputs)
}

pub fn validate_with_inputs(
    path: &Path,
    inputs: &mut crate::validation_inputs::ValidationInputs<'_>,
) -> Result<ValidationReport> {
    validate_from(path, inputs)
}

pub const SCHEMA: &str = "reel.music-analysis.v0.1";
const REQUIRED_ROLES: &[&str] = &[
    "music-reconstruction-engineer",
    "sound-designer",
    "rights-provenance-steward",
];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisManifest {
    pub schema: String,
    pub analysis_id: String,
    pub source: SourceBinding,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<ImportBinding>,
    pub analyzers: Vec<Analyzer>,
    #[serde(default)]
    pub stems: Vec<StemEvidence>,
    pub observations: Vec<Observation>,
    pub limitations: Vec<String>,
    pub review: Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImportBinding {
    pub manifest: PathBuf,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub import_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceBinding {
    pub manifest: PathBuf,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub decoded_pcm_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Analyzer {
    pub id: String,
    pub adapter: String,
    pub version: String,
    pub model_revision: String,
    pub parameters_sha256: String,
    pub license: String,
    pub network_policy: NetworkPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StemEvidence {
    pub id: String,
    pub role: StemRole,
    pub path: PathBuf,
    pub sha256: String,
    pub decoded_pcm_sha256: String,
    pub format: RawPcmFormat,
    pub timebase: AudioTimebase,
    pub mixture_consistency_millionths: u32,
    pub bleed_millionths: u32,
    pub uncertainty: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StemRole {
    Vocals,
    Accompaniment,
    Drums,
    Bass,
    Harmony,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub id: String,
    pub analyzer_id: String,
    pub source: SampleRange,
    pub confidence_millionths: u32,
    pub uncertainty: String,
    pub value: ObservationValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_event_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ObservationValue {
    Tempo {
        milli_bpm: u32,
    },
    Meter {
        numerator: u8,
        denominator: u8,
    },
    Beat {
        index: u32,
    },
    Bar {
        index: u32,
    },
    Form {
        label: String,
    },
    Pitch {
        midi_note: u8,
        cents: i16,
    },
    Harmony {
        symbol: String,
    },
    Bass {
        midi_note: u8,
        cents: i16,
    },
    Rhythm {
        label: String,
    },
    Hook {
        label: String,
    },
    Instrumentation {
        label: String,
    },
    VocalAlignment {
        text_layer_sha256: String,
        token_index: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub status: String,
    pub required_roles: Vec<String>,
    #[serde(default)]
    pub decision_refs: Vec<DecisionRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationReport {
    pub schema: String,
    pub analysis_id: String,
    pub manifest_sha256: String,
    pub contract_sha256: String,
    pub source_contract_sha256: String,
    pub imports: usize,
    pub analyzers: usize,
    pub stems: usize,
    pub observations: usize,
    pub minimum_confidence_millionths: u32,
    pub reviewed: bool,
    pub shareable: bool,
    pub verified: bool,
}

pub fn load(path: &Path) -> Result<AnalysisManifest> {
    load_from(
        path,
        &mut crate::validation_inputs::ValidationInputs::filesystem(),
    )
}
pub(crate) fn load_from(path: &Path, inputs: &mut dyn ValidationInput) -> Result<AnalysisManifest> {
    let bytes = inputs
        .read(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    serde_yaml::from_slice(&bytes)
        .with_context(|| format!("music analysis is not valid YAML: {}", path.display()))
}

pub fn validate(path: &Path) -> Result<ValidationReport> {
    validate_from(
        path,
        &mut crate::validation_inputs::ValidationInputs::filesystem(),
    )
}
pub(crate) fn validate_from(
    path: &Path,
    inputs: &mut dyn ValidationInput,
) -> Result<ValidationReport> {
    let manifest = load_from(path, inputs)?;
    validate_loaded(path, &manifest, inputs)
}
pub(crate) fn validate_loaded(
    path: &Path,
    manifest: &AnalysisManifest,
    inputs: &mut dyn ValidationInput,
) -> Result<ValidationReport> {
    if inputs.is_admitted() && !manifest.imports.is_empty() {
        bail!("admitted instrumental score profile does not support semantic imports");
    }
    if manifest.schema != SCHEMA {
        bail!("music analysis schema must be {SCHEMA}");
    }
    nonempty("analysis_id", &manifest.analysis_id)?;
    validate_sha256("source.manifest_sha256", &manifest.source.manifest_sha256)?;
    validate_sha256("source.contract_sha256", &manifest.source.contract_sha256)?;
    validate_sha256(
        "source.decoded_pcm_sha256",
        &manifest.source.decoded_pcm_sha256,
    )?;
    let source_path = source::resolve(path, &manifest.source.manifest);
    if inputs.sha256(&source_path)? != manifest.source.manifest_sha256.to_lowercase() {
        bail!("source manifest sha256 does not match analysis binding");
    }
    let source_report = source::validate_from(&source_path, inputs)?;
    let source_manifest = source::load_from(&source_path, inputs)?;
    if source_report.contract_sha256 != manifest.source.contract_sha256
        || source_report.decoded_pcm_sha256 != manifest.source.decoded_pcm_sha256
    {
        bail!("analysis source contract or decoded PCM identity is stale");
    }

    let imports = validate_imports(path, manifest, &source_report.contract_sha256)?;

    if manifest.analyzers.is_empty() {
        bail!("analyzers must not be empty");
    }
    let mut analyzer_ids = BTreeSet::new();
    let mut analyzer_imports = BTreeMap::new();
    let mut claimed_imports = BTreeSet::new();
    for analyzer in &manifest.analyzers {
        nonempty("analyzers[].id", &analyzer.id)?;
        if !analyzer_ids.insert(analyzer.id.as_str()) {
            bail!("analyzers[].id must be unique");
        }
        nonempty("analyzers[].adapter", &analyzer.adapter)?;
        nonempty("analyzers[].version", &analyzer.version)?;
        nonempty("analyzers[].model_revision", &analyzer.model_revision)?;
        validate_sha256("analyzers[].parameters_sha256", &analyzer.parameters_sha256)?;
        nonempty("analyzers[].license", &analyzer.license)?;
        if analyzer.network_policy != NetworkPolicy::Denied {
            bail!("analysis v0.1 requires network_policy denied");
        }
        if let Some(import_id) = &analyzer.import_id {
            if !imports.contains_key(import_id.as_str()) {
                bail!(
                    "analyzer {} references an unknown semantic import",
                    analyzer.id
                );
            }
            if !claimed_imports.insert(import_id.as_str()) {
                bail!("each semantic import must be claimed by exactly one analyzer");
            }
        }
        analyzer_imports.insert(analyzer.id.as_str(), analyzer.import_id.as_deref());
    }

    let mut stem_ids = BTreeSet::new();
    for stem in &manifest.stems {
        nonempty("stems[].id", &stem.id)?;
        if !stem_ids.insert(stem.id.as_str()) {
            bail!("stems[].id must be unique");
        }
        validate_sha256("stems[].sha256", &stem.sha256)?;
        validate_sha256("stems[].decoded_pcm_sha256", &stem.decoded_pcm_sha256)?;
        stem.timebase.validate()?;
        if stem.timebase != source_manifest.media.timebase {
            bail!("stems[].timebase must match source timebase");
        }
        if stem.mixture_consistency_millionths > 1_000_000 || stem.bleed_millionths > 1_000_000 {
            bail!("stem mixture consistency and bleed must be within 0..=1000000");
        }
        nonempty("stems[].uncertainty", &stem.uncertainty)?;
        let stem_path = source::resolve(path, &stem.path);
        if inputs.sha256(&stem_path)? != stem.sha256.to_lowercase() {
            bail!("stem {} sha256 does not match", stem.id);
        }
        let bytes = inputs.len(&stem_path)?;
        let expected = stem
            .timebase
            .samples_per_channel
            .checked_mul(u64::from(stem.timebase.channels))
            .and_then(|value| value.checked_mul(stem.format.bytes_per_sample()))
            .ok_or_else(|| anyhow::anyhow!("stem byte count overflow"))?;
        if bytes != expected || stem.sha256 != stem.decoded_pcm_sha256 {
            bail!(
                "raw PCM stem {} byte count or decoded identity does not match",
                stem.id
            );
        }
    }

    if manifest.observations.is_empty() {
        bail!("observations must not be empty");
    }
    let mut observation_ids = BTreeSet::new();
    let mut imported_event_refs = BTreeSet::new();
    let mut minimum_confidence = 1_000_000;
    for observation in &manifest.observations {
        nonempty("observations[].id", &observation.id)?;
        if !observation_ids.insert(observation.id.as_str()) {
            bail!("observations[].id must be unique");
        }
        if !analyzer_ids.contains(observation.analyzer_id.as_str()) {
            bail!(
                "observation {} references an unknown analyzer",
                observation.id
            );
        }
        observation.source.validate(
            source_manifest.media.timebase.samples_per_channel,
            "observations[].source",
        )?;
        if observation.confidence_millionths > 1_000_000 {
            bail!("observations[].confidence_millionths must be within 0..=1000000");
        }
        minimum_confidence = minimum_confidence.min(observation.confidence_millionths);
        nonempty("observations[].uncertainty", &observation.uncertainty)?;
        validate_observation_value(&observation.value)?;
        match (
            analyzer_imports
                .get(observation.analyzer_id.as_str())
                .copied()
                .flatten(),
            observation.import_event_id.as_deref(),
        ) {
            (Some(import_id), Some(event_id)) => {
                let event = imports
                    .get(import_id)
                    .and_then(|events| events.get(event_id))
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "observation {} references an unknown semantic import event",
                            observation.id
                        )
                    })?;
                if observation.source != event.mapped_source
                    || observation.confidence_millionths != event.confidence_millionths
                    || observation.uncertainty != event.uncertainty
                    || observation.value != event.value
                {
                    bail!(
                        "observation {} does not exactly mirror its semantic import event",
                        observation.id
                    );
                }
                if !imported_event_refs.insert((import_id, event_id)) {
                    bail!("semantic import events may be represented only once");
                }
            }
            (Some(_), None) => bail!(
                "observation {} from an imported analyzer requires import_event_id",
                observation.id
            ),
            (None, Some(_)) => bail!(
                "observation {} cannot reference an import event without an imported analyzer",
                observation.id
            ),
            (None, None) => {}
        }
    }
    let expected_imported_events = imports.values().map(BTreeMap::len).sum::<usize>();
    if imported_event_refs.len() != expected_imported_events {
        bail!("analysis must preserve every bound semantic import event exactly once");
    }
    unique_nonempty("limitations", &manifest.limitations)?;
    if manifest.limitations.is_empty() {
        bail!("limitations must explicitly disclose at least one analysis limit");
    }
    validate_review(&manifest.review)?;

    Ok(ValidationReport {
        schema: SCHEMA.into(),
        analysis_id: manifest.analysis_id.clone(),
        manifest_sha256: inputs.sha256(path)?,
        contract_sha256: canonical_sha256(manifest)?,
        source_contract_sha256: source_report.contract_sha256,
        imports: manifest.imports.len(),
        analyzers: manifest.analyzers.len(),
        stems: manifest.stems.len(),
        observations: manifest.observations.len(),
        minimum_confidence_millionths: minimum_confidence,
        reviewed: status_requires_decision(&manifest.review.status),
        shareable: false,
        verified: true,
    })
}

fn validate_imports(
    path: &Path,
    manifest: &AnalysisManifest,
    source_contract_sha256: &str,
) -> Result<BTreeMap<String, BTreeMap<String, semantic_import::SemanticEvent>>> {
    let mut imports = BTreeMap::new();
    for binding in &manifest.imports {
        nonempty("imports[].import_id", &binding.import_id)?;
        validate_sha256("imports[].manifest_sha256", &binding.manifest_sha256)?;
        validate_sha256("imports[].contract_sha256", &binding.contract_sha256)?;
        let import_path = source::resolve(path, &binding.manifest);
        if sha256_path(&import_path)? != binding.manifest_sha256.to_lowercase() {
            bail!(
                "semantic import {} manifest sha256 is stale",
                binding.import_id
            );
        }
        let report = semantic_import::validate(&import_path)?;
        let imported = semantic_import::load(&import_path)?;
        if report.import_id != binding.import_id
            || report.contract_sha256 != binding.contract_sha256.to_lowercase()
            || report.source_contract_sha256 != source_contract_sha256
        {
            bail!(
                "semantic import {} binding or source lineage is stale",
                binding.import_id
            );
        }
        let events = imported
            .events
            .into_iter()
            .map(|event| (event.id.clone(), event))
            .collect();
        if imports.insert(binding.import_id.clone(), events).is_some() {
            bail!("imports[].import_id must be unique");
        }
    }
    Ok(imports)
}

pub(crate) fn validate_observation_value(value: &ObservationValue) -> Result<()> {
    match value {
        ObservationValue::Tempo { milli_bpm } => {
            if !(10_000..=600_000).contains(milli_bpm) {
                bail!("tempo milli_bpm must be between 10000 and 600000");
            }
        }
        ObservationValue::Meter {
            numerator,
            denominator,
        } => {
            if *numerator == 0
                || *numerator > 32
                || !denominator.is_power_of_two()
                || *denominator > 64
            {
                bail!("meter must have numerator 1..=32 and power-of-two denominator <= 64");
            }
        }
        ObservationValue::Pitch { midi_note, cents }
        | ObservationValue::Bass { midi_note, cents } => {
            if *midi_note > 127 || !(-100..=100).contains(cents) {
                bail!("pitch must use MIDI 0..=127 and cents -100..=100");
            }
        }
        ObservationValue::Form { label }
        | ObservationValue::Harmony { symbol: label }
        | ObservationValue::Rhythm { label }
        | ObservationValue::Hook { label }
        | ObservationValue::Instrumentation { label } => nonempty("observation label", label)?,
        ObservationValue::VocalAlignment {
            text_layer_sha256, ..
        } => validate_sha256("text_layer_sha256", text_layer_sha256)?,
        ObservationValue::Beat { .. } | ObservationValue::Bar { .. } => {}
    }
    Ok(())
}

fn validate_review(review: &Review) -> Result<()> {
    nonempty("review.status", &review.status)?;
    unique_nonempty("review.required_roles", &review.required_roles)?;
    for role in REQUIRED_ROLES {
        if !review.required_roles.iter().any(|value| value == role) {
            bail!("review.required_roles must include {role}");
        }
    }
    let mut ids = BTreeSet::new();
    for decision in &review.decision_refs {
        nonempty("review.decision_refs[].artifact_id", &decision.artifact_id)?;
        validate_sha256("review.decision_refs[].sha256", &decision.sha256)?;
        if !ids.insert(decision.artifact_id.as_str()) {
            bail!("review.decision_refs artifact ids must be unique");
        }
    }
    if status_requires_decision(&review.status) && review.decision_refs.is_empty() {
        bail!("review.status {} requires decision_refs", review.status);
    }
    Ok(())
}
