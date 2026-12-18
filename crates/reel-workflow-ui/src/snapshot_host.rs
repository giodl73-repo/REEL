//! Explicit macOS/Linux loopback previews over verified private buffers.
//! No live journals, native guards, execution, selection or publication.
use crate::{
    control, error,
    snapshot::{PAYLOAD_BUDGET, Store, public_view},
};
use reel_assets::loopback;
use reel_workflow::{ErrorKind, Result};
use serde_json::json;
use std::{
    io::Write,
    net::{Ipv4Addr, Shutdown, TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

pub struct Options {
    pub port: u16,
    pub idle_seconds: u64,
    pub max_seconds: u64,
    pub open: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            port: 0,
            idle_seconds: 900,
            max_seconds: 21600,
            open: false,
        }
    }
}
impl Options {
    pub fn parse(args: &[String]) -> Result<Self> {
        let mut value = Self::default();
        let mut args = args.iter();
        while let Some(key) = args.next() {
            if key == "--open" {
                value.open = true;
                continue;
            }
            if !["--port", "--idle-seconds", "--max-seconds"].contains(&key.as_str()) {
                return Err(error(ErrorKind::Invalid, "board-options"));
            }
            let raw = args
                .next()
                .ok_or_else(|| error(ErrorKind::Invalid, "board-option-value"))?;
            let invalid = |_| error(ErrorKind::Invalid, "board-option-value");
            match key.as_str() {
                "--port" => value.port = raw.parse().map_err(invalid)?,
                "--idle-seconds" => value.idle_seconds = raw.parse().map_err(invalid)?,
                _ => value.max_seconds = raw.parse().map_err(invalid)?,
            }
        }
        value.check()?;
        Ok(value)
    }
    fn check(&self) -> Result<()> {
        if !(1..=86400).contains(&self.max_seconds) || !(1..=3600).contains(&self.idle_seconds) {
            return Err(error(ErrorKind::Invalid, "board-host-deadlines"));
        }
        Ok(())
    }
}
fn io_error(_: std::io::Error) -> reel_workflow::Error {
    error(ErrorKind::NeedsRecovery, "board-snapshot-transport")
}

struct Viewer {
    data: Vec<u8>,
    etag: String,
    previews: Store,
}
impl Viewer {
    fn handle(
        &self,
        stream: &mut TcpStream,
        host: &str,
        token: &str,
        deadline: Instant,
    ) -> Result<bool> {
        let request = match loopback::read_request(stream, host, token, deadline) {
            Ok(request) => request,
            Err(status) => {
                let _ = loopback::response(stream, status, "text/plain", 0, "");
                return Ok(false);
            }
        };
        if request.path == "state.json" {
            return crate::metadata::send(stream, &request, &self.data, &self.etag, None, deadline);
        }
        if let Some(key) = request.path.strip_prefix("media/") {
            let resource = match self.previews.preview(key, deadline) {
                Ok(resource) => resource,
                Err(e) => {
                    let status = match e.kind {
                        ErrorKind::Missing => 404,
                        ErrorKind::Budget | ErrorKind::Busy => 503,
                        _ => 409,
                    };
                    loopback::response(stream, status, "text/plain", 0, "").map_err(io_error)?;
                    return Ok(false);
                }
            };
            // The Arc keeps both immutable payload and its budget reservation
            // alive until this entire response completes or fails.
            return send(
                stream,
                &request,
                &resource.data,
                resource.mime,
                Some(&resource.sha256),
                deadline,
            );
        }
        let (body, mime): (&[u8], &str) = match request.path.as_str() {
            "index.html" => (include_bytes!("board.html"), "text/html; charset=utf-8"),
            "board.js" => (
                include_bytes!("board.js"),
                "application/javascript; charset=utf-8",
            ),
            "board-references.mjs" => (
                include_bytes!("board-references.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-handoff.mjs" => (
                include_bytes!("board-handoff.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "folio-review-handoff.mjs" => (
                include_bytes!("folio-review-handoff.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "reader-capabilities.json" => (
                include_bytes!("reader-capabilities.json"),
                "application/json; charset=utf-8",
            ),
            "board-index.mjs" => (
                include_bytes!("board-index.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-auditions.mjs" => (
                include_bytes!("board-auditions.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-cues.mjs" => (
                include_bytes!("board-cues.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-markers.mjs" => (
                include_bytes!("board-markers.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-attention.mjs" => (
                include_bytes!("board-attention.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-review.mjs" => (
                include_bytes!("board-review.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board-observer.mjs" => (
                include_bytes!("board-observer.mjs"),
                "application/javascript; charset=utf-8",
            ),
            "board.css" => (include_bytes!("board.css"), "text/css; charset=utf-8"),
            _ => {
                loopback::response(stream, 404, "text/plain", 0, "").map_err(io_error)?;
                return Ok(false);
            }
        };
        send(stream, &request, body, mime, None, deadline)
    }
}

fn send(
    stream: &mut TcpStream,
    request: &loopback::Request,
    body: &[u8],
    mime: &str,
    pin: Option<&str>,
    deadline: Instant,
) -> Result<bool> {
    let (start, length, partial) =
        match loopback::byte_range(request.range.as_deref(), body.len() as u64) {
            Ok(range) => range,
            Err(status) => {
                loopback::response(
                    stream,
                    status,
                    "text/plain",
                    0,
                    &format!("Content-Range: bytes */{}\r\n", body.len()),
                )
                .map_err(io_error)?;
                return Ok(false);
            }
        };
    if Instant::now() >= deadline {
        return Ok(false);
    }
    let mut extra = String::from("Accept-Ranges: bytes\r\n");
    if partial {
        extra.push_str(&format!(
            "Content-Range: bytes {}-{}/{}\r\n",
            start,
            start + length - 1,
            body.len()
        ));
    }
    if let Some(pin) = pin {
        extra.push_str(&format!("ETag: \"{pin}\"\r\n"));
    }
    loopback::response(
        stream,
        if partial { 206 } else { 200 },
        mime,
        length,
        &extra,
    )
    .map_err(io_error)?;
    if !request.head {
        // Write borrowed ranges directly, never clone a full preview per client.
        for chunk in body[start as usize..(start + length) as usize].chunks(65536) {
            if Instant::now() >= deadline {
                return Ok(false);
            }
            stream.write_all(chunk).map_err(io_error)?;
        }
    }
    Ok(true)
}

pub fn serve(path: &Path, pin: &str, options: Options) -> Result<()> {
    serve_with_bindings(path, pin, options, None)
}

pub fn serve_with_bindings(
    path: &Path,
    pin: &str,
    options: Options,
    binding: Option<crate::preview_bindings::Input<'_>>,
) -> Result<()> {
    options.check()?;
    let board = control::check(path, pin)?;
    let resources = if let Some(binding) = binding {
        let raw = control::read(binding.path)?;
        crate::preview_bindings::resolve(&board, pin, &raw, binding.sha256)?
    } else {
        crate::preview_bindings::unconfigured(&board)
            .ok_or_else(|| error(ErrorKind::Missing, "board-preview-bindings-required"))?
    };
    let data = public_view(&board, pin)?;
    let viewer = Arc::new(Viewer {
        etag: format!("\"{}\"", reel_workflow::digest(&data)),
        data,
        previews: Store::new(resources),
    });
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, options.port)).map_err(io_error)?;
    listener.set_nonblocking(true).map_err(io_error)?;
    let host = listener.local_addr().map_err(io_error)?.to_string();
    let mut random = [0; 16];
    getrandom::fill(&mut random).map_err(|_| error(ErrorKind::Unsupported, "board-randomness"))?;
    let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let url = format!("http://{host}/{token}/index.html");
    println!(
        "{}",
        json!({"schema":"reel.workflow-board-host.v1", "url":url,
        "read_only":true,"observation_mode":"snapshot","native_custody_verified":false,
        "media_opened_at_startup":0,"preview_payload_bytes":viewer.previews.used(),
        "preview_payload_budget_bytes":PAYLOAD_BUDGET,"journal_observations":false})
    );
    std::io::stdout().flush().map_err(io_error)?;
    if options.open && loopback::open_browser(&url).is_err() {
        eprintln!("Browser launch unavailable; use the private startup URL.");
    }
    let epoch = Instant::now();
    let deadline = epoch + Duration::from_secs(options.max_seconds);
    let last = Arc::new(AtomicU64::new(0));
    let mut workers: Vec<thread::JoinHandle<()>> = Vec::new();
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
                    // Consume a bounded valid header before rejecting it.
                    // Closing with its unread bytes can reset the connection
                    // and discard the 503, especially on macOS.
                    let busy_deadline = deadline.min(Instant::now() + Duration::from_millis(100));
                    let status =
                        match loopback::read_request(&mut stream, &host, &token, busy_deadline) {
                            Ok(_) => 503,
                            Err(status) => status,
                        };
                    let _ = loopback::response(&mut stream, status, "text/plain", 0, "");
                    let _ = stream.shutdown(Shutdown::Write);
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
    drop(viewer);
    println!(
        "{}",
        json!({"schema":"reel.workflow-board-stopped.v1","jobs_cancelled":false,"claims_released":false,"scratch_retired":false})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Media;
    use reel_workflow::Artifact;
    use std::{collections::BTreeMap, fs, io::Read, os::fd::AsRawFd};

    #[test]
    fn response_in_flight_keeps_verified_bytes_and_reservation_after_source_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("preview.wav");
        let expected = vec![37; 4 * 1024 * 1024];
        fs::write(&path, &expected).unwrap();
        let descriptor = Media {
            path: path.clone(),
            artifact: Artifact {
                logical_id: "synthetic/response".into(),
                sha256: reel_workflow::digest(&expected),
                bytes: expected.len() as u64,
                media_type: "audio/wav".into(),
            },
            subject: None,
        };
        let viewer = Arc::new(Viewer {
            data: b"{}".to_vec(),
            etag: format!("\"{}\"", reel_workflow::digest(b"{}")),
            previews: Store::new(BTreeMap::from([("sound".into(), descriptor)])),
        });
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let authority = listener.local_addr().unwrap().to_string();
        let server = Arc::clone(&viewer);
        let server_authority = authority.clone();
        let worker = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let capacity: libc::c_int = 4096;
            // Bound the loopback send buffer so the response remains active
            // while the client pauses after headers and changes the source.
            assert_eq!(
                unsafe {
                    libc::setsockopt(
                        socket.as_raw_fd(),
                        libc::SOL_SOCKET,
                        libc::SO_SNDBUF,
                        &capacity as *const _ as *const libc::c_void,
                        std::mem::size_of_val(&capacity) as libc::socklen_t,
                    )
                },
                0
            );
            server
                .handle(
                    &mut socket,
                    &server_authority,
                    "test-token",
                    Instant::now() + Duration::from_secs(8),
                )
                .unwrap()
        });
        let mut client = TcpStream::connect(&authority).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        write!(
            client,
            "GET /test-token/media/sound HTTP/1.1\r\nHost: {authority}\r\n\r\n"
        )
        .unwrap();
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            client.read_exact(&mut byte).unwrap();
            header.extend(byte);
        }
        assert!(header.starts_with(b"HTTP/1.1 200"));
        assert_eq!(viewer.previews.used(), expected.len() as u64);
        assert!(
            !worker.is_finished(),
            "response should be paused by client backpressure"
        );
        fs::write(&path, vec![99; expected.len()]).unwrap();
        let replacement = temp.path().join("replacement");
        fs::write(&replacement, b"new source").unwrap();
        fs::rename(replacement, &path).unwrap();
        let mut actual = Vec::new();
        client.read_to_end(&mut actual).unwrap();
        assert_eq!(actual, expected);
        assert!(worker.join().unwrap());
        assert_eq!(viewer.previews.used(), actual.len() as u64);
    }
}
