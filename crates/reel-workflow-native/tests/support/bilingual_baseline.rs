//! Generated controls/media shared by portable checks and explicit native runs.
//! This module never opens an annex pool or claims retained custody.
#[path = "film_job.rs"]
mod film_job;

use reel::scene_delivery::{self, FileRef};
use serde_json::{Value, json};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub id: &'static str,
    pub language: &'static str,
    pub samples: u32,
    pub cut: u32,
    pub cels: [&'static str; 2],
}
pub const LANES: [Lane; 3] = [
    Lane {
        id: "es",
        language: "es",
        samples: 48000,
        cut: 16000,
        cels: ["C100", "C101"],
    },
    Lane {
        id: "en",
        language: "en",
        samples: 72000,
        cut: 32000,
        cels: ["C100", "C101"],
    },
    Lane {
        id: "control",
        language: "es",
        samples: 48000,
        cut: 24000,
        cels: ["control-A", "control-B"],
    },
];
pub const INPUTS: [&str; 6] = [
    "job.json",
    "production.json",
    "contract.json",
    "red.ppm",
    "blue.ppm",
    "a.wav",
];
pub fn reference(root: &Path, name: &str) -> FileRef {
    film_job::reference(&root.join(name), name)
}
pub fn load(root: &Path, name: &str) -> Value {
    serde_json::from_slice(&fs::read(root.join(name)).unwrap()).unwrap()
}
fn save(root: &Path, name: &str, value: &Value) {
    fs::write(root.join(name), serde_json::to_vec(value).unwrap()).unwrap();
}
pub fn create(root: &Path, lane: Lane) {
    assert!(root.is_absolute());
    assert!(
        fs::read_dir(root).unwrap().next().is_none(),
        "use a new empty fixture directory"
    );
    film_job::fixture(root);
    let colors = if lane.id == "control" {
        [[0, 255, 0], [255, 255, 0]]
    } else {
        [[255, 0, 0], [0, 0, 255]]
    };
    for (name, color) in ["red.ppm", "blue.ppm"].into_iter().zip(colors) {
        fs::write(
            root.join(name),
            [b"P6\n2 2\n255\n".as_slice(), &color.repeat(4)].concat(),
        )
        .unwrap();
    }
    // Keep the existing fixture's stereo PCM24/48 kHz header, with distinct
    // deterministic non-speech tones and independent complete cue durations.
    let mut wav = fs::read(root.join("a.wav")).unwrap()[..44].to_vec();
    let size = lane.samples * 6;
    wav[4..8].copy_from_slice(&(36 + size).to_le_bytes());
    wav[40..44].copy_from_slice(&size.to_le_bytes());
    let period = if lane.id == "en" { 60 } else { 40 };
    for n in 0..lane.samples {
        let sample = ((n % period) as i32 - (period / 2) as i32) * 512;
        for _ in 0..2 {
            wav.extend_from_slice(&sample.to_le_bytes()[..3]);
        }
    }
    fs::write(root.join("a.wav"), wav).unwrap();
    let mut production = load(root, "production.json");
    production["work"] = json!(format!("baseline-{}", lane.id));
    production["title"] = json!("Synthetic bilingual baseline: tones, not speech");
    save(root, "production.json", &production);
    let mut contract = load(root, "contract.json");
    contract["cues"][0]["duration_samples"] = json!(lane.samples);
    contract["cues"][0]["markers"] = json!([{
        "id":"door-opens", "kind":"phrase", "start_sample":lane.cut, "end_sample":lane.cut + 2000
    }]);
    let marker = json!({"kind":"marker", "cue_id":"a", "marker_id":"door-opens", "edge":"start"});
    contract["attachments"][0]["target"]["cel_id"] = json!(lane.cels[0]);
    contract["attachments"][0]["end"] = marker.clone();
    contract["attachments"].as_array_mut().unwrap().push(json!({
        "id":"p-b", "target":{"kind":"cel","shot_id":"shot","cel_id":lane.cels[1]},
        "start":marker,"end":{"kind":"cue-end","cue_id":"a"}
    }));
    save(root, "contract.json", &contract);
    let mut job = load(root, "job.json");
    job["contract"] = json!(reference(root, "contract.json"));
    job["production_manifest_sha256"] = json!(reference(root, "production.json").sha256);
    job["pictures"][0]["source"] = json!(reference(root, "red.ppm"));
    job["pictures"].as_array_mut().unwrap().push(json!({
        "attachment_id":"p-b","source":reference(root,"blue.ppm"),"kind":"still","attention":"Synthetic second cel"
    }));
    job["audio"][0]["source"] = json!(reference(root, "a.wav"));
    save(root, "job.json", &job);
    save(root, "baseline.json", &manifest(root, lane));
}
pub fn manifest(root: &Path, lane: Lane) -> Value {
    json!({"schema":"reel.synthetic-bilingual-baseline.v1","synthetic":true,
        "story_id":if lane.id == "control" {"story-control"} else {"story-baseline"},
        "lane":lane.id,"language":lane.language,"sample_rate":48000,
        "cue_samples":lane.samples,"marker_samples":{"door-opens":lane.cut},
        "cels":lane.cels,"inputs":INPUTS.map(|name| reference(root,name)),
        "native_custody_verified":false,"media_rendered":false,
        "selection_applied":false,"production_adopted":false})
}
#[allow(dead_code)] // Shared by the consumer's native revision fixture.
pub fn revise_cel(root: &Path, lane: Lane, cel: &[u8]) {
    fs::write(root.join("red.ppm"), cel).unwrap();
    let mut job = load(root, "job.json");
    job["pictures"][0]["source"] = json!(reference(root, "red.ppm"));
    save(root, "job.json", &job);
    save(root, "baseline.json", &manifest(root, lane));
}
pub fn check(root: &Path, lane: Lane) -> scene_delivery::Plan {
    assert_eq!(
        load(root, "baseline.json"),
        manifest(root, lane),
        "fixture input pins changed"
    );
    let (_, plan) = scene_delivery::plan(&root.join("job.json"), root).unwrap();
    assert_eq!(plan.sample_rate, 48000);
    assert_eq!(plan.duration_samples, u64::from(lane.samples));
    assert_eq!(plan.frame_count, u64::from(lane.samples / 2000));
    assert_eq!(plan.pictures.len(), 2);
    assert_eq!(plan.pictures[0].start_sample, 0);
    assert_eq!(plan.pictures[0].end_sample, u64::from(lane.cut));
    assert_eq!(plan.pictures[1].start_sample, u64::from(lane.cut));
    assert_eq!(plan.pictures[1].end_sample, u64::from(lane.samples));
    plan
}
