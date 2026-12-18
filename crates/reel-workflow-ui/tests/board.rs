mod support;
use serde_json::{Value, json};
#[cfg(windows)]
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};
fn board() -> (tempfile::TempDir, std::path::PathBuf, Value) {
    let temp = tempfile::tempdir().unwrap();
    // macOS temporary roots can include /var or /tmp aliases. Resolve our
    // owned fixture parent before the journal checks its ordinary ancestors.
    #[cfg(unix)]
    let root = temp.path().canonicalize().unwrap().join("sample");
    #[cfg(not(unix))]
    let root = temp.path().join("sample");
    let value = support::create(&root);
    (temp, root, value)
}
#[test]
fn inspect_reports_declarations_without_opening_media_or_journals() {
    let (_temp, root, mut value) = board();
    for media in value["media"].as_object_mut().unwrap().values_mut() {
        media["path"] = json!(root.join("absent-preview"));
    }
    for watch in value["tasks"].as_object_mut().unwrap().values_mut() {
        watch["journal"] = json!(root.join("absent-journal"));
    }
    value["units"][0]["versions"][0]["preview"] = Value::Null;
    value["cues"][0]["preview"] = Value::Null;
    let raw = serde_json::to_vec(&value).unwrap();
    let path = root.join("inspect.json");
    std::fs::write(&path, &raw).unwrap();
    let run = |pin: &str| {
        std::process::Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
            .arg("inspect")
            .arg(&path)
            .arg(pin)
            .output()
            .unwrap()
    };
    let output = run(&reel_workflow::digest(&raw));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["project"], value["project"]);
    assert_eq!(report["units"], value["units"].as_array().unwrap().len());
    assert_eq!(report["cues"], value["cues"].as_array().unwrap().len());
    assert!(report["versions_without_preview"].as_u64().unwrap() >= 1);
    assert!(report["cues_without_preview"].as_u64().unwrap() >= 1);
    assert_eq!(report["preview_bytes_read"], false);
    assert_eq!(report["journals_read"], false);
    assert_eq!(report["journal_observations_supported"], cfg!(windows));
    assert!(report.get("media").is_none());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("absent-"));
    let wrong = run(&"a".repeat(64));
    assert!(!wrong.status.success());
    assert_eq!(std::fs::read(path).unwrap(), raw);
}

#[test]
fn portable_cli_checks_exact_metadata_without_opening_previews_or_journals() {
    let (_temp, root, mut value) = board();
    for (name, media) in value["media"].as_object_mut().unwrap() {
        media["path"] = json!(root.join(format!("missing-{name}")));
    }
    for watch in value["tasks"].as_object_mut().unwrap().values_mut() {
        watch["journal"] = json!(root.join("unavailable-journal"));
    }
    let raw = serde_json::to_vec(&value).unwrap();
    let path = root.join("metadata-only.json");
    std::fs::write(&path, &raw).unwrap();
    let cli = |pin: &str| {
        std::process::Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
            .arg("check")
            .arg(&path)
            .arg(pin)
            .output()
            .unwrap()
    };
    let output = cli(&reel_workflow::digest(&raw));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["metadata_checked"], true);
    assert_eq!(result["preview_bytes_read"], false);
    let wrong = cli(&"a".repeat(64));
    assert!(!wrong.status.success());
    let result: Value = serde_json::from_slice(&wrong.stderr).unwrap();
    assert_eq!(result["error"]["code"], "board-profile-pin");
    assert_eq!(std::fs::read(path).unwrap(), raw);
}

#[test]
fn reader_capabilities_are_data_only_and_match_the_browser_contract() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let embedded: Value =
        serde_json::from_str(include_str!("../src/reader-capabilities.json")).unwrap();
    assert_eq!(report["reader_capabilities"], embedded);
    assert_eq!(embedded["reader"], "reel");
    assert_eq!(embedded["production"], false);
    assert_eq!(embedded["max_handoff_bytes"], 65536);
    assert_eq!(report["job_execution"], false);
    assert_eq!(report["selection"], false);
}

#[test]
fn portable_boards_have_no_paths_or_live_journals_and_keep_exact_metadata_checks() {
    let (_temp, root, mut value) = board();
    value["schema"] = "reel.workflow-board.v2".into();
    value["tasks"] = json!({});
    for unit in value["units"].as_array_mut().unwrap() {
        unit["task"] = Value::Null;
    }
    for media in value["media"].as_object_mut().unwrap().values_mut() {
        media.as_object_mut().unwrap().remove("path");
    }
    let raw = serde_json::to_vec(&value).unwrap();
    let path = root.join("portable.json");
    std::fs::write(&path, &raw).unwrap();
    let pin = reel_workflow::digest(&raw);
    let loaded = reel_workflow_ui::control::check(&path, &pin).unwrap();
    assert!(
        loaded
            .media
            .values()
            .all(|media| media.path.as_os_str().is_empty())
    );
    let mut with_path = value.clone();
    with_path["media"]["cel1"]["path"] = json!(root.join("cel-1.png"));
    assert!(
        serde_json::from_value::<reel_workflow_ui::Board>(with_path)
            .unwrap()
            .check()
            .is_err()
    );
    let mut live = value.clone();
    live["tasks"] = json!({"live": {"journal": root, "ticket_sha256": "a".repeat(64), "task_key": "task", "attempt_id": "attempt", "outputs": {}}});
    assert!(
        serde_json::from_value::<reel_workflow_ui::Board>(live)
            .unwrap()
            .check()
            .is_err()
    );
    value["schema"] = "reel.workflow-board.v1".into();
    assert!(
        serde_json::from_value::<reel_workflow_ui::Board>(value)
            .unwrap()
            .check()
            .is_err()
    );
    assert_eq!(std::fs::read(path).unwrap(), raw);
}

#[test]
fn preview_binding_option_requires_one_complete_explicit_binding() {
    use reel_workflow_ui::preview_bindings::split_options;
    let args = [
        "--open",
        "--preview-bindings",
        "bindings.json",
        "digest",
        "--max-seconds",
        "10",
    ]
    .map(str::to_string);
    let (other, binding) = split_options(&args).unwrap();
    assert_eq!(other, ["--open", "--max-seconds", "10"]);
    assert_eq!(binding.unwrap().sha256, "digest");
    for args in [
        vec!["--preview-bindings"],
        vec!["--preview-bindings", "file"],
        vec![
            "--preview-bindings",
            "file",
            "pin",
            "--preview-bindings",
            "other",
            "pin",
        ],
    ] {
        assert!(split_options(&args.into_iter().map(str::to_string).collect::<Vec<_>>()).is_err());
    }
}

#[cfg(windows)]
#[test]
fn identical_portable_board_uses_two_local_roots_without_changing_refs_or_exposing_paths() {
    let (_temp, root, mut value) = board();
    let other = root.join("other-mount");
    fs::create_dir(&other).unwrap();
    value["schema"] = "reel.workflow-board.v2".into();
    value["tasks"] = json!({});
    for unit in value["units"].as_array_mut().unwrap() {
        unit["task"] = Value::Null;
    }
    let mut first = serde_json::Map::new();
    let mut second = serde_json::Map::new();
    for (key, media) in value["media"].as_object_mut().unwrap() {
        let path = std::path::PathBuf::from(media["path"].as_str().unwrap());
        let target = other.join(path.file_name().unwrap());
        fs::copy(&path, &target).unwrap();
        first.insert(key.clone(), json!(path));
        second.insert(key.clone(), json!(target));
        media.as_object_mut().unwrap().remove("path");
    }
    let raw = serde_json::to_vec(&value).unwrap();
    let pin = reel_workflow::digest(&raw);
    fs::write(root.join("board.json"), &raw).unwrap();
    fs::write(other.join("board.json"), &raw).unwrap();
    let mut views = Vec::new();
    for (mount, paths) in [(&root, first), (&other, second)] {
        let binding = serde_json::to_vec(
            &json!({"schema":"reel.workflow-preview-bindings.v1", "board_pin":pin, "paths":paths}),
        )
        .unwrap();
        let path = mount.join("bindings.json");
        fs::write(&path, &binding).unwrap();
        let binding_pin = reel_workflow::digest(&binding);
        let (_child, authority, token) = host_options(
            mount,
            &pin,
            &["--preview-bindings", path.to_str().unwrap(), &binding_pin],
        );
        let response = get(&authority, &format!("/{token}/state.json"), "GET", "");
        let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let view: Value = serde_json::from_slice(&response[split + 4..]).unwrap();
        assert_eq!(view["board_pin"], pin);
        assert_eq!(view["schema"], "reel.workflow-board.v2");
        assert!(!String::from_utf8_lossy(&response).contains(mount.to_str().unwrap()));
        assert!(
            fs::write(&path, b"changed binding").is_err(),
            "binding lease must survive through viewer lifetime"
        );
        let picture = get(&authority, &format!("/{token}/media/cel1"), "GET", "");
        assert!(picture.starts_with(b"HTTP/1.1 200"));
        assert!(picture.ends_with(&fs::read(mount.join("cel-1.png")).unwrap()));
        views.push(view);
        assert_eq!(fs::read(mount.join("board.json")).unwrap(), raw);
    }
    assert_eq!(views[0], views[1]);
}

#[cfg(windows)]
#[test]
fn missing_foreign_partial_changed_and_relative_bindings_refuse_before_hosting() {
    let (_temp, root, mut value) = board();
    value["schema"] = "reel.workflow-board.v2".into();
    value["tasks"] = json!({});
    for unit in value["units"].as_array_mut().unwrap() {
        unit["task"] = Value::Null;
    }
    let mut paths = serde_json::Map::new();
    for (key, media) in value["media"].as_object_mut().unwrap() {
        paths.insert(key.clone(), media["path"].clone());
        media.as_object_mut().unwrap().remove("path");
    }
    let raw = serde_json::to_vec(&value).unwrap();
    let pin = reel_workflow::digest(&raw);
    fs::write(root.join("board.json"), raw).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
        .args([
            "serve",
            root.join("board.json").to_str().unwrap(),
            &pin,
            "--max-seconds",
            "1",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("board-preview-bindings-required"));
    let base =
        json!({"schema":"reel.workflow-preview-bindings.v1", "board_pin":pin, "paths":paths});
    for kind in ["foreign", "partial", "extra", "relative", "changed"] {
        let mut binding = base.clone();
        match kind {
            "foreign" => binding["board_pin"] = "f".repeat(64).into(),
            "partial" => {
                binding["paths"].as_object_mut().unwrap().remove("cel1");
            }
            "extra" => binding["paths"]["foreign"] = json!(root.join("not-admitted")),
            "relative" => binding["paths"]["cel1"] = "cel-1.png".into(),
            _ => {}
        }
        let raw = serde_json::to_vec(&binding).unwrap();
        let path = root.join("bindings.json");
        fs::write(&path, &raw).unwrap();
        let binding_pin = if kind == "changed" {
            "f".repeat(64)
        } else {
            reel_workflow::digest(&raw)
        };
        assert!(
            reel_workflow_ui::host::load(&root.join("board.json"), &pin)
                .unwrap()
                .with_preview_bindings(&path, &binding_pin)
                .is_err(),
            "{kind}"
        );
    }
}

#[test]
fn portable_control_refuses_oversized_and_invalid_metadata() {
    let (_temp, root, mut value) = board();
    let path = root.join("oversized.json");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(reel_workflow_ui::MAX_CONTROL_BYTES + 1)
        .unwrap();
    assert_eq!(
        reel_workflow_ui::control::check(&path, &"a".repeat(64))
            .unwrap_err()
            .code,
        "board-file-bytes"
    );
    value["schema"] = json!("unsupported");
    let raw = serde_json::to_vec(&value).unwrap();
    std::fs::write(&path, &raw).unwrap();
    assert_eq!(
        reel_workflow_ui::control::check(&path, &reel_workflow::digest(&raw))
            .unwrap_err()
            .code,
        "board-shape"
    );
    assert!(reel_workflow_ui::control::check(&root, &"a".repeat(64)).is_err());
}

#[cfg(unix)]
#[test]
fn portable_control_refuses_symbolic_links() {
    let (_temp, root, _value) = board();
    let path = root.join("board.json");
    let pin = reel_workflow::digest(&std::fs::read(&path).unwrap());
    let alias = root.join("alias.json");
    std::os::unix::fs::symlink(path, &alias).unwrap();
    assert_eq!(
        reel_workflow_ui::control::check(&alias, &pin)
            .unwrap_err()
            .code,
        "board-ordinary-file"
    );
}
#[test]
fn clock_identity_and_candidate_target_are_checked_before_media_reads() {
    let (_temp, _root, value) = board();
    let parsed: reel_workflow_ui::Board = serde_json::from_value(value.clone()).unwrap();
    parsed.check().unwrap();
    for changed in [
        {
            let mut v = value.clone();
            v["units"][1]["spans"][1]["start_sample"] = json!(72000);
            v
        },
        {
            let mut v = value.clone();
            v["tasks"]["redraw-c002"]["outputs"]["picture.png"]["unit_id"] = json!("event-1");
            v
        },
        {
            let mut v = value.clone();
            v["cues"][1]["preview"] = json!("es");
            v
        },
        {
            let mut v = value.clone();
            v["media"]["cel1"]["path"] = json!("relative.png");
            v
        },
    ] {
        assert!(
            serde_json::from_value::<reel_workflow_ui::Board>(changed)
                .unwrap()
                .check()
                .is_err()
        );
    }
}
#[test]
fn scene_review_clocks_can_differ_by_language_and_require_consistent_rates() {
    let (_temp, _root, mut value) = board();
    value["units"][0]["review_spans"] = json!([
        {"language":"es","sample_rate":44100,"start_sample":0,"end_sample":44100},
        {"language":"en","sample_rate":48000,"start_sample":0,"end_sample":72000}
    ]);
    let parsed: reel_workflow_ui::Board = serde_json::from_value(value.clone()).unwrap();
    parsed.check().unwrap();
    value["units"][1]["review_spans"] = json!([
        {"language":"es","sample_rate":48000,"start_sample":48000,"end_sample":96000}
    ]);
    let parsed: reel_workflow_ui::Board = serde_json::from_value(value).unwrap();
    assert_eq!(parsed.check().unwrap_err().code, "board-review-span-clock");
}

#[cfg(windows)]
#[test]
fn observed_candidate_is_live_but_selection_and_source_profile_remain_exact() {
    let (_temp, root, value) = board();
    let raw = fs::read(root.join("board.json")).unwrap();
    let pin = reel_workflow::digest(&raw);
    let viewer = reel_workflow_ui::host::Viewer::new(
        reel_workflow_ui::host::load(&root.join("board.json"), &pin).unwrap(),
    );
    let initial: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(initial["tasks"]["redraw-c002"]["state"], "waiting");
    assert!(initial.get("media").is_none());
    assert!(
        !String::from_utf8(viewer.view().unwrap())
            .unwrap()
            .contains(root.to_str().unwrap())
    );
    support::advance(&root, false);
    std::thread::sleep(Duration::from_millis(800));
    let pending: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(pending["tasks"]["redraw-c002"]["state"], "publishing");
    assert_eq!(pending["units"][1]["versions"].as_array().unwrap().len(), 2);
    assert_eq!(
        pending["units"][1]["versions"][0]["asset"],
        value["units"][1]["versions"][0]["asset"]
    );
    assert_eq!(
        pending["units"][1]["versions"][0]["designation"],
        "selected"
    );
    assert_eq!(
        pending["units"][1]["versions"][1]["designation"],
        "candidate"
    );
    support::advance(&root, true);
    std::thread::sleep(Duration::from_millis(800));
    let retained: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(
        retained["tasks"]["redraw-c002"]["state"],
        "retained-recorded"
    );
    assert_eq!(
        retained["tasks"]["redraw-c002"]["native_custody_verified"],
        false
    );
    assert_eq!(fs::read(root.join("board.json")).unwrap(), raw);
}
#[cfg(windows)]
#[test]
fn many_candidates_resolve_exact_units_independently_of_display_ids_and_order() {
    let (_temp, root, mut declared) = board();
    let template = declared["units"][1].clone();
    declared["units"] = json!(
        (0..2048)
            .map(|index| {
                let mut unit = template.clone();
                unit["id"] = json!(format!("item-{index}"));
                unit.as_object_mut().unwrap().remove("task");
                unit
            })
            .collect::<Vec<_>>()
    );
    support::save(&root, "board.json", &declared);
    support::candidate_load(&root);
    let mut declared: Value =
        serde_json::from_slice(&fs::read(root.join("board.json")).unwrap()).unwrap();
    for reverse in [false, true] {
        if reverse {
            declared["units"].as_array_mut().unwrap().reverse();
        }
        support::save(&root, "board.json", &declared);
        let raw = fs::read(root.join("board.json")).unwrap();
        let pin = reel_workflow::digest(&raw);
        let viewer = reel_workflow_ui::host::Viewer::new(
            reel_workflow_ui::host::load(&root.join("board.json"), &pin).unwrap(),
        );
        let view: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
        let mut candidates = 0;
        for (unit, source) in view["units"]
            .as_array()
            .unwrap()
            .iter()
            .zip(declared["units"].as_array().unwrap())
        {
            assert_eq!(unit["id"], source["id"]);
            assert_eq!(unit["versions"][0]["asset"], source["versions"][0]["asset"]);
            assert_eq!(unit["versions"][0]["designation"], "selected");
            let versions = unit["versions"].as_array().unwrap();
            if let Some(task) = source["task"].as_str() {
                assert_eq!(versions.len(), 33);
                for version in &versions[1..] {
                    assert_eq!(version["task"], task);
                    assert_eq!(version["designation"], "candidate");
                    assert!(
                        version["asset"]["logical_id"]
                            .as_str()
                            .unwrap()
                            .starts_with(&format!("synthetic/{task}/"))
                    );
                    assert!(
                        version["preview"]
                            .as_str()
                            .unwrap()
                            .starts_with("media/candidates/")
                    );
                    candidates += 1;
                }
            } else {
                assert_eq!(versions.len(), 1);
            }
        }
        assert_eq!(candidates, 1024);
        assert_eq!(view["tasks"].as_object().unwrap().len(), 32);
        assert_eq!(fs::read(root.join("board.json")).unwrap(), raw);
    }
}
#[cfg(windows)]
struct Running(Child);
#[cfg(windows)]
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[cfg(windows)]
fn host(root: &Path, pin: &str) -> (Running, String, String) {
    host_options(root, pin, &[])
}
#[cfg(windows)]
fn host_options(root: &Path, pin: &str, options: &[&str]) -> (Running, String, String) {
    let child = Command::new(env!("CARGO_BIN_EXE_reel-workflow-ui"))
        .arg("serve")
        .arg(root.join("board.json"))
        .arg(pin)
        .args(["--max-seconds", "30"])
        .args(options)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut running = Running(child);
    let mut line = String::new();
    BufReader::new(running.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let start: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(start["media_opened_at_startup"], 0);
    let (authority, path) = start["url"]
        .as_str()
        .unwrap()
        .strip_prefix("http://")
        .unwrap()
        .split_once('/')
        .unwrap();
    (
        running,
        authority.into(),
        path.split('/').next().unwrap().into(),
    )
}
#[cfg(windows)]
fn get(host: &str, path: &str, method: &str, headers: &str) -> Vec<u8> {
    let mut socket = TcpStream::connect(host).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(
        socket,
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n"
    )
    .unwrap();
    let mut raw = Vec::new();
    socket.read_to_end(&mut raw).unwrap();
    raw
}
#[cfg(windows)]
#[test]
fn live_candidate_preview_cannot_alias_an_authored_media_key() {
    let (_temp, root, mut value) = board();
    let selected = value["media"]
        .as_object_mut()
        .unwrap()
        .remove("cel2")
        .unwrap();
    value["media"]["candidate-0-0"] = selected;
    value["units"][1]["versions"][0]["preview"] = "candidate-0-0".into();
    let raw = serde_json::to_vec(&value).unwrap();
    fs::write(root.join("board.json"), &raw).unwrap();
    let (_child, authority, token) = host(&root, &reel_workflow::digest(&raw));
    let route = |name: &str| format!("/{token}/{name}");
    support::advance(&root, false);

    fn body(response: &[u8]) -> &[u8] {
        assert!(response.starts_with(b"HTTP/1.1 200"));
        let index = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        &response[index + 4..]
    }

    let raw = get(&authority, &route("state.json"), "GET", "");
    let view: Value = serde_json::from_slice(body(&raw)).unwrap();
    let versions = &view["units"][1]["versions"];
    let selected_path = versions[0]["preview"].as_str().unwrap();
    let candidate_path = versions[1]["preview"].as_str().unwrap();
    assert_ne!(selected_path, candidate_path);
    assert_eq!(
        body(&get(&authority, &route(selected_path), "GET", "")),
        fs::read(root.join("cel-2.png")).unwrap()
    );
    assert_eq!(
        body(&get(&authority, &route(candidate_path), "GET", "")),
        fs::read(root.join("candidate.png")).unwrap()
    );
}

#[cfg(windows)]
#[test]
fn live_returned_recording_is_bound_to_one_cue_language_and_preserves_the_selected_take() {
    use reel_workflow::{Mode, Plan, Provenance, ReturnedResult, handoff::Journal};
    use std::collections::BTreeMap;

    let (_temp, root, mut board) = board();
    let old = Journal::open(&root.join("journal")).unwrap();
    let plan: Plan = serde_json::from_value(json!({
        "schema": reel_workflow::PLAN_SCHEMA, "project": board["project"],
        "source_commit": board["source_commit"],
        "tasks": [{ "id": "record-opening-es", "operation": "speech-candidate", "language": "es",
            "prompt": "Synthetic cue audition.", "inputs": [], "depends_on": [],
            "outputs": {"voice.wav": {"media_type": "audio/wav", "max_bytes": 500000, "required": true}} }]
    })).unwrap();
    let mut ticket = old.ticket().clone();
    ticket.packet =
        reel_workflow::make_packet(&plan, "record-opening-es", BTreeMap::new()).unwrap();
    let path = root.join("new-take.wav");
    support::tone(&path, 2, 220.0);
    let take = support::asset(&path, "recording/cue/es/candidate", "audio/wav");
    let mut journal = Journal::create(
        &root.join("cue-journal"),
        ticket.clone(),
        &mut support::Synthetic { pending: false },
    )
    .unwrap();
    journal
        .import(
            ReturnedResult {
                schema: reel_workflow::RESULT_SCHEMA.into(),
                task_id: ticket.packet.task.id.clone(),
                task_key: ticket.packet.task_key.clone(),
                attempt_id: ticket.attempt_id.clone(),
                artifacts: BTreeMap::from([("voice.wav".into(), take.clone())]),
                provenance: Provenance {
                    mode: Mode::Direct,
                    provider: Some("synthetic".into()),
                    model: Some("fixture-v1".into()),
                    executable: None,
                },
                worker_receipt: None,
            },
            &mut support::Synthetic { pending: false },
        )
        .unwrap();
    board["tasks"]["record-opening-es"] = json!({
        "journal": root.join("cue-journal"), "ticket_sha256": reel_workflow::canonical_digest(&ticket).unwrap(),
        "task_key": ticket.packet.task_key, "attempt_id": ticket.attempt_id,
        "outputs": {
            "voice.wav": { "cue": {"id": "cue-1", "language": "es"}, "path": path, "label": "New recording" }
        }
    });
    let mut wrong_language = board["tasks"]["record-opening-es"].clone();
    wrong_language["outputs"]["voice.wav"]["cue"]["language"] = "en".into();
    board["tasks"]["incorrect-english-watch"] = wrong_language;
    let raw = serde_json::to_vec(&board).unwrap();
    fs::write(root.join("board.json"), &raw).unwrap();
    let (_child, authority, token) = host(&root, &reel_workflow::digest(&raw));
    let status = get(&authority, &format!("/{token}/state.json"), "GET", "");
    assert!(status.starts_with(b"HTTP/1.1 200"));
    let header = status.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let view: Value = serde_json::from_slice(&status[header + 4..]).unwrap();
    assert_eq!(view["cue_candidates"].as_array().unwrap().len(), 1);
    let candidate = &view["cue_candidates"][0];
    assert_eq!(candidate["cue"], json!({"id": "cue-1", "language": "es"}));
    assert_eq!(candidate["asset"], serde_json::to_value(take).unwrap());
    let route = format!("/{token}/{}", candidate["preview"].as_str().unwrap());
    let audio = get(&authority, &route, "GET", "");
    assert!(audio.starts_with(b"HTTP/1.1 200"));
    assert!(audio.ends_with(&fs::read(path).unwrap()));
    assert_eq!(
        view["cues"][0]["selected_take"],
        board["cues"][0]["selected_take"]
    );
    assert_eq!(view["cues"][0]["markers"], board["cues"][0]["markers"]);
    assert_eq!(view["cues"][0]["samples"], board["cues"][0]["samples"]);
}

#[cfg(windows)]
#[test]
fn actual_host_is_lazy_capability_scoped_and_range_reads_verified_bytes() {
    let (_temp, root, _value) = board();
    let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
    let (_child, authority, token) = host(&root, &pin);
    let route = |name: &str| format!("/{token}/{name}");
    assert!(get(&authority, &route("state.json"), "GET", "").starts_with(b"HTTP/1.1 200"));
    assert!(get(&authority, &route("state.json"), "POST", "").starts_with(b"HTTP/1.1 405"));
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
        let response = get(&authority, &route(module), "GET", "");
        assert!(response.starts_with(b"HTTP/1.1 200"));
        assert!(
            response
                .windows(b"application/javascript".len())
                .any(|part| part == b"application/javascript")
        );
        assert!(
            get(&authority, &format!("/wrong/{module}"), "GET", "").starts_with(b"HTTP/1.1 404")
        );
    }

    let capabilities = get(&authority, &route("reader-capabilities.json"), "GET", "");
    assert!(capabilities.starts_with(b"HTTP/1.1 200"));
    let capabilities = String::from_utf8(capabilities).unwrap();
    assert!(capabilities.contains("application/json"));
    assert!(capabilities.contains("folio.reader-capabilities.v1"));
    assert!(
        get(&authority, "/wrong/reader-capabilities.json", "GET", "").starts_with(b"HTTP/1.1 404")
    );
    assert!(
        get(
            &authority,
            &route("state.json"),
            "GET",
            "Origin: https://outside.invalid\r\n"
        )
        .starts_with(b"HTTP/1.1 403")
    );
    assert!(get(&authority, &route("../board.json"), "GET", "").starts_with(b"HTTP/1.1 404"));
    let png = fs::read(root.join("cel-1.png")).unwrap();
    let read = get(
        &authority,
        &route("media/cel1"),
        "GET",
        "Range: bytes=0-7\r\n",
    );
    assert!(read.starts_with(b"HTTP/1.1 206"));
    assert!(read.ends_with(&png[..8]));
    assert!(get(&authority, &route("media/cel1"), "HEAD", "").ends_with(b"\r\n\r\n"));
    fs::write(root.join("cel-2.png"), b"wrong bytes").unwrap();
    assert!(get(&authority, &route("media/cel2"), "GET", "").starts_with(b"HTTP/1.1 409"));
    assert!(get(&authority, &route("media/private"), "GET", "").starts_with(b"HTTP/1.1 404"));
}

#[cfg(windows)]
#[test]
fn conditional_observations_preserve_freshness_framing_and_scope() {
    let (_temp, root, board) = board();
    let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
    let (_child, authority, token) = host(&root, &pin);
    let route = format!("/{token}/state.json");
    fn parts(raw: &[u8]) -> (&str, &[u8]) {
        let split = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        (
            std::str::from_utf8(&raw[..split]).unwrap(),
            &raw[split + 4..],
        )
    }
    fn etag(raw: &[u8]) -> &str {
        parts(raw)
            .0
            .lines()
            .find_map(|line| line.strip_prefix("ETag: "))
            .unwrap()
    }
    fn assert_basis(body: &[u8]) {
        let mut value: Value = serde_json::from_slice(body).unwrap();
        let basis = value
            .as_object_mut()
            .unwrap()
            .remove("basis_sha256")
            .unwrap();
        value.as_object_mut().unwrap().remove("revision");
        assert_eq!(
            basis,
            reel_workflow::digest(&serde_json::to_vec(&value).unwrap())
        );
    }
    let original = get(&authority, &route, "GET", "");
    let original_body = parts(&original).1;
    assert_basis(original_body);
    let tag = etag(&original);
    assert_eq!(tag, format!("\"{}\"", reel_workflow::digest(original_body)));
    let conditional = format!("If-None-Match: {tag}\r\n");
    for method in ["GET", "HEAD"] {
        let response = get(&authority, &route, method, &conditional);
        let (headers, body) = parts(&response);
        assert!(headers.starts_with("HTTP/1.1 304 Not Modified"));
        assert!(headers.contains("Cache-Control: no-store"));
        assert!(headers.contains(&format!("Content-Length: {}", original_body.len())));
        assert_eq!(etag(&response), tag);
        assert!(body.is_empty());
    }
    let head = get(&authority, &route, "HEAD", "");
    assert!(head.starts_with(b"HTTP/1.1 200"));
    assert!(parts(&head).1.is_empty());
    let miss = get(&authority, &route, "GET", "If-None-Match: \"other\"\r\n");
    assert_eq!(parts(&miss).1, original_body);
    let weak = get(
        &authority,
        &route,
        "GET",
        &format!("If-None-Match: \"old\", W/{tag}\r\nRange: bytes=0-9\r\n"),
    );
    assert!(weak.starts_with(b"HTTP/1.1 304"));
    assert!(parts(&weak).1.is_empty());
    let partial = get(
        &authority,
        &route,
        "GET",
        "If-None-Match: \"other\"\r\nRange: bytes=0-9\r\n",
    );
    assert!(partial.starts_with(b"HTTP/1.1 206"));
    assert_eq!(parts(&partial).1, &original_body[..10]);
    assert_eq!(etag(&partial), tag);
    assert!(
        get(
            &authority,
            &route,
            "GET",
            "If-None-Match: *\r\nOrigin: https://outside.invalid\r\n"
        )
        .starts_with(b"HTTP/1.1 403")
    );
    assert!(get(&authority, "/wrong/state.json", "GET", &conditional).starts_with(b"HTTP/1.1 404"));
    assert!(
        get(
            &authority,
            &route,
            "GET",
            &format!("{conditional}{conditional}")
        )
        .starts_with(b"HTTP/1.1 400")
    );
    // Conditional metadata must not change media integrity or static resources.
    assert!(
        get(
            &authority,
            &format!("/{token}/board.js"),
            "GET",
            "If-None-Match: *\r\n"
        )
        .starts_with(b"HTTP/1.1 200")
    );
    let media = get(
        &authority,
        &format!("/{token}/media/cel1"),
        "GET",
        "If-None-Match: *\r\n",
    );
    assert_eq!(parts(&media).1, fs::read(root.join("cel-1.png")).unwrap());

    support::advance(&root, false);
    let start = std::time::Instant::now();
    let changed = loop {
        let response = get(&authority, &route, "GET", &conditional);
        if response.starts_with(b"HTTP/1.1 200") {
            break response;
        }
        assert!(response.starts_with(b"HTTP/1.1 304"));
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_ne!(etag(&changed), tag);
    assert_basis(parts(&changed).1);
    let view: Value = serde_json::from_slice(parts(&changed).1).unwrap();
    assert!(
        view["revision"].as_u64().unwrap()
            > serde_json::from_slice::<Value>(original_body).unwrap()["revision"]
                .as_u64()
                .unwrap()
    );
    assert_eq!(view["units"][1]["versions"].as_array().unwrap().len(), 2);
    assert_eq!(
        view["units"][1]["versions"][0]["asset"],
        board["units"][1]["versions"][0]["asset"]
    );
    assert!(
        get(
            &authority,
            &route,
            "GET",
            &format!("If-None-Match: {}\r\n", etag(&changed))
        )
        .starts_with(b"HTTP/1.1 304")
    );
    // Exercise the post-throttle reuse path, rather than only the immediate
    // throttle. Recovery must still be observed with a retained exact result.
    std::thread::sleep(Duration::from_millis(800));
    let unchanged = get(&authority, &route, "GET", "");
    assert_eq!(parts(&unchanged).1, parts(&changed).1);
    fs::write(root.join("journal/extra-a"), b"unexpected").unwrap();
    fs::write(root.join("journal/extra-b"), b"unexpected").unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let recovery = get(
        &authority,
        &route,
        "GET",
        &format!("If-None-Match: {}\r\n", etag(&changed)),
    );
    assert!(recovery.starts_with(b"HTTP/1.1 200"));
    let recovery_view: Value = serde_json::from_slice(parts(&recovery).1).unwrap();
    assert_basis(parts(&recovery).1);
    assert_eq!(
        recovery_view["tasks"]["redraw-c002"]["state"],
        "needs-recovery"
    );
    assert_eq!(recovery_view["units"], view["units"]);
    assert_ne!(etag(&recovery), etag(&changed));
    std::thread::sleep(Duration::from_millis(800));
    assert!(
        get(
            &authority,
            &route,
            "GET",
            &format!("If-None-Match: {}\r\n", etag(&recovery)),
        )
        .starts_with(b"HTTP/1.1 304")
    );
    fs::remove_file(root.join("journal/extra-a")).unwrap();
    fs::remove_file(root.join("journal/extra-b")).unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let restored = get(&authority, &route, "GET", "");
    let restored_view: Value = serde_json::from_slice(parts(&restored).1).unwrap();
    assert_basis(parts(&restored).1);
    assert_eq!(restored_view["tasks"], view["tasks"]);
    assert_eq!(restored_view["units"], view["units"]);
    assert!(
        restored_view["revision"].as_u64().unwrap() > recovery_view["revision"].as_u64().unwrap()
    );
}

#[cfg(windows)]
#[test]
fn opt_in_stage_timings_preserve_exact_bodies_and_expose_real_reuse_work() {
    let (_temp, root, _) = board();
    let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
    fn parts(raw: &[u8]) -> (&str, &[u8]) {
        let split = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        (
            std::str::from_utf8(&raw[..split]).unwrap(),
            &raw[split + 4..],
        )
    }
    fn timing(raw: &[u8]) -> &str {
        parts(raw)
            .0
            .lines()
            .find_map(|line| line.strip_prefix("Server-Timing: "))
            .unwrap()
    }
    fn calls(header: &str, name: &str) -> u64 {
        let metric = header
            .split(", ")
            .find(|metric| metric.starts_with(&format!("{name};")))
            .unwrap();
        let (duration, count) = metric
            .split_once(";dur=")
            .unwrap()
            .1
            .split_once(";desc=\"calls=")
            .unwrap();
        assert!(duration.parse::<f64>().unwrap().is_finite());
        count.trim_end_matches('"').parse().unwrap()
    }
    let (normal, authority, token) = host(&root, &pin);
    let original = get(&authority, &format!("/{token}/state.json"), "GET", "");
    assert!(!parts(&original).0.contains("Server-Timing"));
    drop(normal);
    let (_timed, authority, token) = host_options(&root, &pin, &["--timings"]);
    let route = format!("/{token}/state.json");
    let measured = get(&authority, &route, "GET", "");
    assert_eq!(parts(&original).1, parts(&measured).1);
    let header = timing(&measured);
    assert!(header.contains("desc=\"projected\""));
    for stage in [
        "wait",
        "guards",
        "journal",
        "binding",
        "inputs",
        "projection",
        "encode",
        "commit",
    ] {
        assert_eq!(calls(header, stage), 1, "{stage}");
    }
    assert!(header.contains("watches;desc=\"1\""));
    assert!(header.len() < 1024);
    let etag = parts(&measured)
        .0
        .lines()
        .find_map(|line| line.strip_prefix("ETag: "))
        .unwrap();
    assert!(
        parts(&original)
            .0
            .lines()
            .any(|line| line == format!("ETag: {etag}"))
    );
    let partial = get(&authority, &route, "GET", "Range: bytes=0-9\r\n");
    assert!(partial.starts_with(b"HTTP/1.1 206"));
    assert_eq!(parts(&partial).1, &parts(&measured).1[..10]);
    assert!(!timing(&partial).is_empty());
    let cached = get(
        &authority,
        &route,
        "HEAD",
        &format!("If-None-Match: {etag}\r\n"),
    );
    assert!(cached.starts_with(b"HTTP/1.1 304"));
    assert!(parts(&cached).1.is_empty());
    let header = timing(&cached);
    if header.contains("desc=\"throttled\"") {
        for stage in [
            "guards",
            "journal",
            "binding",
            "inputs",
            "projection",
            "encode",
            "commit",
        ] {
            assert_eq!(calls(header, stage), 0);
        }
    } else {
        // A severely delayed runner may already be outside the 750ms throttle.
        assert!(header.contains("desc=\"reused\""));
    }
    std::thread::sleep(Duration::from_millis(800));
    let reused = get(
        &authority,
        &route,
        "GET",
        &format!("If-None-Match: {etag}\r\n"),
    );
    assert!(reused.starts_with(b"HTTP/1.1 304"));
    let header = timing(&reused);
    assert!(header.contains("desc=\"reused\""));
    for stage in ["guards", "inputs"] {
        assert_eq!(calls(header, stage), 1);
    }
    assert!(header.contains("journal_reuses;desc=\"1\""));
    assert!(header.contains("projection_reuses;desc=\"0\""));
    for stage in ["journal", "binding"] {
        assert_eq!(calls(header, stage), 0);
    }
    for stage in ["projection", "encode", "commit"] {
        assert_eq!(calls(header, stage), 0);
    }
    fs::write(root.join("journal/extra-a"), b"unexpected").unwrap();
    fs::write(root.join("journal/extra-b"), b"unexpected").unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let recovery = get(
        &authority,
        &route,
        "GET",
        &format!("If-None-Match: {etag}\r\n"),
    );
    assert!(recovery.starts_with(b"HTTP/1.1 200"));
    let header = timing(&recovery);
    assert!(header.contains("desc=\"projected\""));
    assert_eq!(calls(header, "guards"), 1);
    assert_eq!(
        calls(header, "journal"),
        0,
        "The guard refusal must be visible rather than attributed to replay."
    );
    assert_eq!(calls(header, "encode"), 1);
    assert!(header.contains("projection_reuses;desc=\"1\""));
    let denied = get(
        &authority,
        &route,
        "GET",
        "Origin: https://outside.invalid\r\n",
    );
    assert!(denied.starts_with(b"HTTP/1.1 403"));
    assert!(!parts(&denied).0.contains("Server-Timing"));

    let (_fixed_temp, fixed_root, mut fixed) = board();
    fixed["tasks"] = json!({});
    for unit in fixed["units"].as_array_mut().unwrap() {
        unit.as_object_mut().unwrap().remove("task");
    }
    support::save(&fixed_root, "board.json", &fixed);
    let fixed_pin = reel_workflow::digest(&fs::read(fixed_root.join("board.json")).unwrap());
    let (_fixed, fixed_authority, fixed_token) =
        host_options(&fixed_root, &fixed_pin, &["--timings"]);
    let fixed_route = format!("/{fixed_token}/state.json");
    get(&fixed_authority, &fixed_route, "GET", "");
    let fixed = get(&fixed_authority, &fixed_route, "GET", "");
    assert!(timing(&fixed).contains("desc=\"fixed\""));
    assert_eq!(calls(timing(&fixed), "projection"), 0);
    assert_eq!(calls(timing(&fixed), "guards"), 0);
}

#[cfg(windows)]
#[test]
fn guarded_journal_reuse_keeps_exact_entry_checks_file_leases_and_append_detection() {
    let (_temp, root, _) = board();
    support::advance(&root, false);
    let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
    let viewer = reel_workflow_ui::host::Viewer::new(
        reel_workflow_ui::host::load(&root.join("board.json"), &pin).unwrap(),
    );
    let original = viewer.view().unwrap();
    let value: Value = serde_json::from_slice(&original).unwrap();
    assert_eq!(value["tasks"]["redraw-c002"]["state"], "publishing");
    for name in ["00000.json", "00001.json"] {
        let path = root.join("journal").join(name);
        assert!(fs::OpenOptions::new().write(true).open(&path).is_err());
        assert!(fs::rename(&path, root.join("moved.json")).is_err());
        assert!(fs::remove_file(&path).is_err());
    }
    assert!(fs::rename(root.join("journal"), root.join("moved-journal")).is_err());
    let alias = root.join("record-alias.json");
    fs::hard_link(root.join("journal/00001.json"), &alias).unwrap();
    assert!(fs::OpenOptions::new().write(true).open(&alias).is_err());
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(viewer.view().unwrap(), original);
    // One unexpected entry fits the old count limit; the exact name set must
    // still be checked before successful replay reuse.
    let extra = root.join("journal/00002.bad");
    fs::write(&extra, b"unexpected").unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let recovery: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(
        recovery["tasks"]["redraw-c002"]["code"],
        "board-journal-entry-set"
    );
    assert_eq!(recovery["units"], value["units"]);
    fs::remove_file(&extra).unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let repaired: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(repaired["tasks"]["redraw-c002"]["state"], "publishing");
    assert_eq!(repaired["units"], value["units"]);
    support::advance(&root, true);
    std::thread::sleep(Duration::from_millis(800));
    let retained: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    assert_eq!(
        retained["tasks"]["redraw-c002"]["state"],
        "retained-recorded"
    );
    assert_eq!(retained["tasks"]["redraw-c002"]["records"], 3);
    assert_eq!(retained["units"], value["units"]);
}

#[cfg(windows)]
#[test]
fn malformed_appended_record_does_not_replace_a_validated_candidate_or_become_a_successful_cache() {
    let (_temp, root, _) = board();
    support::advance(&root, false);
    let pin = reel_workflow::digest(&fs::read(root.join("board.json")).unwrap());
    let viewer = reel_workflow_ui::host::Viewer::new(
        reel_workflow_ui::host::load(&root.join("board.json"), &pin).unwrap(),
    );
    let original: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
    let tail = root.join("journal/00002.json");
    fs::write(&tail, b"{\"partial\":").unwrap();
    for _ in 0..2 {
        std::thread::sleep(Duration::from_millis(800));
        let recovery: Value = serde_json::from_slice(&viewer.view().unwrap()).unwrap();
        assert_eq!(recovery["tasks"]["redraw-c002"]["state"], "needs-recovery");
        assert_eq!(recovery["units"], original["units"]);
        assert_eq!(fs::read(&tail).unwrap(), b"{\"partial\":");
    }
    assert!(fs::OpenOptions::new().write(true).open(&tail).is_err());
}
