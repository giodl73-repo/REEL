#![cfg(any(target_os = "macos", target_os = "linux"))]
mod support;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn fixture() -> (tempfile::TempDir, PathBuf, Value) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("sample");
    let board = support::create(&root);
    (temp, root, board)
}
struct Host {
    child: Child,
    stdout: BufReader<std::process::ChildStdout>,
    authority: String,
    token: String,
    start: Value,
}
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Host {
    fn start(root: &Path, idle: u64, max: u64) -> Self {
        let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
        let mut child = Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
            .arg("serve-snapshot")
            .arg(root.join("board.json"))
            .arg(pin)
            .args([
                "--idle-seconds",
                &idle.to_string(),
                "--max-seconds",
                &max.to_string(),
            ])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        let start: Value = serde_json::from_str(&line).unwrap();
        let (authority, path) = start["url"]
            .as_str()
            .unwrap()
            .strip_prefix("http://")
            .unwrap()
            .split_once('/')
            .unwrap();
        Self {
            authority: authority.into(),
            token: path.split('/').next().unwrap().into(),
            child,
            stdout,
            start,
        }
    }
    fn request(&self, path: &str, method: &str, headers: &str) -> Vec<u8> {
        self.raw(&format!(
            "{method} /{}/{path} HTTP/1.1\r\nHost: {}\r\n{headers}\r\n",
            self.token, self.authority
        ))
    }
    fn raw(&self, request: &str) -> Vec<u8> {
        let mut socket = TcpStream::connect(&self.authority).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        socket.write_all(request.as_bytes()).unwrap();
        // Consume the framed response rather than waiting for EOF: a saturated
        // listener may close with an unread request after sending its 503.
        let mut reader = BufReader::new(socket);
        let mut result = Vec::new();
        while !result.ends_with(b"\r\n\r\n") {
            assert!(reader.read_until(b'\n', &mut result).unwrap() > 0);
        }
        let header = String::from_utf8_lossy(&result);
        let bytes: usize = if request.starts_with("HEAD ") || header.starts_with("HTTP/1.1 304 ") {
            0
        } else {
            header
                .lines()
                .find_map(|line| line.strip_prefix("Content-Length: "))
                .unwrap()
                .parse()
                .unwrap()
        };
        let start = result.len();
        result.resize(start + bytes, 0);
        reader.read_exact(&mut result[start..]).unwrap();
        result
    }
    fn finish(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(Instant::now() < deadline, "host did not stop on deadline");
            thread::sleep(Duration::from_millis(10));
        }
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let stopped: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(stopped["jobs_cancelled"], false);
        assert_eq!(stopped["claims_released"], false);
        assert_eq!(stopped["scratch_retired"], false);
        assert!(TcpStream::connect(&self.authority).is_err());
    }
}
fn body(response: &[u8], status: u16) -> &[u8] {
    assert!(
        response.starts_with(format!("HTTP/1.1 {status}").as_bytes()),
        "{}",
        String::from_utf8_lossy(response)
    );
    let end = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    &response[end + 4..]
}

#[test]
fn snapshot_conditional_metadata_is_body_free_and_remains_scoped() {
    let (_temp, root, _board) = fixture();
    let host = Host::start(&root, 4, 5);
    let original = host.request("state.json", "GET", "");
    let data = body(&original, 200);
    let tag = format!("\"{}\"", reel_workflow::digest(data));
    assert!(String::from_utf8_lossy(&original).contains(&format!("ETag: {tag}\r\n")));
    for method in ["GET", "HEAD"] {
        let response = host.request("state.json", method, &format!("If-None-Match: {tag}\r\n"));
        assert!(body(&response, 304).is_empty());
        let header = String::from_utf8_lossy(&response);
        assert!(header.contains(&format!("Content-Length: {}\r\n", data.len())));
        assert!(header.contains("Cache-Control: no-store\r\n"));
    }
    assert_eq!(
        body(
            &host.request("state.json", "GET", "If-None-Match: \"wrong\"\r\n"),
            200
        ),
        data
    );
    assert!(
        body(
            &host.request(
                "state.json",
                "GET",
                &format!("If-None-Match: W/{tag}\r\nRange: bytes=0-9\r\n")
            ),
            304
        )
        .is_empty()
    );
    body(
        &host.request(
            "state.json",
            "GET",
            "If-None-Match: *\r\nOrigin: https://outside.invalid\r\n",
        ),
        403,
    );
    body(
        &host.raw(&format!(
            "GET /wrong/state.json HTTP/1.1\r\nHost: {}\r\nIf-None-Match: *\r\n\r\n",
            host.authority
        )),
        404,
    );
    assert!(
        body(
            &host.request("board.js", "GET", "If-None-Match: *\r\n"),
            200
        )
        .starts_with(b"import")
    );
    support::advance(&root, false);
    assert!(
        body(
            &host.request("state.json", "GET", &format!("If-None-Match: {tag}\r\n")),
            304
        )
        .is_empty()
    );
}

#[test]
fn snapshot_http_verifies_real_previews_and_freezes_independent_bilingual_metadata() {
    let (_temp, root, mut board) = fixture();
    support::picture(&root.join("candidate.png"), 2);
    let candidate = support::asset(
        &root.join("candidate.png"),
        "picture/c002/candidate",
        "image/png",
    );
    board["media"]["declared-candidate"] =
        json!({"artifact":candidate,"path":root.join("candidate.png"),"subject":null});
    board["units"][1]["versions"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":"v2", "label":"v2 candidate", "asset":candidate, "designation":"candidate",
            "language":null, "preview":"declared-candidate", "approval_reference":null
        }));
    board["tasks"]["redraw-c002"]["journal"] = json!(root.join("never-open-this-missing-journal"));
    let raw = serde_json::to_vec(&board).unwrap();
    fs::write(root.join("board.json"), &raw).unwrap();
    let png = fs::read(root.join("cel-1.png")).unwrap();
    // Missing previews and journals must not prevent metadata-only startup.
    fs::rename(root.join("cel-1.png"), root.join("held.png")).unwrap();
    let mut host = Host::start(&root, 4, 5);
    assert_eq!(host.start["media_opened_at_startup"], 0);
    assert_eq!(host.start["preview_payload_bytes"], 0);
    assert_eq!(
        host.start["preview_payload_budget_bytes"],
        256 * 1024 * 1024
    );
    assert_eq!(host.start["journal_observations"], false);
    fs::rename(root.join("held.png"), root.join("cel-1.png")).unwrap();
    let response = host.request("state.json", "GET", "");
    let state: Value = serde_json::from_slice(body(&response, 200)).unwrap();
    assert_eq!(state["observation_mode"], "snapshot");
    assert_eq!(state["tasks"]["redraw-c002"]["state"], "not-observed");
    assert_eq!(state["cue_candidates"], json!([]));
    assert_eq!(state["native_custody_verified"], false);
    assert!(state.get("media").is_none());
    assert!(!String::from_utf8_lossy(&response).contains(root.to_str().unwrap()));
    assert!(!String::from_utf8_lossy(&response).contains("ticket_sha256"));
    assert_eq!(state["cues"][0]["samples"], 144000);
    assert_eq!(state["cues"][1]["samples"], 192000);
    assert_eq!(state["cues"][0]["markers"][1]["sample"], 72000);
    assert_eq!(state["cues"][1]["markers"][1]["sample"], 96000);
    assert_eq!(
        state["units"][0]["versions"][0]["designation"],
        "historical"
    );
    assert_eq!(state["units"][0]["versions"][1]["designation"], "selected");
    assert_eq!(state["units"][1]["versions"][1]["designation"], "candidate");
    assert_eq!(
        state["units"][1]["versions"][0]["asset"],
        board["units"][1]["versions"][0]["asset"]
    );
    for (key, file) in [
        ("cel1", "cel-1.png"),
        ("es", "es.wav"),
        ("en", "en.wav"),
        ("declared-candidate", "candidate.png"),
    ] {
        assert_eq!(
            body(&host.request(&format!("media/{key}"), "GET", ""), 200),
            fs::read(root.join(file)).unwrap()
        );
    }
    assert_eq!(
        body(
            &host.request("media/cel1", "GET", "Range: bytes=0-7\r\n"),
            206
        ),
        &png[..8]
    );
    assert_eq!(
        body(
            &host.request("media/cel1", "GET", "Range: bytes=-8\r\n"),
            206
        ),
        &png[png.len() - 8..]
    );
    assert_eq!(
        body(
            &host.request("media/cel1", "GET", "Range: bytes=8-\r\n"),
            206
        ),
        &png[8..]
    );
    assert!(body(&host.request("media/cel1", "HEAD", ""), 200).is_empty());
    body(
        &host.request("media/cel1", "GET", "Range: bytes=99999999-\r\n"),
        416,
    );
    fs::write(root.join("cel-1.png"), b"new file after snapshot").unwrap();
    assert_eq!(body(&host.request("media/cel1", "GET", ""), 200), png);
    fs::write(root.join("cel-2.png"), b"wrong uncached bytes").unwrap();
    assert!(body(&host.request("media/cel2", "GET", ""), 409).is_empty());
    fs::write(root.join("board.json"), b"changed board after startup").unwrap();
    assert_eq!(host.request("state.json", "GET", ""), response);
    for module in [
        "board-references.mjs",
        "board-handoff.mjs",
        "folio-review-handoff.mjs",
        "board-index.mjs",
        "board-cues.mjs",
        "board-auditions.mjs",
        "board-markers.mjs",
        "board-attention.mjs",
        "board-review.mjs",
        "board-observer.mjs",
    ] {
        let response = host.request(module, "GET", "");
        assert!(response.starts_with(b"HTTP/1.1 200"));
        assert!(
            response
                .windows(b"application/javascript".len())
                .any(|part| part == b"application/javascript")
        );
        assert!(
            host.raw(&format!(
                "GET /wrong/{module} HTTP/1.1\r\nHost: {}\r\n\r\n",
                host.authority
            ))
            .starts_with(b"HTTP/1.1 404")
        );
    }
    let js = host.request("board.js", "GET", "");
    let capabilities = host.request("reader-capabilities.json", "GET", "");
    let actual: Value = serde_json::from_slice(body(&capabilities, 200)).unwrap();
    let expected: Value =
        serde_json::from_str(include_str!("../src/reader-capabilities.json")).unwrap();
    assert_eq!(actual, expected);
    assert!(
        String::from_utf8_lossy(body(&js, 200)).contains("Snapshot view. Reopen to load changes.")
    );
    assert!(!root.join("never-open-this-missing-journal").exists());
    host.finish();
}

#[test]
fn snapshot_transport_refuses_hostile_requests_and_recovers_after_concurrency_pressure() {
    let (_temp, root, _) = fixture();
    let host = Host::start(&root, 10, 15);
    body(
        &host.raw(&format!(
            "GET /wrong/state.json HTTP/1.1\r\nHost: {}\r\n\r\n",
            host.authority
        )),
        404,
    );
    body(
        &host.raw(&format!(
            "GET /{}/state.json HTTP/1.1\r\nHost: outside.invalid\r\n\r\n",
            host.token
        )),
        403,
    );
    body(
        &host.request("state.json", "GET", "Origin: https://outside.invalid\r\n"),
        403,
    );
    body(&host.request("state.json", "POST", ""), 405);
    for key in [
        "../board.json",
        "%2e%2e/board.json",
        "media/unknown",
        "board.json",
        "state.json?x=1",
    ] {
        body(&host.request(key, "GET", ""), 404);
    }
    let held: Vec<_> = (0..16)
        .map(|_| {
            let mut stream = TcpStream::connect(&host.authority).unwrap();
            stream.write_all(b"G").unwrap();
            stream
        })
        .collect();
    body(&host.request("state.json", "GET", ""), 503);
    drop(held);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let response = host.request("state.json", "GET", "");
        if response.starts_with(b"HTTP/1.1 200") {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
    assert!(fs::read(root.join("board.json")).is_ok());
}

#[test]
fn snapshot_host_enforces_pin_options_and_idle_and_maximum_lifetimes() {
    let (_temp, root, _) = fixture();
    for (pin, options, code) in [
        ("0".repeat(64), vec![], "board-profile-pin"),
        (
            reel_workflow::digest(&fs::read(root.join("board.json")).unwrap()),
            vec!["--max-seconds", "0"],
            "board-host-deadlines",
        ),
        (
            reel_workflow::digest(&fs::read(root.join("board.json")).unwrap()),
            vec!["--unknown"],
            "board-options",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
            .arg("serve-snapshot")
            .arg(root.join("board.json"))
            .arg(pin)
            .args(options)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let e: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(e["error"]["code"], code);
    }
    let mut idle = Host::start(&root, 1, 10);
    idle.finish();
    let mut max = Host::start(&root, 30, 2);
    max.finish();
    let capabilities = Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
        .arg("capabilities")
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&capabilities.stdout).unwrap();
    assert_eq!(value["snapshot_preview_hosting"], true);
    assert_eq!(value["journal_observations"], false);
    assert_eq!(value["native_custody_verification"], false);
}
