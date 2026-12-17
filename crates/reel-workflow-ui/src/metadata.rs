//! Conditional responses for already-admitted sanitized board observations.
use crate::{error, model::MAX_CONTROL_BYTES};
use reel_assets::loopback;
use reel_workflow::{ErrorKind, Result};
use std::{io::Write, net::TcpStream, time::Instant};

/// A sanitized JSON object encoded once, before observation stamps. The basis
/// covers those exact unstamped bytes; the ETag covers the final response.
pub(crate) struct EncodedView {
    pub basis: String,
    data: Vec<u8>,
}
impl EncodedView {
    pub fn new(view: &serde_json::Value) -> Result<Self> {
        if !view.as_object().is_some_and(|object| {
            !object.contains_key("basis_sha256") && !object.contains_key("revision")
        }) {
            return Err(error(ErrorKind::Invalid, "board-view-stamps"));
        }
        let data =
            serde_json::to_vec(view).map_err(|_| error(ErrorKind::Invalid, "board-view-json"))?;
        if data.len() as u64 > MAX_CONTROL_BYTES {
            return Err(error(ErrorKind::Budget, "board-view-bytes"));
        }
        Ok(Self {
            basis: reel_workflow::digest(&data),
            data,
        })
    }
    pub fn finish(mut self, revision: u64) -> Result<Vec<u8>> {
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
        }
        self.data.extend_from_slice(&stamp[1..]);
        Ok(self.data)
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
    deadline: Instant,
) -> Result<bool> {
    if Instant::now() >= deadline {
        return Ok(false);
    }
    let mut extra = format!("ETag: {etag}\r\n");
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
