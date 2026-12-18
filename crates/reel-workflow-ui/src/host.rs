//! Explicit private Windows viewer. No writes, discovery, hydration or execution.
use crate::{error, model::*};
#[path = "host_timing.rs"]
mod timing;
use reel_assets::{
    jobs::{WorkspaceDirectory, open_workspace_directory},
    loopback,
};
use reel_workflow::{ErrorKind, Result, handoff::Journal};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use timing::{Outcome, Stage, Timings, measure};
fn io_error(value: std::io::Error) -> reel_workflow::Error {
    error(
        match value.kind() {
            std::io::ErrorKind::NotFound => ErrorKind::Missing,
            std::io::ErrorKind::PermissionDenied => ErrorKind::Denied,
            _ if matches!(value.raw_os_error(), Some(32 | 33)) => ErrorKind::Busy,
            _ => ErrorKind::NeedsRecovery,
        },
        "board-file-access",
    )
}
fn directory(path: &Path) -> Result<WorkspaceDirectory> {
    open_workspace_directory(path)
        .map_err(|_| error(ErrorKind::Denied, "board-directory-namespace"))
}
fn file(path: &Path) -> Result<(File, WorkspaceDirectory)> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    let parent = directory(
        path.parent()
            .ok_or_else(|| error(ErrorKind::Invalid, "board-file-parent"))?,
    )?;
    let file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x0020_0000)
        .open(path)
        .map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
        return Err(error(ErrorKind::Denied, "board-ordinary-file"));
    }
    Ok((file, parent))
}
fn bytes(file: &mut File, maximum: u64) -> Result<Vec<u8>> {
    if file.metadata().map_err(io_error)?.len() > maximum {
        return Err(error(ErrorKind::Budget, "board-file-bytes"));
    }
    let mut raw = Vec::new();
    Read::by_ref(file)
        .take(maximum + 1)
        .read_to_end(&mut raw)
        .map_err(io_error)?;
    if raw.len() as u64 > maximum {
        return Err(error(ErrorKind::Budget, "board-file-growth"));
    }
    Ok(raw)
}
pub struct Source {
    pub board: Board,
    pub pin: String,
    resources: Option<BTreeMap<String, Media>>,
    _bindings: Option<(File, WorkspaceDirectory)>,
    _file: File,
    _parent: WorkspaceDirectory,
}
pub fn load(path: &Path, pin: &str) -> Result<Source> {
    let (mut file, parent) = file(path)?;
    let raw = bytes(&mut file, MAX_CONTROL_BYTES)?;
    let board = crate::control::decode(&raw, pin)?;
    Ok(Source {
        resources: crate::preview_bindings::unconfigured(&board),
        _bindings: None,
        board,
        pin: pin.into(),
        _file: file,
        _parent: parent,
    })
}
impl Source {
    pub fn with_preview_bindings(mut self, path: &Path, pin: &str) -> Result<Self> {
        let (mut file, parent) = file(path)?;
        let raw = bytes(&mut file, MAX_CONTROL_BYTES)?;
        self.resources = Some(crate::preview_bindings::resolve(
            &self.board,
            &self.pin,
            &raw,
            pin,
        )?);
        self._bindings = Some((file, parent));
        Ok(self)
    }
}
struct Watcher {
    directory: Option<WorkspaceDirectory>,
    records: Vec<File>,
    sizes: Vec<u64>,
    last_result: Option<reel_workflow::ReturnedResult>,
    last_language: Option<String>,
    validated_observation: Option<(usize, Value)>,
}
impl Watcher {
    fn new() -> Self {
        Self {
            directory: None,
            records: vec![],
            sizes: vec![],
            last_result: None,
            last_language: None,
            validated_observation: None,
        }
    }
    fn guards(&mut self, watch: &Watch, budget: &mut u64) -> Result<Option<usize>> {
        if self.directory.is_none() {
            if fs::symlink_metadata(&watch.journal)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            {
                return Ok(None);
            }
            self.directory = Some(directory(&watch.journal)?);
        }
        let root = self.directory.as_ref().unwrap().path();
        let mut names = Vec::new();
        for entry in fs::read_dir(root).map_err(io_error)? {
            names.push(entry.map_err(io_error)?.file_name());
            if names.len() > 3 {
                return Err(error(ErrorKind::Budget, "board-journal-entry-count"));
            }
        }
        let count = names.len();
        if count < self.records.len() {
            return Err(error(ErrorKind::Stale, "board-journal-rollback"));
        }
        names.sort();
        for (index, name) in names.iter().enumerate() {
            if name != &std::ffi::OsString::from(format!("{index:05}.json")) {
                return Err(error(ErrorKind::NeedsRecovery, "board-journal-entry-set"));
            }
        }
        let mut amount = self.sizes.iter().sum::<u64>();
        if budget.saturating_add(amount) > 16 * 1024 * 1024 {
            return Err(error(ErrorKind::Budget, "board-observation-budget"));
        }
        for index in self.records.len()..count {
            let (mut record, _parent) = file(&root.join(format!("{index:05}.json")))?;
            let declared = record.metadata().map_err(io_error)?.len();
            if budget.saturating_add(amount).saturating_add(declared) > 16 * 1024 * 1024 {
                return Err(error(ErrorKind::Budget, "board-observation-budget"));
            }
            let raw = bytes(&mut record, reel_workflow::MAX_CONTROL_BYTES as u64)?;
            amount += raw.len() as u64;
            self.sizes.push(raw.len() as u64);
            self.records.push(record);
        }
        *budget = budget
            .checked_add(amount)
            .filter(|n| *n <= 16 * 1024 * 1024)
            .ok_or_else(|| error(ErrorKind::Budget, "board-observation-budget"))?;
        Ok(Some(count))
    }
    fn observe(
        &mut self,
        watch: &Watch,
        project: &str,
        budget: &mut u64,
        timings: &mut Option<&mut Timings>,
    ) -> Result<Value> {
        let Some(count) = measure(timings, Stage::Guards, || self.guards(watch, budget))? else {
            return Ok(json!({"state":"unavailable","label":"Journal not available"}));
        };
        self.observe_guarded(watch, project, count, timings)
    }
    fn observe_guarded(
        &mut self,
        watch: &Watch,
        project: &str,
        count: usize,
        timings: &mut Option<&mut Timings>,
    ) -> Result<Value> {
        // Every slot is held by a deny-write/delete file handle under pinned
        // ordinary ancestors. Exact names and the shared byte budget were just
        // checked. Reuse depends on those live leases, never timestamps/counts
        // alone. A Watcher belongs to one immutable pinned watch/project.
        if let Some((validated_count, observation)) = &self.validated_observation
            && *validated_count == count
        {
            if let Some(timings) = timings.as_deref_mut() {
                timings.journal_reuses += 1;
            }
            return Ok(observation.clone());
        }
        let root = self.directory.as_ref().unwrap().path();
        // Upstream open includes reads, JSON parsing, chain and event validation.
        let journal = measure(timings, Stage::Journal, || Journal::open(root))?;
        // An append after the guard pass can be visible to Journal::open. Never
        // cache or publish a replay that includes an unpinned record: retry with
        // the complete newly guarded prefix on the next eligible observation.
        if journal.record_count() != count {
            return Err(error(ErrorKind::Busy, "board-journal-advanced"));
        }
        measure(timings, Stage::Binding, || -> Result<()> {
            if reel_workflow::canonical_digest(journal.ticket())? != watch.ticket_sha256
                || journal.ticket().packet.task_key != watch.task_key
                || journal.ticket().attempt_id != watch.attempt_id
                || journal.ticket().packet.project != project
            {
                return Err(error(ErrorKind::Conflict, "board-journal-ticket-binding"));
            }
            Ok(())
        })?;
        self.last_result = journal.result().cloned();
        self.last_language = journal.ticket().packet.task.language.clone();
        let (state, label) = match journal.state() {
            reel_workflow::handoff::State::Waiting => ("waiting", "Waiting for result"),
            reel_workflow::handoff::State::ImportPending => ("publishing", "Import pending"),
            reel_workflow::handoff::State::Retained => ("retained-recorded", "Retention recorded"),
            reel_workflow::handoff::State::Cancelled => ("cancelled", "Cancelled"),
        };
        let observation = json!({"state":state,"label":label,"task_key":watch.task_key,"attempt_id":watch.attempt_id,"source_commit":journal.ticket().packet.source_commit,"language":self.last_language,"records":count,"native_custody_verified":false});
        self.validated_observation = Some((count, observation.clone()));
        Ok(observation)
    }
}
#[derive(PartialEq)]
struct ProjectionInputs {
    observations: BTreeMap<String, Value>,
    // Stable watcher order belongs to the immutable pinned board. A successful
    // bound prefix owns last_result/language; its leased bytes cannot change.
    // Keep that identity even when the current public observation is an error.
    retained_prefixes: Vec<Option<usize>>,
}
struct State {
    watchers: BTreeMap<String, Watcher>,
    unit_positions: BTreeMap<String, usize>,
    resources: BTreeMap<String, Media>,
    data: Arc<[u8]>,
    etag: String,
    basis: String,
    projected_inputs: Option<ProjectionInputs>,
    task_view: Option<crate::metadata::TaskView>,
    revision: u64,
    refreshed: Option<Instant>,
}
impl State {
    fn new(board: &Board) -> Self {
        Self {
            watchers: board
                .tasks
                .keys()
                .map(|k| (k.clone(), Watcher::new()))
                .collect(),
            // Pinned unit order is immutable for this viewer. Resolve every
            // candidate by exact unit ID without rescanning the public JSON.
            unit_positions: board
                .units
                .iter()
                .enumerate()
                .map(|(index, unit)| (unit.id.clone(), index))
                .collect(),
            resources: board.media.clone(),
            data: Arc::from([]),
            etag: String::new(),
            basis: String::new(),
            projected_inputs: None,
            task_view: None,
            revision: 0,
            refreshed: None,
        }
    }
    fn refresh(&mut self, source: &Source, mut timings: Option<&mut Timings>) -> Result<()> {
        // Pinned declarations cannot change during this session. With no
        // journal watches there is no mutable metadata input to re-observe.
        if !self.data.is_empty() && source.board.tasks.is_empty() {
            if let Some(timings) = timings {
                timings.outcome = Outcome::Fixed;
            }
            return Ok(());
        }
        if self
            .refreshed
            .is_some_and(|time| time.elapsed() < Duration::from_millis(750))
        {
            if let Some(timings) = timings {
                timings.outcome = Outcome::Throttled;
            }
            return Ok(());
        }
        let mut observations = BTreeMap::new();
        let mut budget = 0u64;
        for (key, watch) in &source.board.tasks {
            if let Some(timings) = timings.as_deref_mut() {
                timings.watches += 1;
            }
            let observer = self.watchers.get_mut(key).unwrap();
            let observation=observer.observe(watch,&source.board.project,&mut budget,&mut timings).unwrap_or_else(|e|json!({"state":if e.kind==ErrorKind::Busy {"updating"}else{"needs-recovery"},"label":if e.kind==ErrorKind::Busy {"Updating observation"}else{"Observation needs attention"},"code":e.code,"native_custody_verified":false}));
            observations.insert(key.clone(), observation);
        }
        if let Some(timings) = timings.as_deref_mut() {
            timings.record_bytes = budget;
        }
        // All live guards ran above. Compare small public observations and the
        // successful leased prefix identities exactly, without serializing and
        // hashing every retained artifact on every eligible refresh. A prefix
        // count is an identity only within this watcher's persistent leases.
        let (inputs, unchanged) = measure(&mut timings, Stage::Inputs, || {
            let inputs = ProjectionInputs {
                observations,
                retained_prefixes: self
                    .watchers
                    .values()
                    .map(|watcher| {
                        watcher
                            .validated_observation
                            .as_ref()
                            .map(|(count, _)| *count)
                    })
                    .collect(),
            };
            let unchanged = self.projected_inputs.as_ref() == Some(&inputs);
            (inputs, unchanged)
        });
        if unchanged {
            if let Some(timings) = timings {
                timings.outcome = Outcome::Reused;
            }
            self.refreshed = Some(Instant::now());
            return Ok(());
        }
        let projection = measure(&mut timings, Stage::Projection, || -> Result<_> {
            // Only observations vary while successful leased prefixes match.
            // Reuse public encoded fields, never private control-file bytes.
            if self.task_view.is_some()
                && self
                    .projected_inputs
                    .as_ref()
                    .is_some_and(|previous| previous.retained_prefixes == inputs.retained_prefixes)
            {
                return Ok(None);
            }
            let mut cue_candidates = Vec::new();
            let mut resources = self.resources.clone();
            let mut view = serde_json::to_value(&source.board)
                .map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
            view.as_object_mut().unwrap().remove("media");
            view.as_object_mut().unwrap().remove("tasks");
            for unit in view["units"].as_array_mut().unwrap() {
                for version in unit["versions"].as_array_mut().unwrap() {
                    if let Some(key) = version["preview"].as_str() {
                        version["preview"] = json!(format!("media/{key}"));
                    }
                }
            }
            for cue in view["cues"].as_array_mut().unwrap() {
                if let Some(key) = cue["preview"].as_str() {
                    cue["preview"] = json!(format!("media/{key}"));
                }
            }
            for (index, (key, watch)) in source.board.tasks.iter().enumerate() {
                let observer = &self.watchers[key];
                if let Some(result) = &observer.last_result {
                    for (output_index, (output, preview)) in watch.outputs.iter().enumerate() {
                        let Some(asset) = result.artifacts.get(output) else {
                            continue;
                        };
                        let media_key =
                            format!("candidates/{index}-{output_index}-{}", asset.sha256);
                        if preview.cue.as_ref().is_some_and(|target| {
                            observer.last_language.as_deref() != Some(target.language.as_str())
                        }) {
                            continue;
                        }
                        let media_prefix = if preview.cue.is_some() {
                            "audio/"
                        } else {
                            "image/"
                        };
                        let available = mime(&asset.media_type).is_some()
                            && asset.media_type.starts_with(media_prefix)
                            && asset.bytes <= MAX_PREVIEW_BYTES;
                        if available {
                            resources.insert(
                                media_key.clone(),
                                Media {
                                    artifact: asset.clone(),
                                    path: preview.path.clone(),
                                    subject: None,
                                },
                            );
                        }
                        if let Some(target) = &preview.cue {
                            cue_candidates.push(json!({
                            "cue": target, "label": preview.label, "task": key, "asset": asset,
                            "preview": if available { Some(format!("media/{media_key}")) } else { None }
                        }));
                            continue;
                        }
                        let position = preview
                            .unit_id
                            .as_ref()
                            .and_then(|id| self.unit_positions.get(id))
                            .ok_or_else(|| error(ErrorKind::Conflict, "board-candidate-unit"))?;
                        let unit = view["units"]
                            .as_array_mut()
                            .unwrap()
                            .get_mut(*position)
                            .ok_or_else(|| error(ErrorKind::Conflict, "board-candidate-unit"))?;
                        unit["versions"].as_array_mut().unwrap().push(json!({"id":format!("candidate-{key}-{output}"),"label":preview.label,"asset":asset,"designation":"candidate","language":observer.last_language,"preview":if available{Some(format!("media/{media_key}"))}else{None},"approval_reference":null,"task":key}));
                    }
                }
            }
            view["tasks"] = json!({});
            view["cue_candidates"] = json!(cue_candidates);
            view["board_pin"] = json!(source.pin);
            view["read_only"] = json!(true);
            view["approvals_verified"] = json!(false);
            Ok(Some((view, resources)))
        })?;
        let (encoded, replacement) = measure(&mut timings, Stage::Encode, || -> Result<_> {
            if let Some((view, resources)) = projection {
                let task_view = crate::metadata::TaskView::new(&view)?;
                let encoded = task_view.encode(&inputs.observations)?;
                Ok((encoded, Some((task_view, resources))))
            } else {
                let encoded = self
                    .task_view
                    .as_ref()
                    .unwrap()
                    .encode(&inputs.observations)?;
                Ok((encoded, None))
            }
        })?;
        if replacement.is_none()
            && let Some(timings) = timings.as_deref_mut()
        {
            timings.projection_reuses += 1;
        }
        measure(&mut timings, Stage::Commit, || -> Result<()> {
            if encoded.basis != self.basis {
                let revision = self.revision + 1;
                let basis = encoded.basis.clone();
                let (data, etag) = encoded.finish_with_etag(revision)?;
                self.etag = etag;
                self.data = data.into();
                self.revision = revision;
                self.basis = basis;
            }
            if let Some((task_view, resources)) = replacement {
                self.task_view = Some(task_view);
                self.resources = resources;
            }
            self.projected_inputs = Some(inputs);
            self.refreshed = Some(Instant::now());
            Ok(())
        })
    }
}
struct OpenMedia {
    file: Mutex<File>,
    _parent: WorkspaceDirectory,
    bytes: u64,
    modified: Option<SystemTime>,
    sha256: String,
    mime: &'static str,
}
impl OpenMedia {
    fn open(media: &Media, deadline: Instant) -> Result<Self> {
        let mime = mime(&media.artifact.media_type)
            .ok_or_else(|| error(ErrorKind::Unsupported, "board-preview-type"))?;
        if media.artifact.bytes > MAX_PREVIEW_BYTES {
            return Err(error(ErrorKind::Budget, "board-preview-bytes"));
        }
        let (mut file, parent) = file(&media.path)?;
        let metadata = file.metadata().map_err(io_error)?;
        if metadata.len() != media.artifact.bytes {
            return Err(error(ErrorKind::Integrity, "board-preview-length"));
        }
        let mut hash = Sha256::new();
        let mut read = 0u64;
        let mut buffer = [0; 65536];
        loop {
            if Instant::now() >= deadline {
                return Err(error(ErrorKind::Budget, "board-preview-deadline"));
            }
            let count = file.read(&mut buffer).map_err(io_error)?;
            if count == 0 {
                break;
            }
            read += count as u64;
            if read > media.artifact.bytes {
                return Err(error(ErrorKind::Integrity, "board-preview-growth"));
            }
            hash.update(&buffer[..count]);
        }
        let sha256: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if read != media.artifact.bytes || sha256 != media.artifact.sha256 {
            return Err(error(ErrorKind::Integrity, "board-preview-content"));
        }
        Ok(Self {
            file: Mutex::new(file),
            _parent: parent,
            bytes: metadata.len(),
            modified: metadata.modified().ok(),
            sha256,
            mime,
        })
    }
}
struct Observation {
    data: Arc<[u8]>,
    etag: String,
    timings: Option<Timings>,
}
pub struct Viewer {
    timings: bool,
    source: Source,
    state: Mutex<State>,
    media: Mutex<BTreeMap<String, Arc<OpenMedia>>>,
}
impl Viewer {
    pub fn new(source: Source) -> Self {
        let mut state = State::new(&source.board);
        state.resources = source.resources.clone().unwrap_or_default();
        Self {
            source,
            timings: false,
            state: Mutex::new(state),
            media: Mutex::new(BTreeMap::new()),
        }
    }
    pub fn view(&self) -> Result<Vec<u8>> {
        self.observation()
            .map(|observation| observation.data.to_vec())
    }
    fn observation(&self) -> Result<Observation> {
        let mut timings = self.timings.then(Timings::new);
        let mut optional = timings.as_mut();
        let mut state = measure(&mut optional, Stage::Wait, || self.state.lock())
            .map_err(|_| error(ErrorKind::Busy, "board-observation-busy"))?;
        state.refresh(&self.source, optional)?;
        Ok(Observation {
            data: Arc::clone(&state.data),
            etag: state.etag.clone(),
            timings,
        })
    }
    fn preview(&self, key: &str, deadline: Instant) -> Result<Arc<OpenMedia>> {
        if let Some(media) = self
            .media
            .lock()
            .map_err(|_| error(ErrorKind::Busy, "board-readers-busy"))?
            .get(key)
            .cloned()
        {
            return Ok(media);
        }
        let descriptor = self
            .state
            .lock()
            .map_err(|_| error(ErrorKind::Busy, "board-observation-busy"))?
            .resources
            .get(key)
            .cloned()
            .ok_or_else(|| error(ErrorKind::Missing, "board-preview-not-declared"))?;
        let resource = Arc::new(OpenMedia::open(&descriptor, deadline)?);
        let mut cache = self
            .media
            .lock()
            .map_err(|_| error(ErrorKind::Busy, "board-readers-busy"))?;
        if cache.len() >= 8 {
            let first = cache.keys().next().unwrap().clone();
            cache.remove(&first);
        }
        cache.insert(key.into(), Arc::clone(&resource));
        Ok(resource)
    }
    fn handle(
        &self,
        stream: &mut TcpStream,
        host: &str,
        token: &str,
        deadline: Instant,
    ) -> Result<bool> {
        let request = match loopback::read_request(stream, host, token, deadline) {
            Ok(r) => r,
            Err(status) => {
                let _ = loopback::response(stream, status, "text/plain", 0, "");
                return Ok(false);
            }
        };
        if request.path == "state.json" {
            // Observe journals before comparing validators. Keep the existing
            // 750ms observation throttle; release the mutex before socket writes.
            let observation = self.observation()?;
            let timing = observation.timings.as_ref().map(Timings::header);
            return crate::metadata::send(
                stream,
                &request,
                &observation.data,
                &observation.etag,
                timing.as_deref(),
                deadline,
            );
        }
        if let Some(key) = request.path.strip_prefix("media/") {
            let resource = match self.preview(key, deadline) {
                Ok(r) => r,
                Err(error) => {
                    let status = if error.kind == ErrorKind::Missing {
                        404
                    } else {
                        409
                    };
                    loopback::response(stream, status, "text/plain", 0, "").map_err(io_error)?;
                    return Ok(false);
                }
            };
            let mut file = resource
                .file
                .lock()
                .map_err(|_| error(ErrorKind::Busy, "board-preview-reader"))?;
            let metadata = file.metadata().map_err(io_error)?;
            if metadata.len() != resource.bytes || metadata.modified().ok() != resource.modified {
                loopback::response(stream, 409, "text/plain", 0, "").map_err(io_error)?;
                return Ok(false);
            }
            let (start, length, partial) =
                match loopback::byte_range(request.range.as_deref(), resource.bytes) {
                    Ok(v) => v,
                    Err(status) => {
                        loopback::response(
                            stream,
                            status,
                            "text/plain",
                            0,
                            &format!("Content-Range: bytes */{}\r\n", resource.bytes),
                        )
                        .map_err(io_error)?;
                        return Ok(false);
                    }
                };
            let extra = if partial {
                format!(
                    "Accept-Ranges: bytes\r\nContent-Range: bytes {}-{}/{}\r\nETag: \"{}\"\r\n",
                    start,
                    start + length - 1,
                    resource.bytes,
                    resource.sha256
                )
            } else {
                format!("Accept-Ranges: bytes\r\nETag: \"{}\"\r\n", resource.sha256)
            };
            loopback::response(
                stream,
                if partial { 206 } else { 200 },
                resource.mime,
                length,
                &extra,
            )
            .map_err(io_error)?;
            if !request.head {
                file.seek(SeekFrom::Start(start)).map_err(io_error)?;
                let mut remaining = length;
                let mut buffer = [0; 65536];
                while remaining > 0 {
                    if Instant::now() >= deadline {
                        return Ok(false);
                    }
                    let count = file
                        .read(&mut buffer[..remaining.min(65536) as usize])
                        .map_err(io_error)?;
                    if count == 0 {
                        return Err(error(ErrorKind::Integrity, "board-preview-stream"));
                    }
                    stream.write_all(&buffer[..count]).map_err(io_error)?;
                    remaining -= count as u64;
                }
            }
            return Ok(true);
        }
        let (body, mime): (Vec<u8>, &str) = match request.path.as_str() {
            "index.html" => (
                include_bytes!("board.html").to_vec(),
                "text/html; charset=utf-8",
            ),
            "board.js" => (
                include_bytes!("board.js").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-references.mjs" => (
                include_bytes!("board-references.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-handoff.mjs" => (
                include_bytes!("board-handoff.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "folio-review-handoff.mjs" => (
                include_bytes!("folio-review-handoff.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "reader-capabilities.json" => (
                include_bytes!("reader-capabilities.json").to_vec(),
                "application/json; charset=utf-8",
            ),
            "board-index.mjs" => (
                include_bytes!("board-index.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-auditions.mjs" => (
                include_bytes!("board-auditions.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-cues.mjs" => (
                include_bytes!("board-cues.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-markers.mjs" => (
                include_bytes!("board-markers.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-attention.mjs" => (
                include_bytes!("board-attention.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-review.mjs" => (
                include_bytes!("board-review.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board-observer.mjs" => (
                include_bytes!("board-observer.mjs").to_vec(),
                "application/javascript; charset=utf-8",
            ),
            "board.css" => (
                include_bytes!("board.css").to_vec(),
                "text/css; charset=utf-8",
            ),
            _ => {
                loopback::response(stream, 404, "text/plain", 0, "").map_err(io_error)?;
                return Ok(false);
            }
        };
        let (start, length, partial) =
            match loopback::byte_range(request.range.as_deref(), body.len() as u64) {
                Ok(v) => v,
                Err(status) => {
                    loopback::response(stream, status, "text/plain", 0, "").map_err(io_error)?;
                    return Ok(false);
                }
            };
        let extra = if partial {
            format!(
                "Content-Range: bytes {}-{}/{}\r\n",
                start,
                start + length - 1,
                body.len()
            )
        } else {
            String::new()
        };
        loopback::response(
            stream,
            if partial { 206 } else { 200 },
            mime,
            length,
            &extra,
        )
        .map_err(io_error)?;
        if !request.head {
            stream
                .write_all(&body[start as usize..(start + length) as usize])
                .map_err(io_error)?;
        }
        Ok(true)
    }
}
pub struct Options {
    pub port: u16,
    pub idle_seconds: u64,
    pub max_seconds: u64,
    pub open: bool,
    pub timings: bool,
}
pub fn serve(source: Source, options: Options) -> Result<()> {
    if source.resources.is_none() {
        return Err(error(ErrorKind::Missing, "board-preview-bindings-required"));
    }
    if !(1..=86400).contains(&options.max_seconds) || !(1..=3600).contains(&options.idle_seconds) {
        return Err(error(ErrorKind::Invalid, "board-host-deadlines"));
    }
    let mut viewer = Viewer::new(source);
    viewer.timings = options.timings;
    let viewer = Arc::new(viewer);
    let listener =
        TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, options.port)).map_err(io_error)?;
    listener.set_nonblocking(true).map_err(io_error)?;
    let host = listener.local_addr().map_err(io_error)?.to_string();
    let mut random = [0; 16];
    getrandom::fill(&mut random).map_err(|_| error(ErrorKind::Unsupported, "board-randomness"))?;
    let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let url = format!("http://{host}/{token}/index.html");
    println!(
        "{}",
        json!({"schema":"reel.workflow-board-host.v1","url":url,"read_only":true,"media_opened_at_startup":0})
    );
    std::io::stdout().flush().map_err(io_error)?;
    if options.open && loopback::open_browser(&url).is_err() {
        eprintln!("Browser launch unavailable; use the private startup URL.");
    }
    let epoch = Instant::now();
    let deadline = epoch + Duration::from_secs(options.max_seconds);
    let last = Arc::new(AtomicU64::new(0));
    let mut workers: Vec<thread::JoinHandle<()>> = vec![];
    loop {
        let mut index = 0;
        while index < workers.len() {
            if workers[index].is_finished() {
                workers
                    .swap_remove(index)
                    .join()
                    .map_err(|_| error(ErrorKind::NeedsRecovery, "board-reader-failed"))?;
            } else {
                index += 1;
            }
        }
        let idle = epoch
            + Duration::from_millis(last.load(Ordering::Relaxed))
            + Duration::from_secs(options.idle_seconds);
        if Instant::now() >= deadline || Instant::now() >= idle {
            break;
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                if workers.len() >= 16 {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                    let _ = loopback::response(&mut stream, 503, "text/plain", 0, "");
                    continue;
                }
                let viewer = Arc::clone(&viewer);
                let host = host.clone();
                let token = token.clone();
                let last = Arc::clone(&last);
                let request_deadline = deadline
                    .min(idle)
                    .min(Instant::now() + Duration::from_secs(10));
                workers.push(thread::spawn(move || {
                    if matches!(
                        viewer.handle(&mut stream, &host, &token, request_deadline),
                        Ok(true)
                    ) {
                        last.fetch_max(epoch.elapsed().as_millis() as u64, Ordering::Relaxed);
                    }
                }));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10))
            }
            Err(e) => return Err(io_error(e)),
        }
    }
    drop(listener);
    for worker in workers {
        worker
            .join()
            .map_err(|_| error(ErrorKind::NeedsRecovery, "board-reader-failed"))?;
    }
    println!(
        "{}",
        json!({"schema":"reel.workflow-board-stopped.v1","jobs_cancelled":false,"claims_released":false,"scratch_retired":false})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support as support;

    #[test]
    fn observation_only_projection_matches_full_rebuild_and_rebuilds_for_new_prefixes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("sample");
        support::create(&root);
        support::advance(&root, false);
        let raw = fs::read(root.join("board.json")).unwrap();
        let source = load(&root.join("board.json"), &reel_workflow::digest(&raw)).unwrap();
        let mut cached = State::new(&source.board);
        let mut rebuilt = State::new(&source.board);
        cached.refresh(&source, None).unwrap();
        rebuilt.refresh(&source, None).unwrap();
        assert_eq!(cached.data, rebuilt.data);
        let extra = root.join("journal/extra");
        for transition in 0..3 {
            match transition {
                0 => fs::write(&extra, b"unexpected").unwrap(),
                1 => fs::remove_file(&extra).unwrap(),
                _ => support::advance(&root, true),
            }
            let mut timings = Timings::new();
            cached.refreshed = None;
            cached.refresh(&source, Some(&mut timings)).unwrap();
            // Force the reference down the complete public projection path.
            rebuilt.task_view = None;
            rebuilt.refreshed = None;
            rebuilt.refresh(&source, None).unwrap();
            assert_eq!(timings.projection_reuses, usize::from(transition < 2));
            assert_eq!(cached.data, rebuilt.data);
            assert_eq!(cached.etag, rebuilt.etag);
            assert_eq!(cached.basis, rebuilt.basis);
            assert_eq!(cached.revision, rebuilt.revision);
            assert_eq!(
                serde_json::to_value(&cached.resources).unwrap(),
                serde_json::to_value(&rebuilt.resources).unwrap()
            );
        }
    }

    #[test]
    fn projection_inputs_track_retained_candidates_even_under_the_same_guard_error() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("sample");
        support::create(&root);
        let raw = fs::read(root.join("board.json")).unwrap();
        let source = load(&root.join("board.json"), &reel_workflow::digest(&raw)).unwrap();
        let mut state = State::new(&source.board);
        let extra = root.join("journal/extra");
        fs::write(&extra, b"unexpected").unwrap();
        state.refresh(&source, None).unwrap();
        let original: Value = serde_json::from_slice(&state.data).unwrap();
        assert_eq!(
            original["tasks"]["redraw-c002"]["code"],
            "board-journal-entry-set"
        );
        let original_revision = state.revision;

        // A successful watcher observation can outlive a failed projection.
        // The next guard error must not hide a newly retained exact result.
        fs::remove_file(&extra).unwrap();
        support::advance(&root, false);
        let (key, watch) = source.board.tasks.iter().next().unwrap();
        state
            .watchers
            .get_mut(key)
            .unwrap()
            .observe(watch, &source.board.project, &mut 0, &mut None)
            .unwrap();
        fs::write(&extra, b"unexpected").unwrap();
        state.refreshed = None;
        state.refresh(&source, None).unwrap();
        let updated: Value = serde_json::from_slice(&state.data).unwrap();
        assert_eq!(original["tasks"], updated["tasks"]);
        assert_ne!(original["units"], updated["units"]);
        assert_eq!(state.revision, original_revision + 1);

        let bytes = state.data.clone();
        let mut timings = Timings::new();
        state.refreshed = None;
        state.refresh(&source, Some(&mut timings)).unwrap();
        assert_eq!(state.data, bytes);
        assert!(matches!(timings.outcome, Outcome::Reused));
        assert_eq!(state.revision, original_revision + 1);

        // Repair changes the public observation even though the retained
        // candidate prefix remains the same. A repeated healthy read reuses it.
        fs::remove_file(&extra).unwrap();
        state.refreshed = None;
        state.refresh(&source, None).unwrap();
        let repaired: Value = serde_json::from_slice(&state.data).unwrap();
        assert_eq!(repaired["tasks"]["redraw-c002"]["state"], "publishing");
        assert_eq!(repaired["units"], updated["units"]);
        assert_eq!(state.revision, original_revision + 2);
        state.refreshed = None;
        let mut timings = Timings::new();
        state.refresh(&source, Some(&mut timings)).unwrap();
        assert!(matches!(timings.outcome, Outcome::Reused));
        assert_eq!(state.revision, original_revision + 2);
    }

    #[test]
    fn guarded_replay_refuses_an_append_it_did_not_pin_and_keeps_budget_checks_live() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("sample");
        support::create(&root);
        let raw = fs::read(root.join("board.json")).unwrap();
        let source = load(&root.join("board.json"), &reel_workflow::digest(&raw)).unwrap();
        let watch = source.board.tasks.values().next().unwrap();
        let mut watcher = Watcher::new();
        let count = watcher.guards(watch, &mut 0).unwrap().unwrap();
        assert_eq!(count, 1);
        support::advance(&root, false);
        let error = watcher
            .observe_guarded(watch, &source.board.project, count, &mut None)
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Busy);
        assert_eq!(error.code, "board-journal-advanced");
        assert!(watcher.validated_observation.is_none());
        assert!(watcher.last_result.is_none());
        let accepted = watcher
            .observe(watch, &source.board.project, &mut 0, &mut None)
            .unwrap();
        assert_eq!(accepted["state"], "publishing");
        assert_eq!(accepted["records"], 2);
        let mut timings = Timings::new();
        assert_eq!(
            watcher
                .observe(
                    watch,
                    &source.board.project,
                    &mut 0,
                    &mut Some(&mut timings)
                )
                .unwrap(),
            accepted
        );
        assert_eq!(timings.journal_reuses, 1);
        let mut wrong = watch.clone();
        wrong.ticket_sha256 = "b".repeat(64);
        let mut rejected = Watcher::new();
        for _ in 0..2 {
            let mut timings = Timings::new();
            assert_eq!(
                rejected
                    .observe(
                        &wrong,
                        &source.board.project,
                        &mut 0,
                        &mut Some(&mut timings)
                    )
                    .unwrap_err()
                    .code,
                "board-journal-ticket-binding"
            );
            assert!(rejected.validated_observation.is_none());
            assert!(rejected.last_result.is_none());
            assert_eq!(timings.journal_reuses, 0);
        }
        let mut exhausted = 16 * 1024 * 1024;
        assert_eq!(
            watcher
                .observe(watch, &source.board.project, &mut exhausted, &mut None)
                .unwrap_err()
                .kind,
            ErrorKind::Budget
        );
        assert_eq!(exhausted, 16 * 1024 * 1024);
        // Budget refusal never replaces or poisons the last successfully bound snapshot.
        assert_eq!(
            watcher
                .observe(watch, &source.board.project, &mut 0, &mut None)
                .unwrap(),
            accepted
        );
    }
}
