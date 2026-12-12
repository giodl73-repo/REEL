//! Owned fixture envelope; renderer and independent checks are the existing REEL
//! bilingual rehearsal. Native guards and publication live in the parent test.
#[path = "../../../reel-workflow-native/tests/support/bilingual_baseline.rs"]
pub mod baseline;
#[path = "../../../reel-workflow-native/examples/support/bilingual_render.rs"]
mod local_render;
#[path = "bilingual_revision.rs"]
pub mod revision;

use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAGIC: &[u8] = b"REEL-SYNTHETIC-MEDIA\0";
const LIMIT: usize = 4 * 1024 * 1024;

fn programs() -> local_render::Programs {
    local_render::Programs::new(
        &PathBuf::from(std::env::var_os("REEL_TEST_FFMPEG").expect("explicit FFmpeg")),
        &PathBuf::from(std::env::var_os("REEL_TEST_FFPROBE").expect("explicit FFprobe")),
    )
    .unwrap()
}

pub fn request() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "schema":"reel.synthetic-retained-media-request.v1",
        "programs":programs().pins().unwrap(),
        "synthetic":true,"speech_acceptance":false,
    }))
    .unwrap()
}

fn pack(root: &Path, names: &[String]) -> Vec<u8> {
    assert!(!names.is_empty() && names.len() <= 32);
    let mut raw = MAGIC.to_vec();
    raw.extend_from_slice(&(names.len() as u32).to_le_bytes());
    for name in names {
        let bytes = fs::read(root.join(name)).unwrap();
        assert!(name.len() <= 200 && bytes.len() <= LIMIT);
        raw.extend_from_slice(&(name.len() as u32).to_le_bytes());
        raw.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        raw.extend_from_slice(name.as_bytes());
        raw.extend_from_slice(&bytes);
    }
    assert!(raw.len() <= LIMIT);
    raw
}

pub fn unpack(root: &Path, raw: &[u8]) {
    assert!(root.is_absolute() && fs::read_dir(root).unwrap().next().is_none());
    assert!(raw.len() <= LIMIT);
    assert!(raw.starts_with(MAGIC));
    let mut input = &raw[MAGIC.len()..];
    fn number(input: &mut &[u8]) -> usize {
        let mut bytes = [0; 4];
        input.read_exact(&mut bytes).unwrap();
        u32::from_le_bytes(bytes) as usize
    }
    let count = number(&mut input);
    assert!((1..=32).contains(&count));
    let mut entries = Vec::new();
    let mut paths = BTreeSet::new();
    for _ in 0..count {
        let length = number(&mut input);
        let size = number(&mut input);
        assert!((1..=200).contains(&length) && size <= LIMIT);
        let mut name = vec![0; length];
        input.read_exact(&mut name).unwrap();
        let name = String::from_utf8(name).unwrap();
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
        );
        assert!(
            name.split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
        );
        assert!(paths.insert(name.to_ascii_lowercase()));
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes).unwrap();
        entries.push((name, bytes));
    }
    assert!(input.is_empty());
    for (name, bytes) in entries {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap();
        file.write_all(&bytes).unwrap();
    }
}

pub fn inputs() -> Vec<u8> {
    let temp = tempfile::tempdir().unwrap();
    let mut names = vec!["baseline-inputs.json".to_owned()];
    for lane in baseline::LANES {
        let root = temp.path().join(lane.id);
        fs::create_dir(&root).unwrap();
        baseline::create(&root, lane);
        names.extend(
            baseline::INPUTS
                .into_iter()
                .chain(["baseline.json"])
                .map(|name| format!("{}/{name}", lane.id)),
        );
    }
    local_render::input_report(temp.path()).unwrap();
    pack(temp.path(), &names)
}

pub fn render(root: &Path, input: &[u8], request: &[u8]) -> Vec<u8> {
    let programs = programs();
    let expected: serde_json::Value = serde_json::from_slice(request).unwrap();
    assert_eq!(expected["programs"], programs.pins().unwrap());
    fs::create_dir(root).unwrap();
    unpack(root, input);
    local_render::render(root, &programs).unwrap();
    let mut names = vec![
        "baseline-inputs.json".to_owned(),
        "baseline-render.json".to_owned(),
    ];
    for lane in baseline::LANES {
        names.extend(
            ["picture.mkv", "D.wav", "mix.wav", "receipt.json"]
                .map(|name| format!("{}/delivery/{name}", lane.id)),
        );
    }
    pack(root, &names)
}

pub fn replay(root: &Path, output: &[u8]) {
    fs::create_dir(root).unwrap();
    unpack(root, output);
    // Expected synthetic recordings are recreated independently. No original
    // Git, producer, input workspace, staging, or renderer invocation is used.
    let reference = tempfile::tempdir().unwrap();
    let programs = programs();
    let original = baseline::load(root, "baseline-inputs.json");
    assert_eq!(
        baseline::load(root, "baseline-render.json")["programs"],
        programs.pins().unwrap()
    );
    for lane in baseline::LANES {
        let expected = reference.path().join(lane.id);
        fs::create_dir(&expected).unwrap();
        baseline::create(&expected, lane);
        assert_eq!(
            original["lanes"][lane.id]["baseline"],
            baseline::manifest(&expected, lane)
        );
        local_render::verify_media(
            &expected,
            &root.join(lane.id).join("delivery"),
            lane,
            &programs,
        )
        .unwrap();
    }
}
