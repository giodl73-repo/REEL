//! Selective authored revision and owned renderer interruption. The native
//! parent supplies lifecycle guards; this module never publishes or enrolls.
use super::*;
use git_asset_core::Object;
use reel::changed_only::{
    advance_changed_only_state, write_changed_only_plan, write_changed_only_result_receipt,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

const GRAPH: &str = "native-cel-revision";
const OUTPUTS: [&str; 4] = ["picture.mkv", "D.wav", "mix.wav", "receipt.json"];

fn pose() -> Vec<u8> {
    [b"P6\n2 2\n255\n".as_slice(), &[255, 255, 0].repeat(4)].concat()
}
fn object(path: &Path) -> Object {
    Object::from_bytes(&fs::read(path).unwrap())
}
fn save(path: &Path, value: &Value) {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(value).unwrap())
        .unwrap();
    file.sync_all().unwrap();
}
fn load(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

pub fn inputs() -> Vec<u8> {
    let temp = tempfile::tempdir().unwrap();
    unpack(temp.path(), &super::inputs());
    fs::create_dir(temp.path().join("revision")).unwrap();
    fs::write(temp.path().join("revision/pose.ppm"), pose()).unwrap();
    let mut names = vec![
        "baseline-inputs.json".to_owned(),
        "revision/pose.ppm".to_owned(),
    ];
    for lane in baseline::LANES {
        names.extend(
            baseline::INPUTS
                .into_iter()
                .chain(["baseline.json"])
                .map(|name| format!("{}/{name}", lane.id)),
        );
    }
    pack(temp.path(), &names)
}
pub fn request() -> Vec<u8> {
    let mut value: Value = serde_json::from_slice(&super::request()).unwrap();
    value["revision"] = json!({"changed_input":"shared:red", "affected_shots":["es","en"],
        "control_reused":true, "interrupt_shot":"es", "cel":Object::from_bytes(&pose())});
    serde_json::to_vec(&value).unwrap()
}

fn evidence(id: &str, path: &Path) -> Value {
    let pin = object(path);
    json!({"file_id":id,"path":path,"sha256":pin.sha256,"bytes":pin.bytes})
}
fn graph(root: &Path, revised: bool) -> PathBuf {
    let mut nodes = vec![];
    for lane in baseline::LANES {
        let stage = if revised && lane.id != "control" {
            "revised"
        } else {
            "baseline"
        };
        let input = root.join(stage).join(lane.id);
        let mut files = vec![];
        for (name, id) in [
            ("production.json", format!("{}:production", lane.id)),
            ("contract.json", format!("{}:contract", lane.id)),
            ("a.wav", format!("{}:dialogue", lane.id)),
            (
                "red.ppm",
                if lane.id == "control" {
                    "control:red".into()
                } else {
                    "shared:red".into()
                },
            ),
            (
                "blue.ppm",
                if lane.id == "control" {
                    "control:blue".into()
                } else {
                    "shared:blue".into()
                },
            ),
        ] {
            files.push(evidence(&id, &input.join(name)));
        }
        nodes.push(json!({"node_id":lane.id,"operation_kind":"scene-render",
            "recipe":evidence("composition",&input.join("job.json")),"inputs":files,
            "dependencies":[],"expected_outputs":["picture","dialogue","mix","media-receipt"]}));
    }
    let path = root.join(if revised {
        "revision-graph.json"
    } else {
        "baseline-graph.json"
    });
    save(
        &path,
        &json!({"schema":"reel.changed-only-graph.v0.1","graph_id":GRAPH,"nodes":nodes}),
    );
    path
}
fn authored(graph: &Path) -> BTreeMap<String, Value> {
    let mut inputs = BTreeMap::new();
    for node in load(graph)["nodes"].as_array().unwrap() {
        for input in node["inputs"].as_array().unwrap() {
            let id = input["file_id"].as_str().unwrap().to_owned();
            let pin = json!({"sha256":input["sha256"],"bytes":input["bytes"]});
            if let Some(previous) = inputs.insert(id, pin.clone()) {
                assert_eq!(previous, pin);
            }
        }
    }
    inputs
}
fn plan(root: &Path, name: &str, graph: &Path, state: &Path) -> (PathBuf, Value) {
    let path = root.join(format!("{name}-plan.json"));
    write_changed_only_plan(graph, state, &path).unwrap();
    let value = load(&path);
    (path, value)
}
fn node<'a>(value: &'a Value, id: &str) -> &'a Value {
    value["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["node_id"] == id)
        .unwrap()
}
fn owner(id: &str, action: &Value) -> Object {
    Object::from_bytes(format!("{id}:{}", action.as_str().unwrap()).as_bytes())
}
fn record(
    root: &Path,
    id: &str,
    graph: &Path,
    state: &Path,
    plan: &Path,
    planned: &Value,
    output: &Path,
) -> PathBuf {
    let result = root.join(format!("{id}-result.json"));
    let receipt = root.join(format!("{id}-receipt.json"));
    let next = root.join(format!("{id}-state.json"));
    save(
        &result,
        &json!({"schema":"reel.changed-only-result-input.v0.1","graph_id":GRAPH,
        "node_id":planned["node_id"],"action_key":planned["action_key"],
        "owner_result_id_sha256":owner(id,&planned["action_key"]).sha256,
        "outcome":"completed","outputs":OUTPUTS.into_iter().zip(["picture","dialogue","mix","media-receipt"])
            .map(|(name,id)|json!({"file_id":id,"path":output.join(name)})).collect::<Vec<_>>()}),
    );
    write_changed_only_result_receipt(graph, state, plan, &result, &receipt).unwrap();
    advance_changed_only_state(graph, state, plan, &result, &receipt, &next).unwrap();
    next
}
fn pins(root: &Path) -> BTreeMap<String, Object> {
    let mut names: Vec<String> = [
        "baseline-es",
        "baseline-en",
        "baseline-control",
        "revised-en",
    ]
    .map(|id| format!("{id}-receipt.json"))
    .into();
    names.extend(OUTPUTS.map(|name| format!("baseline/control/delivery/{name}")));
    names
        .into_iter()
        .map(|name| {
            let pin = object(&root.join(&name));
            (name, pin)
        })
        .collect()
}
fn unchanged(root: &Path, expected: &Value) {
    for (name, pin) in expected.as_object().unwrap() {
        assert_eq!(
            serde_json::to_value(object(&root.join(name))).unwrap(),
            *pin
        );
    }
}

pub fn begin(root: &Path, input: &[u8], request: &[u8]) -> String {
    fs::create_dir(root).unwrap();
    let original = super::render(&root.join("baseline"), input, request);
    fs::write(root.join("baseline.bundle"), original).unwrap();
    let old_graph = graph(root, false);
    let mut state = root.join("initial-state.json");
    save(
        &state,
        &json!({"schema":"reel.changed-only-state.v0.1","graph_id":GRAPH,"nodes":[]}),
    );
    for lane in baseline::LANES {
        let id = format!("baseline-{}", lane.id);
        let (path, value) = plan(root, &id, &old_graph, &state);
        assert_eq!(node(&value, lane.id)["status"], "rebuild");
        state = record(
            root,
            &id,
            &old_graph,
            &state,
            &path,
            node(&value, lane.id),
            &root.join("baseline").join(lane.id).join("delivery"),
        );
    }
    assert_eq!(
        fs::read(root.join("baseline/revision/pose.ppm")).unwrap(),
        pose()
    );
    for lane in baseline::LANES[..2].iter().copied() {
        let target = root.join("revised").join(lane.id);
        fs::create_dir_all(&target).unwrap();
        for name in baseline::INPUTS.into_iter().chain(["baseline.json"]) {
            fs::copy(
                root.join("baseline").join(lane.id).join(name),
                target.join(name),
            )
            .unwrap();
        }
        baseline::revise_cel(&target, lane, &pose());
    }
    let new_graph = graph(root, true);
    let old = authored(&old_graph);
    let new = authored(&new_graph);
    let changed: Vec<_> = old
        .iter()
        .filter(|(id, pin)| new.get(*id) != Some(*pin))
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(old.len(), new.len());
    assert_eq!(changed, vec!["shared:red"]);
    let (path, value) = plan(root, "revised-en", &new_graph, &state);
    assert_eq!(node(&value, "es")["status"], "rebuild");
    assert_eq!(node(&value, "en")["status"], "rebuild");
    assert_eq!(node(&value, "control")["status"], "exact-byte-reuse");
    local_render::render_lane(
        &root.join("revised/en"),
        &root.join("revised/en/delivery"),
        baseline::LANES[1],
        &programs(),
    )
    .unwrap();
    state = record(
        root,
        "revised-en",
        &new_graph,
        &state,
        &path,
        node(&value, "en"),
        &root.join("revised/en/delivery"),
    );
    let (_, pending) = plan(root, "pending-es", &new_graph, &state);
    let action = node(&pending, "es")["action_key"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(node(&pending, "en")["status"], "exact-byte-reuse");
    assert_eq!(node(&pending, "control")["status"], "exact-byte-reuse");
    save(
        &root.join("revision-context.json"),
        &json!({"state":state,"graph":new_graph,
        "action_key":action,"owner_result_id_sha256":owner("revised-es",&json!(action)).sha256,
        "completed":pins(root),"request":serde_json::from_slice::<Value>(request).unwrap(),
        "changed_inputs":changed,"initial_plan":value}),
    );
    action
}

pub fn verify_pending(root: &Path, action: &str) {
    let context = load(&root.join("revision-context.json"));
    assert_eq!(context["action_key"], action);
    unchanged(root, &context["completed"]);
    let graph = PathBuf::from(context["graph"].as_str().unwrap());
    let state = PathBuf::from(context["state"].as_str().unwrap());
    let retry = root.join("verification-plan.json");
    // Verification may be called again after a crash; never replace its bytes.
    let fresh = tempfile::NamedTempFile::new_in(root).unwrap();
    let path = fresh.path().with_extension("json");
    write_changed_only_plan(&graph, &state, &path).unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        fs::read(root.join("pending-es-plan.json")).unwrap()
    );
    if !retry.exists() {
        fs::copy(&path, &retry).unwrap();
    }
    assert_eq!(fs::read(&retry).unwrap(), fs::read(&path).unwrap());
    assert!(!root.join("revised-es-receipt.json").exists());
    assert_eq!(
        context["owner_result_id_sha256"],
        json!(owner("revised-es", &json!(action)).sha256)
    );
}

pub fn start_renderer(root: &Path, action: &str, request: &[u8], ready: &Path) -> Child {
    verify_pending(root, action);
    let expected: Value = serde_json::from_slice(request).unwrap();
    let programs = programs();
    assert_eq!(expected["programs"], programs.pins().unwrap());
    assert_eq!(
        expected["revision"]["cel"],
        json!(Object::from_bytes(&pose()))
    );
    let source = root.join("revised/es");
    assert_eq!(fs::read(source.join("red.ppm")).unwrap(), pose());
    let plan = baseline::check(&source, baseline::LANES[0]);
    let cut = plan.pictures[0].end_sample / 2000;
    let partial = source.join("interrupted");
    fs::create_dir(&partial).unwrap();
    let errors = fs::File::create(partial.join("ffmpeg.log")).unwrap();
    let colors: Vec<Vec<u8>> = ["red.ppm", "blue.ppm"]
        .into_iter()
        .map(|name| fs::read(source.join(name)).unwrap()[11..14].to_vec())
        .collect();
    let mut child = Command::new(programs.ffmpeg())
        .args([
            "-v",
            "error",
            "-nostdin",
            "-probesize",
            "32",
            "-analyzeduration",
            "0",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgb24",
            "-video_size",
            "64x64",
            "-framerate",
            "24",
            "-i",
            "pipe:0",
            "-frames:v",
        ])
        .arg(plan.frame_count.to_string())
        .args([
            "-threads",
            "1",
            "-c:v",
            "ffv1",
            "-pix_fmt",
            "yuv420p",
            "-flush_packets",
            "1",
            "-cluster_time_limit",
            "1",
            "-stats_period",
            "0.1",
            "-progress",
            "pipe:1",
            "-nostats",
        ])
        .arg(partial.join("picture.partial.mkv"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(errors)
        .spawn()
        .unwrap();
    let mut frames = child.stdin.take().unwrap();
    // Feed the actual authored exposure slowly. FFmpeg encodes the real pending
    // shot while the native worker holds guards; the parent can prove it is live.
    std::thread::spawn(move || {
        for frame in 0..plan.frame_count {
            let pixels = colors[usize::from(frame >= cut)].repeat(64 * 64);
            if frames.write_all(&pixels).is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
    let mut progress = BufReader::new(child.stdout.take().unwrap());
    loop {
        let mut line = String::new();
        assert!(progress.read_line(&mut line).unwrap() > 0);
        assert!(line.len() <= 1024);
        if let Some(frame) = line
            .trim()
            .strip_prefix("frame=")
            .and_then(|v| v.trim().parse::<u64>().ok())
            && frame > 0
        {
            assert!(child.try_wait().unwrap().is_none());
            let mut signal = tempfile::NamedTempFile::new_in(ready.parent().unwrap()).unwrap();
            signal
                .write_all(
                    &serde_json::to_vec(&json!({"action_key":action,"frame":frame,
                "renderer_pid":child.id()}))
                    .unwrap(),
                )
                .unwrap();
            signal.as_file().sync_all().unwrap();
            signal.persist_noclobber(ready).unwrap();
            break;
        }
    }
    child.stdout = Some(progress.into_inner());
    child
}

pub fn finish(root: &Path, action: &str, progress: &Path) -> Vec<u8> {
    verify_pending(root, action);
    let proof = load(progress);
    assert_eq!(proof["action_key"], action);
    assert!(proof["frame"].as_u64().unwrap() > 0);
    assert!(
        fs::metadata(root.join("revised/es/interrupted/picture.partial.mkv"))
            .unwrap()
            .len()
            > 0
    );
    let context = load(&root.join("revision-context.json"));
    let graph = PathBuf::from(context["graph"].as_str().unwrap());
    let state = PathBuf::from(context["state"].as_str().unwrap());
    let (path, retry) = plan(root, "recovered-es", &graph, &state);
    assert_eq!(node(&retry, "es")["action_key"], action);
    assert_eq!(node(&retry, "es")["status"], "rebuild");
    for id in ["en", "control"] {
        assert_eq!(node(&retry, id)["status"], "exact-byte-reuse");
    }
    local_render::render_lane(
        &root.join("revised/es"),
        &root.join("revised/es/delivery"),
        baseline::LANES[0],
        &programs(),
    )
    .unwrap();
    let complete = record(
        root,
        "revised-es",
        &graph,
        &state,
        &path,
        node(&retry, "es"),
        &root.join("revised/es/delivery"),
    );
    let (_, done) = plan(root, "complete", &graph, &complete);
    for id in ["es", "en", "control"] {
        assert_eq!(node(&done, id)["status"], "exact-byte-reuse");
    }
    unchanged(root, &context["completed"]);
    assert_eq!(
        load(&root.join("revised-es-result.json"))["owner_result_id_sha256"],
        context["owner_result_id_sha256"]
    );
    save(
        &root.join("revision-report.json"),
        &json!({"schema":"reel.synthetic-native-revision.v1",
        "changed_inputs":context["changed_inputs"],"initial_plan":context["initial_plan"],"resume_plan":retry,
        "completed_plan":done,"original_action_key":action,"completed_receipts":context["completed"],
        "pending_owner_result_id_sha256":context["owner_result_id_sha256"],"renderer_progress":proof,
        "control_render_count":1,"completed_receipts_preserved":true,"joined_media_acceptance":false}),
    );
    let mut names = vec![
        "baseline.bundle".to_owned(),
        "revision-report.json".to_owned(),
    ];
    for id in ["es", "en"] {
        names.extend(OUTPUTS.map(|name| format!("revised/{id}/delivery/{name}")));
    }
    for id in [
        "baseline-es",
        "baseline-en",
        "baseline-control",
        "revised-en",
        "revised-es",
    ] {
        names.push(format!("{id}-receipt.json"));
    }
    names.extend(
        [
            "pending-es-plan.json",
            "revised-en-state.json",
            "revised-es-state.json",
            "revised-es-result.json",
            "revised/es/interrupted/picture.partial.mkv",
        ]
        .map(str::to_owned),
    );
    pack(root, &names)
}

pub fn replay(root: &Path, output: &[u8]) {
    fs::create_dir(root).unwrap();
    unpack(root, output);
    super::replay(
        &root.join("baseline"),
        &fs::read(root.join("baseline.bundle")).unwrap(),
    );
    let expected = tempfile::tempdir().unwrap();
    let programs = programs();
    for lane in baseline::LANES[..2].iter().copied() {
        let reference = expected.path().join(lane.id);
        fs::create_dir(&reference).unwrap();
        baseline::create(&reference, lane);
        baseline::revise_cel(&reference, lane, &pose());
        let revised = root.join("revised").join(lane.id).join("delivery");
        local_render::verify_media(&reference, &revised, lane, &programs).unwrap();
        let old = local_render::decoded_picture(
            &root.join("baseline").join(lane.id).join("delivery"),
            &programs,
        )
        .unwrap();
        let new = local_render::decoded_picture(&revised, &programs).unwrap();
        for (frame, (a, b)) in old
            .chunks(64 * 64 * 3)
            .zip(new.chunks(64 * 64 * 3))
            .enumerate()
        {
            if frame < (lane.cut / 2000) as usize {
                assert_ne!(a, b);
            } else {
                assert_eq!(a, b);
            }
        }
    }
    let report = load(&root.join("revision-report.json"));
    assert_eq!(report["changed_inputs"], json!(["shared:red"]));
    for (name, pin) in report["completed_receipts"].as_object().unwrap() {
        let path = if name.starts_with("baseline/control/") {
            root.join("baseline")
                .join(name.strip_prefix("baseline/").unwrap())
        } else {
            root.join(name)
        };
        assert_eq!(json!(object(&path)), *pin);
    }
    assert_eq!(
        load(&root.join("revised-es-result.json"))["owner_result_id_sha256"],
        report["pending_owner_result_id_sha256"]
    );
}
