//! Cooperative immutable preview buffers, not native namespace/custody guards.
use crate::{Board, MAX_CONTROL_BYTES, MAX_PREVIEW_BYTES, Media, error, mime};
use reel_workflow::{ErrorKind, Result};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io::Read,
    os::unix::fs::OpenOptionsExt,
    sync::{
        Arc, Mutex, MutexGuard, TryLockError,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

pub(crate) const PAYLOAD_BUDGET: u64 = 256 * 1024 * 1024;
const CACHE_ENTRIES: usize = 8;

struct Budget {
    limit: u64,
    used: AtomicU64,
}
impl Budget {
    fn reserve(self: &Arc<Self>, bytes: u64) -> Result<Reservation> {
        let mut used = self.used.load(Ordering::Acquire);
        loop {
            let next = used
                .checked_add(bytes)
                .filter(|next| *next <= self.limit)
                .ok_or_else(|| error(ErrorKind::Budget, "board-snapshot-budget"))?;
            match self
                .used
                .compare_exchange_weak(used, next, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => break,
                Err(current) => used = current,
            }
        }
        Ok(Reservation {
            budget: Arc::clone(self),
            bytes,
        })
    }
}
struct Reservation {
    budget: Arc<Budget>,
    bytes: u64,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        self.budget.used.fetch_sub(self.bytes, Ordering::AcqRel);
    }
}
pub(crate) struct Preview {
    pub data: Vec<u8>,
    pub sha256: String,
    pub mime: &'static str,
    // Drop payload before releasing its reservation, including after eviction.
    _reservation: Reservation,
}

fn access(e: std::io::Error) -> reel_workflow::Error {
    error(
        if e.kind() == std::io::ErrorKind::NotFound {
            ErrorKind::Missing
        } else {
            ErrorKind::Denied
        },
        "board-snapshot-access",
    )
}
fn deadline_check(deadline: Instant) -> Result<()> {
    if Instant::now() >= deadline {
        return Err(error(ErrorKind::Budget, "board-snapshot-deadline"));
    }
    Ok(())
}
fn load(media: &Media, reservation: Reservation, deadline: Instant) -> Result<Preview> {
    deadline_check(deadline)?;
    let mime = mime(&media.artifact.media_type)
        .ok_or_else(|| error(ErrorKind::Unsupported, "board-preview-type"))?;
    if media.artifact.bytes > MAX_PREVIEW_BYTES {
        return Err(error(ErrorKind::Budget, "board-preview-bytes"));
    }
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(&media.path)
        .map_err(access)?;
    let metadata = file.metadata().map_err(access)?;
    if !metadata.is_file() || metadata.len() != media.artifact.bytes {
        return Err(error(ErrorKind::Integrity, "board-snapshot-file"));
    }
    let length = usize::try_from(media.artifact.bytes)
        .map_err(|_| error(ErrorKind::Budget, "board-preview-bytes"))?;
    let mut data = Vec::new();
    data.try_reserve_exact(length)
        .map_err(|_| error(ErrorKind::Budget, "board-snapshot-allocation"))?;
    data.resize(length, 0);
    let mut offset = 0;
    while offset < length {
        deadline_check(deadline)?;
        let end = (offset + 65536).min(length);
        let count = file.read(&mut data[offset..end]).map_err(access)?;
        if count == 0 {
            return Err(error(ErrorKind::Integrity, "board-snapshot-short-read"));
        }
        offset += count;
    }
    deadline_check(deadline)?;
    let mut extra = [0];
    if file.read(&mut extra).map_err(access)? != 0
        || reel_workflow::digest(&data) != media.artifact.sha256
    {
        return Err(error(ErrorKind::Integrity, "board-snapshot-content"));
    }
    deadline_check(deadline)?;
    Ok(Preview {
        data,
        sha256: media.artifact.sha256.clone(),
        mime,
        _reservation: reservation,
    })
}

pub(crate) struct Store {
    resources: BTreeMap<String, Media>,
    cache: Mutex<BTreeMap<String, Arc<Preview>>>,
    budget: Arc<Budget>,
}
impl Store {
    pub fn new(resources: BTreeMap<String, Media>) -> Self {
        Self::with_budget(resources, PAYLOAD_BUDGET)
    }
    fn with_budget(resources: BTreeMap<String, Media>, limit: u64) -> Self {
        Self {
            resources,
            cache: Mutex::new(BTreeMap::new()),
            budget: Arc::new(Budget {
                limit,
                used: AtomicU64::new(0),
            }),
        }
    }
    pub fn used(&self) -> u64 {
        self.budget.used.load(Ordering::Acquire)
    }
    fn lock(&self, deadline: Instant) -> Result<MutexGuard<'_, BTreeMap<String, Arc<Preview>>>> {
        // Serialize loads, including verification, so duplicate requests cannot
        // allocate duplicate payloads. Waiting consumes no payload reservation.
        loop {
            deadline_check(deadline)?;
            match self.cache.try_lock() {
                Ok(guard) => return Ok(guard),
                Err(TryLockError::Poisoned(_)) => {
                    return Err(error(ErrorKind::Busy, "board-snapshot-cache"));
                }
                Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(2)),
            }
        }
    }
    pub fn preview(&self, key: &str, deadline: Instant) -> Result<Arc<Preview>> {
        let media = self
            .resources
            .get(key)
            .ok_or_else(|| error(ErrorKind::Missing, "board-preview-not-declared"))?;
        let mut cache = self.lock(deadline)?;
        if let Some(value) = cache.get(key) {
            return Ok(Arc::clone(value));
        }
        let reservation = loop {
            if cache.len() < CACHE_ENTRIES
                && let Ok(reservation) = self.budget.reserve(media.artifact.bytes)
            {
                break reservation;
            }
            // Active responses pin their buffers and remain charged. Do not
            // evict those entries and start a second load of the same key.
            let key = cache
                .iter()
                .find(|(_, value)| Arc::strong_count(value) == 1)
                .map(|(key, _)| key.clone())
                .ok_or_else(|| error(ErrorKind::Budget, "board-snapshot-budget"))?;
            cache.remove(&key);
        };
        let value = Arc::new(load(media, reservation, deadline)?);
        cache.insert(key.into(), Arc::clone(&value));
        Ok(value)
    }
}

pub(crate) fn public_view(board: &Board, pin: &str) -> Result<Vec<u8>> {
    board.check()?;
    // Remove private bindings before serialization, including the original
    // journal output paths. No journal observation is attempted on this route.
    let mut public = board.clone();
    public.media.clear();
    public.tasks.clear();
    let mut view =
        serde_json::to_value(public).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
    let object = view.as_object_mut().unwrap();
    object.remove("media");
    object.remove("tasks");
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
    let tasks: BTreeMap<_, _> = board.tasks.keys().map(|key| (key, json!({
        "state":"not-observed", "label":"Snapshot view: live journal observations unavailable", "native_custody_verified":false
    }))).collect();
    view["tasks"] = json!(tasks);
    view["cue_candidates"] = json!([]);
    view["board_pin"] = json!(pin);
    view["read_only"] = json!(true);
    view["approvals_verified"] = json!(false);
    view["native_custody_verified"] = json!(false);
    view["observation_mode"] = json!("snapshot");
    let basis =
        serde_json::to_vec(&view).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
    view["basis_sha256"] = json!(reel_workflow::digest(&basis));
    view["revision"] = json!(1);
    let data =
        serde_json::to_vec(&view).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
    if data.len() as u64 > MAX_CONTROL_BYTES {
        return Err(error(ErrorKind::Budget, "board-view-bytes"));
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reel_workflow::Artifact;
    use std::{fs, sync::Barrier};

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }
    fn media(root: &std::path::Path, name: &str, data: &[u8]) -> Media {
        let path = root.join(name);
        fs::write(&path, data).unwrap();
        Media {
            path,
            artifact: Artifact {
                logical_id: format!("fixture/{name}"),
                sha256: reel_workflow::digest(data),
                bytes: data.len() as u64,
                media_type: "image/png".into(),
            },
            subject: None,
        }
    }
    fn refused(store: &Store, key: &str) -> reel_workflow::Error {
        match store.preview(key, deadline()) {
            Ok(_) => panic!("expected refusal"),
            Err(e) => e,
        }
    }

    #[test]
    fn active_snapshots_hold_budget_through_eviction_and_recover_after_drop() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::with_budget(
            BTreeMap::from([
                ("a".into(), media(temp.path(), "a", b"old!")),
                ("b".into(), media(temp.path(), "b", b"new!")),
            ]),
            4,
        );
        let a = store.preview("a", deadline()).unwrap();
        assert_eq!(store.used(), 4);
        assert_eq!(refused(&store, "b").code, "board-snapshot-budget");
        // Even removing the cache owner cannot release an active response's
        // reservation. Production eviction only chooses inactive entries.
        store.cache.lock().unwrap().clear();
        assert_eq!(store.used(), 4);
        assert_eq!(refused(&store, "b").code, "board-snapshot-budget");
        assert_eq!(a.data, b"old!");
        drop(a);
        assert_eq!(store.used(), 0);
        let b = store.preview("b", deadline()).unwrap();
        assert_eq!(b.data, b"new!");
        drop(b);
        store.cache.lock().unwrap().clear();
        assert_eq!(store.used(), 0);
    }

    #[test]
    fn loading_and_failed_loads_are_charged_and_release_their_reservations() {
        let temp = tempfile::tempdir().unwrap();
        let descriptor = media(temp.path(), "a", b"data");
        let budget = Arc::new(Budget {
            limit: 4,
            used: AtomicU64::new(0),
        });
        let loading = budget.reserve(4).unwrap();
        assert_eq!(budget.used.load(Ordering::Acquire), 4);
        assert!(budget.reserve(1).is_err());
        fs::write(&descriptor.path, b"oops").unwrap();
        assert!(load(&descriptor, loading, deadline()).is_err());
        assert_eq!(budget.used.load(Ordering::Acquire), 0);
        let store = Store::with_budget(BTreeMap::from([("a".into(), descriptor.clone())]), 4);
        assert_eq!(refused(&store, "a").code, "board-snapshot-content");
        assert_eq!(store.used(), 0);
        fs::write(descriptor.path, b"data").unwrap();
        assert_eq!(store.preview("a", deadline()).unwrap().data, b"data");
    }

    #[test]
    fn duplicate_concurrent_requests_share_one_verified_payload() {
        let temp = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::with_budget(
            BTreeMap::from([("a".into(), media(temp.path(), "a", &[42; 65536]))]),
            65536,
        ));
        let barrier = Arc::new(Barrier::new(9));
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let store = Arc::clone(&store);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    store.preview("a", deadline()).unwrap()
                })
            })
            .collect();
        barrier.wait();
        let snapshots: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert!(snapshots.iter().all(|p| Arc::ptr_eq(p, &snapshots[0])));
        assert_eq!(store.used(), 65536);
        let guard = store.cache.lock().unwrap();
        assert!(
            store
                .preview("a", Instant::now() + Duration::from_millis(10))
                .is_err()
        );
        drop(guard);
        assert_eq!(store.used(), 65536);
    }

    #[test]
    fn source_replacement_cannot_change_snapshots_and_evicted_bytes_revalidate() {
        let temp = tempfile::tempdir().unwrap();
        let a = media(temp.path(), "a", b"old!");
        let store = Store::with_budget(BTreeMap::from([("a".into(), a.clone())]), 4);
        let active = store.preview("a", deadline()).unwrap();
        fs::write(&a.path, b"new!").unwrap();
        let replacement = temp.path().join("replacement");
        fs::write(&replacement, b"swap").unwrap();
        fs::rename(&replacement, &a.path).unwrap();
        assert_eq!(active.data, b"old!");
        assert!(Arc::ptr_eq(
            &active,
            &store.preview("a", deadline()).unwrap()
        ));
        drop(active);
        store.cache.lock().unwrap().clear();
        assert_eq!(refused(&store, "a").code, "board-snapshot-content");
        assert_eq!(store.used(), 0);
    }

    #[test]
    fn preview_open_refuses_aliases_nonregular_files_and_wrong_lengths() {
        use std::{
            ffi::CString,
            os::unix::{ffi::OsStrExt, fs::symlink},
        };
        let temp = tempfile::tempdir().unwrap();
        let original = media(temp.path(), "original", b"data");
        let mut alias = original.clone();
        alias.path = temp.path().join("alias");
        symlink(&original.path, &alias.path).unwrap();
        let mut fifo = original.clone();
        fifo.path = temp.path().join("fifo");
        let name = CString::new(fifo.path.as_os_str().as_bytes()).unwrap();
        // mkfifo only creates a fixture node under our owned temporary root.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        let mut directory = original.clone();
        directory.path = temp.path().to_path_buf();
        let mut short = original.clone();
        short.artifact.bytes += 1;
        let mut oversized = original.clone();
        oversized.artifact.bytes = MAX_PREVIEW_BYTES + 1;
        let mut missing = original;
        missing.path = temp.path().join("missing");
        for descriptor in [alias, fifo, directory, short, oversized, missing] {
            let store = Store::new(BTreeMap::from([("a".into(), descriptor)]));
            assert!(store.preview("a", deadline()).is_err());
            assert_eq!(store.used(), 0);
        }
    }

    #[test]
    fn cache_entry_limit_and_payload_eviction_do_not_change_live_responses() {
        let temp = tempfile::tempdir().unwrap();
        let resources = (0..9)
            .map(|i| {
                (
                    format!("k{i}"),
                    media(temp.path(), &format!("p{i}"), &[i; 4]),
                )
            })
            .collect();
        let store = Store::with_budget(resources, 36);
        let active: Vec<_> = (0..8)
            .map(|i| store.preview(&format!("k{i}"), deadline()).unwrap())
            .collect();
        assert_eq!(refused(&store, "k8").code, "board-snapshot-budget");
        assert_eq!(store.used(), 32);
        drop(active);
        assert_eq!(store.preview("k8", deadline()).unwrap().data, &[8; 4]);
        assert_eq!(store.cache.lock().unwrap().len(), 8);
        assert_eq!(store.used(), 32);
    }
}
