//! Conditional responses for already-admitted sanitized board observations.
use crate::error;
use reel_assets::loopback;
use reel_workflow::{ErrorKind, Result};
use std::{io::Write, net::TcpStream, time::Instant};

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
