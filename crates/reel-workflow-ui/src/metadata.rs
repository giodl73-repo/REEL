//! Conditional responses for already-admitted sanitized board observations.
use crate::{error, model::MAX_CONTROL_BYTES};
use reel_assets::loopback;
use reel_workflow::{ErrorKind, Result};
use sha2::{Digest, Sha256};
use std::{io::Write, net::TcpStream, time::Instant};

// Nonempty-object growth when appending both stamps at maximum revision width.
#[cfg(windows)]
const MAX_STAMP_GROWTH: usize = b",\"basis_sha256\":\"".len() + 64 + b"\",\"revision\":".len() + 20;

fn hash_hex(hash: Sha256) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// A sanitized JSON object encoded once, before observation stamps. The basis
/// covers those exact unstamped bytes; the ETag covers the final response.
pub(crate) struct EncodedView {
    pub basis: String,
    data: Vec<u8>,
    // State before the closing brace, not a finalized basis digest. Both the
    // unstamped basis and stamped response extend this exact byte prefix.
    body_hash: Sha256,
}
impl EncodedView {
    #[cfg(any(unix, test))]
    pub fn new(view: &serde_json::Value) -> Result<Self> {
        if !view.as_object().is_some_and(|object| {
            !object.contains_key("basis_sha256") && !object.contains_key("revision")
        }) {
            return Err(error(ErrorKind::Invalid, "board-view-stamps"));
        }
        let data =
            serde_json::to_vec(view).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
        Self::from_data(data)
    }
    fn from_data(data: Vec<u8>) -> Result<Self> {
        if data.len() as u64 > MAX_CONTROL_BYTES {
            return Err(error(ErrorKind::Budget, "board-view-bytes"));
        }
        // Only our object encoders call this constructor.
        debug_assert_eq!(data.last(), Some(&b'}'));
        let mut body_hash = Sha256::new();
        body_hash.update(&data[..data.len() - 1]);
        let mut basis_hash = body_hash.clone();
        basis_hash.update(b"}");
        Ok(Self {
            basis: hash_hex(basis_hash),
            data,
            body_hash,
        })
    }
    #[cfg(any(unix, test))]
    pub fn finish(self, revision: u64) -> Result<Vec<u8>> {
        Ok(self.stamped(revision)?.data)
    }
    #[cfg(any(windows, test))]
    pub fn finish_with_etag(self, revision: u64) -> Result<(Vec<u8>, String)> {
        let stamped = self.stamped(revision)?;
        let etag = format!("\"{}\"", hash_hex(stamped.body_hash));
        Ok((stamped.data, etag))
    }
    fn stamped(mut self, revision: u64) -> Result<Self> {
        // Encode the small stamp separately, then replace only the object's
        // closing brace. Never reserialize its potentially large metadata body.
        let stamp = serde_json::to_vec(&serde_json::json!({
            "basis_sha256": self.basis, "revision": revision
        }))
        .map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
        let comma = self.data.len() > 2;
        let length = self.data.len() - 1 + usize::from(comma) + stamp.len() - 1;
        if length as u64 > MAX_CONTROL_BYTES {
            return Err(error(ErrorKind::Budget, "board-view-bytes"));
        }
        self.data.pop();
        if comma {
            self.data.push(b',');
            self.body_hash.update(b",");
        }
        self.data.extend_from_slice(&stamp[1..]);
        self.body_hash.update(&stamp[1..]);
        Ok(self)
    }
}

/// Encoded public fields around the task-observation slot. Only the Windows
/// viewer reprojects live journals; snapshot hosts encode their fixed view once.
#[cfg(windows)]
pub(crate) struct TaskView {
    prefix: Box<[u8]>,
    suffix: Box<[u8]>,
}
#[cfg(windows)]
impl TaskView {
    pub fn new(view: &serde_json::Value) -> Result<Self> {
        let object = view
            .as_object()
            .filter(|object| {
                !object.contains_key("basis_sha256") && !object.contains_key("revision")
            })
            .ok_or_else(|| error(ErrorKind::Invalid, "board-view-stamps"))?;
        if !object
            .get("tasks")
            .is_some_and(serde_json::Value::is_object)
        {
            return Err(error(ErrorKind::Invalid, "board-view-tasks"));
        }
        let mut prefix = vec![b'{'];
        let mut suffix = Vec::new();
        let mut after_tasks = false;
        // Iterate the same map order as Value serialization. Every key/value
        // is serialized by serde_json; no JSON text search or raw input splice.
        for (index, (key, value)) in object.iter().enumerate() {
            let output = if after_tasks {
                &mut suffix
            } else {
                &mut prefix
            };
            if index != 0 {
                output.push(b',');
            }
            serde_json::to_writer(&mut *output, key)
                .map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
            output.push(b':');
            if key == "tasks" {
                after_tasks = true;
            } else {
                serde_json::to_writer(output, value)
                    .map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
            }
        }
        suffix.push(b'}');
        if (prefix.len() + suffix.len() + 2) as u64 > MAX_CONTROL_BYTES {
            return Err(error(ErrorKind::Budget, "board-view-bytes"));
        }
        Ok(Self {
            prefix: prefix.into_boxed_slice(),
            suffix: suffix.into_boxed_slice(),
        })
    }
    pub fn encode(
        &self,
        tasks: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<EncodedView> {
        let tasks =
            serde_json::to_vec(tasks).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
        let length = self.prefix.len() + tasks.len() + self.suffix.len();
        if length as u64 > MAX_CONTROL_BYTES {
            return Err(error(ErrorKind::Budget, "board-view-bytes"));
        }
        // Leave room for bounded stamps so final publication need not grow and
        // copy the entire response allocation after the basis has been hashed.
        let mut data =
            Vec::with_capacity((length + MAX_STAMP_GROWTH).min(MAX_CONTROL_BYTES as usize));
        data.extend_from_slice(&self.prefix);
        data.extend_from_slice(&tasks);
        data.extend_from_slice(&self.suffix);
        EncodedView::from_data(data)
    }
}

fn reel_metadata_io_error(_: std::io::Error) -> reel_workflow::Error {
    error(ErrorKind::NeedsRecovery, "board-metadata-transport")
}

pub(crate) fn send(
    stream: &mut TcpStream,
    request: &loopback::Request,
    data: &[u8],
    etag: &str,
    timing: Option<&str>,
    deadline: Instant,
) -> Result<bool> {
    if Instant::now() >= deadline {
        return Ok(false);
    }
    let mut extra = format!("ETag: {etag}\r\n");
    if let Some(timing) = timing {
        extra.push_str(&format!("Server-Timing: {timing}\r\n"));
    }
    if request.matches_etag(etag) {
        // A 304 has no payload. Its Content-Length is the full representation
        // length (HTTP semantics), rather than the number of bytes sent here.
        loopback::response(
            stream,
            304,
            "application/json; charset=utf-8",
            data.len() as u64,
            &extra,
        )
        .map_err(reel_metadata_io_error)?;
        return Ok(true);
    }
    let (start, length, partial) =
        match loopback::byte_range(request.range.as_deref(), data.len() as u64) {
            Ok(range) => range,
            Err(status) => {
                loopback::response(stream, status, "text/plain", 0, "")
                    .map_err(reel_metadata_io_error)?;
                return Ok(false);
            }
        };
    if partial {
        extra.push_str(&format!(
            "Content-Range: bytes {}-{}/{}\r\n",
            start,
            start + length - 1,
            data.len()
        ));
    }
    loopback::response(
        stream,
        if partial { 206 } else { 200 },
        "application/json; charset=utf-8",
        length,
        &extra,
    )
    .map_err(reel_metadata_io_error)?;
    if !request.head {
        for chunk in data[start as usize..(start + length) as usize].chunks(65536) {
            if Instant::now() >= deadline {
                return Ok(false);
            }
            stream.write_all(chunk).map_err(reel_metadata_io_error)?;
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn shared_hash_prefix_matches_independent_digests_across_block_boundaries() {
        for value in std::iter::once(json!({})).chain(
            (0..=130)
                .chain([1023, 1024, 1025, 65535, 65536, 65537])
                .map(|length| json!({"text":"x".repeat(length)})),
        ) {
            let original = serde_json::to_vec(&value).unwrap();
            for revision in [0, 1, 9, 10, u64::MAX] {
                let encoded = EncodedView::new(&value).unwrap();
                assert_eq!(encoded.basis, reel_workflow::digest(&original));
                let expected = EncodedView::new(&value).unwrap().finish(revision).unwrap();
                let (body, etag) = encoded.finish_with_etag(revision).unwrap();
                assert_eq!(body, expected);
                assert_eq!(etag, format!("\"{}\"", reel_workflow::digest(&body)));
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn task_slots_preserve_exact_serialization_without_matching_json_text() {
        for mut view in [
            json!({"tasks":{}}),
            json!({"a":"Mañana \"tasks\":{} \\ path\n", "tasks":{}, "z":{"tasks":[1,null,true]}}),
            json!({"tasks":{}, "units":[{"text":"雪\t\"tasks\""}]}),
            json!({"approvals":[], "tasks":{}}),
        ] {
            let template = TaskView::new(&view).unwrap();
            for tasks in [
                std::collections::BTreeMap::new(),
                std::collections::BTreeMap::from([
                    (
                        "z".into(),
                        json!({"state":"needs-recovery", "code":"quoted\"tasks"}),
                    ),
                    (
                        "a".into(),
                        json!({"state":"publishing", "language":"es", "records":2}),
                    ),
                ]),
            ] {
                view["tasks"] = json!(tasks);
                for revision in [1, u64::MAX] {
                    let expected = EncodedView::new(&view).unwrap();
                    let actual = template.encode(&tasks).unwrap();
                    assert_eq!(actual.basis, expected.basis);
                    let capacity = actual.data.capacity();
                    let (body, etag) = actual.finish_with_etag(revision).unwrap();
                    assert_eq!(
                        body.capacity(),
                        capacity,
                        "Reserved stamps must avoid response reallocation."
                    );
                    assert_eq!(etag, format!("\"{}\"", reel_workflow::digest(&body)));
                    assert_eq!(body, expected.finish(revision).unwrap());
                }
            }
        }
        for value in [
            json!(null),
            json!([]),
            json!({"tasks":{},"revision":1}),
            json!({"tasks":{},"basis_sha256":"old"}),
        ] {
            assert_eq!(
                TaskView::new(&value).err().unwrap().code,
                "board-view-stamps"
            );
        }
        for value in [json!({}), json!({"tasks":null}), json!({"tasks":[]})] {
            assert_eq!(
                TaskView::new(&value).err().unwrap().code,
                "board-view-tasks"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn task_slots_enforce_both_unstamped_and_final_response_bounds() {
        let template = TaskView::new(&json!({"tasks":{}})).unwrap();
        let overhead = template
            .encode(&std::collections::BTreeMap::from([(
                "text".into(),
                json!(""),
            )]))
            .unwrap()
            .finish(u64::MAX)
            .unwrap()
            .len();
        for extra in [0, 1] {
            let tasks = std::collections::BTreeMap::from([(
                "text".into(),
                json!("x".repeat(MAX_CONTROL_BYTES as usize - overhead + extra)),
            )]);
            let result = template.encode(&tasks).unwrap().finish_with_etag(u64::MAX);
            if extra == 0 {
                let (body, etag) = result.unwrap();
                assert_eq!(body.len() as u64, MAX_CONTROL_BYTES);
                assert_eq!(etag, format!("\"{}\"", reel_workflow::digest(&body)));
            } else {
                assert_eq!(result.unwrap_err().code, "board-view-bytes");
            }
        }
        assert_eq!(
            template
                .encode(&std::collections::BTreeMap::from([(
                    "text".into(),
                    json!("x".repeat(MAX_CONTROL_BYTES as usize))
                ),]))
                .err()
                .unwrap()
                .code,
            "board-view-bytes"
        );
        assert_eq!(
            TaskView::new(&json!({"tasks":{},"text":"x".repeat(MAX_CONTROL_BYTES as usize)}))
                .err()
                .unwrap()
                .code,
            "board-view-bytes"
        );
    }

    #[test]
    fn stamps_preserve_the_exact_basis_and_json_payload() {
        for value in [
            json!({}),
            json!({"text":"Mañana \"quoted\" \\ path\n", "nested":{"z":null,"a":[1,true]}}),
        ] {
            let original = serde_json::to_vec(&value).unwrap();
            for revision in [1, u64::MAX] {
                let encoded = EncodedView::new(&value).unwrap();
                assert_eq!(encoded.basis, reel_workflow::digest(&original));
                let body = encoded.finish(revision).unwrap();
                assert!(body.starts_with(&original[..original.len() - 1]));
                let mut parsed: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(parsed["revision"], revision);
                assert_eq!(parsed["basis_sha256"], reel_workflow::digest(&original));
                parsed.as_object_mut().unwrap().remove("revision");
                parsed.as_object_mut().unwrap().remove("basis_sha256");
                assert_eq!(parsed, value);
            }
        }
    }

    #[test]
    fn stamps_reject_nonobjects_and_existing_metadata_keys() {
        for value in [
            json!(null),
            json!([]),
            json!({"revision":null}),
            json!({"basis_sha256":"old"}),
        ] {
            assert_eq!(
                EncodedView::new(&value).err().unwrap().code,
                "board-view-stamps"
            );
        }
    }

    #[test]
    fn response_bound_includes_stamps_and_maximum_revision_width() {
        let overhead = EncodedView::new(&json!({"text":""}))
            .unwrap()
            .finish(u64::MAX)
            .unwrap()
            .len();
        for extra in [0, 1] {
            let value = json!({"text":"x".repeat(MAX_CONTROL_BYTES as usize - overhead + extra)});
            let result = EncodedView::new(&value).unwrap().finish(u64::MAX);
            if extra == 0 {
                assert_eq!(result.unwrap().len() as u64, MAX_CONTROL_BYTES);
            } else {
                assert_eq!(result.unwrap_err().code, "board-view-bytes");
            }
        }
        let oversized = json!({"text":"x".repeat(MAX_CONTROL_BYTES as usize)});
        assert_eq!(
            EncodedView::new(&oversized).err().unwrap().code,
            "board-view-bytes"
        );
    }
}
