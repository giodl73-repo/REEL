//! Cooperative synthetic snapshots and owner-driven builds, not native custody.
use super::*;
use reel::{
    browser_composition::{self as browser, RenderLimits, RenderOptions},
    changed_only::{
        advance_changed_only_state, write_changed_only_plan, write_changed_only_result_receipt,
    },
    tig_inputs::ArchiveProfile,
};
use tig_core::tree::MemoryNodes;

fn json_file(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn evidence(id: &str, path: &Path) -> Value {
    let object = Object::from_bytes(&fs::read(path).unwrap());
    json!({"file_id":id,"path":path,"sha256":object.sha256,"bytes":object.bytes})
}

fn fixture() -> Fixture {
    let mut fixture = Fixture::new();
    set_pose(&fixture, b"#2255ff");
    fixture.commit();
    fixture
}

fn set_pose(fixture: &Fixture, bytes: &[u8]) {
    fixture.add("animation/pose", bytes);
    let path = fixture.root().join("records/animation-pose.tig");
    let mut value = read_json(&path);
    value["status"]["selection_state"] = json!("selected-private-production");
    json_file(&path, &value);
}

fn stage(source: &mut Source, root: &Path) -> PathBuf {
    fs::create_dir(root).unwrap();
    let pose = source.resolve_asset("animation/pose").unwrap();
    let bytes = source.read_small_asset(&pose, 64).unwrap();
    fs::write(root.join("pose.txt"), &bytes).unwrap();
    let colour = String::from_utf8(bytes).unwrap();
    for (id, frames, cut) in [("es", 8, 3), ("en", 12, 6), ("control", 4, 0)] {
        let background = if id == "control" { "#229944" } else { &colour };
        let document = format!(
            "<!doctype html><html><body style=\"margin:0;background:#222\">\
             <div id=\"actor\" style=\"position:absolute;top:16px;width:16px;height:24px;\
             background:#ee4444\"></div><script>\
             window.addEventListener('reelframe',e=>{{\
             actor.style.left=(4+e.detail.frame*2)+'px';\
             actor.style.background=e.detail.frame>={cut}?'{background}':'#ee4444';\
             }});</script></body></html>"
        );
        let source_path = root.join(format!("{id}.html"));
        fs::write(&source_path, document).unwrap();
        let object = Object::from_bytes(&fs::read(&source_path).unwrap());
        json_file(
            &root.join(format!("{id}.json")),
            &json!({"schema":browser::MANIFEST_SCHEMA,"source":{
                "path":format!("{id}.html"),"sha256":object.sha256},
                "assets":[],"width":64,"height":64,"fps":24,"frame_count":frames,
                "dynamic_regions":[{"x":0,"y":16,"width":48,"height":24}]}),
        );
    }
    let graph = root.join("graph.json");
    json_file(
        &graph,
        &json!({"schema":"reel.changed-only-graph.v0.1","graph_id":"animation-revision",
            "nodes":(["es","en","control"].map(|id| json!({
                "node_id":id,"operation_kind":"browser-render",
                "recipe":evidence("composition",&root.join(format!("{id}.json"))),
                "inputs":[evidence("source",&root.join(format!("{id}.html")))],
                "dependencies":[],"expected_outputs":["video","media-receipt"]})))}),
    );
    graph
}

fn plan(root: &Path, name: &str, graph: &Path, state: &Path) -> (PathBuf, Value) {
    let path = root.join(format!("{name}-plan.json"));
    write_changed_only_plan(graph, state, &path).unwrap();
    let value = read_json(&path);
    (path, value)
}

fn node<'a>(plan: &'a Value, id: &str) -> &'a Value {
    plan["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["node_id"] == id)
        .unwrap()
}

fn record(
    root: &Path,
    name: &str,
    graph: &Path,
    state: &Path,
    plan: &Path,
    planned: &Value,
    delivery: &Path,
) -> (PathBuf, PathBuf) {
    let result = root.join(format!("{name}-result.json"));
    json_file(
        &result,
        &json!({"schema":"reel.changed-only-result-input.v0.1","graph_id":"animation-revision",
            "node_id":planned["node_id"],"action_key":planned["action_key"],
            "owner_result_id_sha256":Object::from_bytes(name.as_bytes()).sha256,
            "outcome":"completed","outputs":[
                {"file_id":"video","path":delivery.join("movie.mp4")},
                {"file_id":"media-receipt","path":delivery.join("movie.browser-artifacts.json")}]}),
    );
    let receipt = root.join(format!("{name}-receipt.json"));
    write_changed_only_result_receipt(graph, state, plan, &result, &receipt).unwrap();
    (result, receipt)
}

fn finish(
    root: &Path,
    name: &str,
    graph: &Path,
    state: &Path,
    plan: &Path,
    planned: &Value,
    delivery: &Path,
) -> PathBuf {
    let (result, receipt) = record(root, name, graph, state, plan, planned, delivery);
    let next = root.join(format!("{name}-state.json"));
    advance_changed_only_state(graph, state, plan, &result, &receipt, &next).unwrap();
    next
}

fn render(root: &Path, id: &str, output: &Path, executable: &Path) {
    fs::create_dir(output).unwrap();
    browser::render_with_limits(
        &RenderOptions {
            manifest: root.join(format!("{id}.json")),
            asset_root: root.into(),
            output: output.join("movie.mp4"),
            browser: executable.into(),
            clean_picture: false,
            poster: None,
        },
        RenderLimits {
            max_frames: 12,
            max_pixels_per_frame: 4096,
            max_frame_storage_bytes: 2_000_000,
        },
    )
    .unwrap();
    assert!(
        browser::check(
            &output.join("movie.browser-artifacts.json"),
            &root.join(format!("{id}.json")),
            root,
            &output.join("movie.mp4"),
        )
        .unwrap()
        .passed
    );
}

#[test]
fn bounded_asset_reads_preserve_exact_pins_and_provider_limits() {
    let fixture = fixture();
    let mut source = fixture.source();
    let asset = source.resolve_asset("animation/pose").unwrap();
    assert!(source.read_small_asset(&asset, 6).is_err());
    assert_eq!(source.byte_requests(), 0);
    assert_eq!(source.read_small_asset(&asset, 7).unwrap(), b"#2255ff");
    let mut stale = asset;
    stale.sha256 = "0".repeat(64);
    assert!(source.read_small_asset(&stale, 7).is_err());
    assert_eq!(source.byte_requests(), 1);
    assert!(
        source
            .prepare(&serde_json::from_value(fixture.job).unwrap())
            .is_err()
    );
}

#[test]
#[ignore = "requires REEL_TEST_BROWSER and FFmpeg/FFprobe on PATH; synthetic local media only"]
fn real_animation_revision_reuses_control_and_reopens_historical_tig_snapshot() {
    let executable =
        PathBuf::from(std::env::var_os("REEL_TEST_BROWSER").expect("explicit browser"));
    assert!(executable.is_absolute() && executable.is_file());
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut fixture = fixture();
    let mut source = fixture.source();
    let checkpoint = source.checkpoint().clone();
    let mut metadata = MemoryNodes::default();
    let archive = source
        .archive_metadata(&mut metadata, Default::default())
        .unwrap();
    let archived: ArchiveProfile = serde_json::from_value(json!({
        "schema":reel::tig_inputs::ARCHIVE_PROFILE_SCHEMA,
        "archive":archive,"checkpoint":checkpoint,
        "admitted":fixture.profile["admitted"],"byte_source":fixture.profile["byte_source"]
    }))
    .unwrap();
    let baseline = root.join("baseline");
    let graph = stage(&mut source, &baseline);
    let mut state = root.join("initial.json");
    json_file(
        &state,
        &json!({"schema":"reel.changed-only-state.v0.1",
        "graph_id":"animation-revision","nodes":[]}),
    );
    for id in ["es", "en", "control"] {
        let (plan_path, value) = plan(root, &format!("baseline-{id}"), &graph, &state);
        let delivery = root.join(format!("baseline-{id}"));
        render(&baseline, id, &delivery, &executable);
        state = finish(
            root,
            &format!("baseline-{id}"),
            &graph,
            &state,
            &plan_path,
            node(&value, id),
            &delivery,
        );
    }
    let baseline_state = state.clone();
    set_pose(&fixture, b"#ddcc22");
    fixture.commit();
    let revised = root.join("revised");
    let graph = stage(&mut fixture.source(), &revised);
    let (plan_path, value) = plan(root, "revised-es", &graph, &state);
    assert_eq!(node(&value, "es")["status"], "rebuild");
    assert_eq!(node(&value, "en")["status"], "rebuild");
    assert_eq!(node(&value, "control")["status"], "exact-byte-reuse");
    let delivery = root.join("revised-es");
    render(&revised, "es", &delivery, &executable);
    state = finish(
        root,
        "revised-es",
        &graph,
        &state,
        &plan_path,
        node(&value, "es"),
        &delivery,
    );

    let (plan_path, value) = plan(root, "interrupted-en", &graph, &state);
    let delivery = root.join("revised-en");
    render(&revised, "en", &delivery, &executable);
    let (original_result, original_receipt) = record(
        root,
        "interrupted-en",
        &graph,
        &state,
        &plan_path,
        node(&value, "en"),
        &delivery,
    );
    let receipt_bytes = fs::read(&original_receipt).unwrap();
    let before = fs::read(&state).unwrap();
    let output = evidence("video", &delivery.join("movie.mp4"));
    // The owner loses its completion acknowledgement after rendering. A fresh
    // planner must still request the same action, not invent a replacement.
    let retry_path = root.join("retry-en-plan.json");
    let process = Command::new(env!("CARGO_BIN_EXE_reel"))
        .arg("changed-only-plan")
        .arg(&graph)
        .arg(&state)
        .arg("--output-path")
        .arg(&retry_path)
        .output()
        .unwrap();
    assert!(
        process.status.success(),
        "{}",
        String::from_utf8_lossy(&process.stderr)
    );
    let retry = read_json(&retry_path);
    assert_eq!(
        node(&retry, "en")["action_key"],
        node(&value, "en")["action_key"]
    );
    assert_eq!(fs::read(&state).unwrap(), before);
    assert_eq!(
        fs::read(&retry_path).unwrap(),
        fs::read(&plan_path).unwrap()
    );
    let recovered = root.join("recovered-en-state.json");
    advance_changed_only_state(
        &graph,
        &state,
        &retry_path,
        &original_result,
        &original_receipt,
        &recovered,
    )
    .unwrap();
    state = recovered;
    assert_eq!(fs::read(original_receipt).unwrap(), receipt_bytes);
    assert_eq!(evidence("video", &delivery.join("movie.mp4")), output);
    let (_, complete) = plan(root, "complete", &graph, &state);
    for id in ["es", "en", "control"] {
        assert_eq!(node(&complete, id)["status"], "exact-byte-reuse");
    }
    for (id, frames, cut) in [("es", 8, 3), ("en", 12, 6)] {
        for frame in 0..frames {
            let old = read_json(&root.join(format!("baseline-{id}/movie.browser-artifacts.json")));
            let new = read_json(&root.join(format!("revised-{id}/movie.browser-artifacts.json")));
            let old = &old["frames"][frame]["sha256"];
            let new = &new["frames"][frame]["sha256"];
            if frame < cut {
                assert_eq!(old, new);
            } else {
                assert_ne!(old, new);
            }
        }
    }
    drop(source);
    for name in [".git", "records", "definitions"] {
        fs::rename(
            fixture.root().join(name),
            fixture.root().join(format!("offline-{name}")),
        )
        .unwrap();
    }
    let mut historical = Source::from_archive(archived, &mut metadata, Default::default()).unwrap();
    assert_eq!(historical.checkpoint(), &checkpoint);
    let historical_root = root.join("historical");
    let historical_graph = stage(&mut historical, &historical_root);
    assert_eq!(
        fs::read(historical_root.join("pose.txt")).unwrap(),
        b"#2255ff"
    );
    let (_, historical_plan) = plan(root, "historical", &historical_graph, &baseline_state);
    for id in ["es", "en", "control"] {
        assert_eq!(node(&historical_plan, id)["status"], "exact-byte-reuse");
    }
}
