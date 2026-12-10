//! Explicit Windows qualification; ordinary portable tests never open a pool.
use super::*;
use bilingual_baseline as baseline;
use reel::scene_delivery;

fn load(path: impl AsRef<Path>) -> serde_json::Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn pin(root: &Path, name: &str) -> serde_json::Value {
    let raw = fs::read(root.join(name)).unwrap();
    json!({"path":name,"sha256":digest(&raw),"bytes":raw.len()})
}
fn save(root: &Path, name: &str, value: &serde_json::Value) {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(name))
        .unwrap();
    f.write_all(&serde_json::to_vec(value).unwrap()).unwrap();
    f.sync_all().unwrap();
}

#[test]
#[ignore = "Explicit synthetic native pool, pinned Windows producer/FFmpeg/FFprobe and NEW external REEL_BILINGUAL_BASELINE_EVIDENCE root only; retains three baseline scenes and original evidence; no pool initialization, provider, repair or production adoption"]
fn synthetic_bilingual_baseline_retains_original_inputs_and_outputs() {
    let root = PathBuf::from(
        std::env::var_os("REEL_BILINGUAL_BASELINE_EVIDENCE")
            .expect("Set NEW external evidence root"),
    );
    assert!(root.is_absolute());
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let parent = root.parent().unwrap().canonicalize().unwrap();
    assert!(
        !parent.starts_with(&source),
        "evidence must be outside source"
    );
    assert!(
        git(&source, &["status", "--porcelain"]).is_empty(),
        "use clean committed fixture source"
    );
    // Refuse existing/partial runs; rerunning with another root is not recovery
    // of an already admitted operation. Keep every original lane's evidence.
    fs::create_dir(&root).unwrap();
    let sdk: BTreeMap<_, _> = [
        "tig",
        "tig-workflow",
        "reel-workflow-lifecycle",
        "git-asset-capacity",
    ]
    .into_iter()
    .map(|name| {
        (
            name,
            pin(&source.join("vendor").join(name), "source-pin.json"),
        )
    })
    .collect();
    save(
        &root,
        "started.json",
        &json!({"schema":"reel.synthetic-bilingual-native-run.v1",
        "source_commit":git(&source,&["rev-parse","HEAD"]),"sdk_pins":sdk,
        "lockfile":pin(Path::new(env!("CARGO_MANIFEST_DIR")),"Cargo.lock"),
        "producer":pin(Path::new(env!("CARGO_BIN_EXE_reel-workflow-native")).parent().unwrap(),"reel-workflow-native.exe"),
        "synthetic":true,"repair_executed":false,"selection_applied":false}),
    );
    let mut editions = BTreeMap::new();
    let mut selected = BTreeMap::new();
    for lane in baseline::LANES {
        let evidence = root.join(lane.id);
        native_film_case_config(false, None, Some((lane, &evidence)));
        let manifest = baseline::load(&evidence.join("local"), "baseline.json");
        let original = load(evidence.join("locations.json"));
        let complete = load(evidence.join("complete.json"));
        let inputs = load(evidence.join("verified-inputs.json"));
        let retained_inputs = load(evidence.join("retained-inputs.json"));
        assert_eq!(inputs["task_key"], complete["task_key"]);
        assert_eq!(retained_inputs["task_key"], complete["task_key"]);
        assert_eq!(retained_inputs["inputs"], inputs["inputs"]);
        assert_eq!(retained_inputs["retained_input_bytes_verified"], true);
        assert_eq!(inputs["inputs"], original["packet"]["task"]["inputs"]);
        assert_eq!(original["packet"]["task"]["language"], lane.language);
        let output = PathBuf::from(original["case_root"].as_str().unwrap()).join("film/delivery");
        let raw = fs::read(output.join("receipt.json")).unwrap();
        let receipt: scene_delivery::Receipt = serde_json::from_slice(&raw).unwrap();
        assert_eq!(receipt.content_samples, u64::from(lane.samples));
        assert_eq!(receipt.delivery_frames, u64::from(lane.samples / 2000));
        assert_eq!(receipt.plan.pictures[1].start_sample, u64::from(lane.cut));
        let artifact = &complete["result"]["artifacts"]["delivery-receipt"];
        assert_eq!(artifact["sha256"], digest(&raw));
        assert_eq!(artifact["bytes"], raw.len() as u64);
        let pictures: Vec<_> = original["packet"]["task"]["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["logical_id"].as_str().unwrap().starts_with("cel/"))
            .cloned()
            .collect();
        assert_eq!(pictures.len(), 2);
        selected.insert(lane.id, pictures);
        let receipts: BTreeMap<_, _> = [
            "locations.json",
            "admission.json",
            "verified-inputs.json",
            "retained-inputs.json",
            "candidate.json",
            "retained.json",
            "closed.json",
            "complete.json",
            "local/baseline.json",
        ]
        .into_iter()
        .map(|name| (name, pin(&evidence, name)))
        .collect();
        editions.insert(lane.id, json!({"baseline":manifest,"original_packet":original["packet"],
            "task_key":complete["task_key"],"result":complete["result"],"retained":complete["retained"],
                "receipt_pins":receipts,"native_input_bytes_verified":true,"retained_input_bytes_verified":true,
            "retained_output_bytes_verified":true,"original_slot_closed":true,
            "historical_output_reopened":true}));
    }
    assert_eq!(selected["es"], selected["en"]);
    assert!(
        selected["control"]
            .iter()
            .all(|c| !selected["es"].contains(c))
    );
    save(
        &root,
        "baseline-complete.json",
        &json!({"schema":"reel.synthetic-bilingual-native-baseline.v1","started":pin(&root,"started.json"),
        "synthetic":true,"editions":editions,"repair_executed":false,
        "selection_applied":false,"production_adopted":false,"public_sdk_adoption_qualified":false}),
    );
    println!("{}", pin(&root, "baseline-complete.json"));
}
