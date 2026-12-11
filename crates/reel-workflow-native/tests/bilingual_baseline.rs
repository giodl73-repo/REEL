#![cfg(feature = "film")]
#[path = "support/bilingual_baseline.rs"]
mod baseline;
#[path = "../examples/support/bilingual_render.rs"]
mod local_render;

use std::fs;

fn local_fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    for lane in baseline::LANES {
        let root = temp.path().join(lane.id);
        fs::create_dir(&root).unwrap();
        baseline::create(&root, lane);
    }
    local_render::input_report(temp.path()).unwrap();
    temp
}

#[test]
fn local_render_refuses_changed_inputs_before_invoking_media_programs() {
    let temp = local_fixture();
    let tool = temp.path().join("not-an-executable");
    fs::write(&tool, b"synthetic tool that must never execute").unwrap();
    let programs = local_render::Programs::new(&tool, &tool).unwrap();
    fs::write(temp.path().join("es/a.wav"), b"corrupted input").unwrap();
    let error = local_render::render(temp.path(), &programs).unwrap_err();
    assert!(error.to_string().contains("baseline input pins changed"));
    assert!(!temp.path().join("es/delivery").exists());
    assert!(!temp.path().join("baseline-render.json").exists());
}

#[test]
#[ignore = "requires explicit REEL_TEST_FFMPEG and REEL_TEST_FFPROBE; real local render/check on Windows, macOS or Linux, no native custody"]
fn local_render_checks_actual_bilingual_pixels_pcm_and_independent_clocks() {
    use std::path::PathBuf;
    let temp = local_fixture();
    let programs = local_render::Programs::new(
        &PathBuf::from(std::env::var_os("REEL_TEST_FFMPEG").expect("Set explicit FFmpeg")),
        &PathBuf::from(std::env::var_os("REEL_TEST_FFPROBE").expect("Set explicit FFprobe")),
    )
    .unwrap();
    let report = local_render::render(temp.path(), &programs).unwrap();
    let value = baseline::load(temp.path(), "baseline-render.json");
    assert_eq!(
        report,
        baseline::reference(temp.path(), "baseline-render.json")
    );
    assert_eq!(value["lanes"]["es"]["delivery_frames"], 24);
    assert_eq!(value["lanes"]["en"]["delivery_frames"], 36);
    assert_eq!(value["native_custody_verified"], false);
    assert_eq!(value["managed_execution"], false);
    println!(
        "{}",
        serde_json::json!({"platform":std::env::consts::OS,
        "programs":value["programs"],"versions":value["versions"],"render_report":report})
    );
    assert!(local_render::render(temp.path(), &programs).is_err());
}

#[test]
fn independent_language_clocks_share_exact_cels_and_isolate_control_scene() {
    let temp = tempfile::tempdir().unwrap();
    let mut plans = Vec::new();
    for lane in baseline::LANES {
        let root = temp.path().join(lane.id);
        fs::create_dir(&root).unwrap();
        baseline::create(&root, lane);
        plans.push(baseline::check(&root, lane));
        let wav = fs::read(root.join("a.wav")).unwrap();
        assert_eq!(wav.len(), 44 + lane.samples as usize * 6);
        assert!(wav[44..].iter().any(|b| *b != 0));
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 48000);
    }
    for name in ["red.ppm", "blue.ppm"] {
        assert_eq!(
            fs::read(temp.path().join("es").join(name)).unwrap(),
            fs::read(temp.path().join("en").join(name)).unwrap()
        );
        assert_ne!(
            fs::read(temp.path().join("es").join(name)).unwrap(),
            fs::read(temp.path().join("control").join(name)).unwrap()
        );
    }
    assert_ne!(plans[0].duration_samples, plans[1].duration_samples);
    assert_eq!(
        baseline::load(&temp.path().join("es"), "baseline.json")["story_id"],
        baseline::load(&temp.path().join("en"), "baseline.json")["story_id"]
    );
    assert_ne!(
        plans[0].pictures[1].start_sample,
        plans[1].pictures[1].start_sample
    );
    assert_ne!(
        baseline::reference(&temp.path().join("es"), "a.wav"),
        baseline::reference(&temp.path().join("en"), "a.wav")
    );
    let control = baseline::load(&temp.path().join("control"), "baseline.json");
    fs::write(temp.path().join("es/red.ppm"), b"corrupt synthetic picture").unwrap();
    assert!(
        std::panic::catch_unwind(|| baseline::check(&temp.path().join("es"), baseline::LANES[0]))
            .is_err()
    );
    baseline::check(&temp.path().join("en"), baseline::LANES[1]);
    baseline::check(&temp.path().join("control"), baseline::LANES[2]);
    assert_eq!(
        control,
        baseline::load(&temp.path().join("control"), "baseline.json")
    );
}

#[test]
fn baseline_manifest_detects_corrupt_inputs_before_native_work() {
    for name in baseline::INPUTS {
        let temp = tempfile::tempdir().unwrap();
        baseline::create(temp.path(), baseline::LANES[0]);
        fs::write(temp.path().join(name), b"changed synthetic bytes").unwrap();
        assert!(
            std::panic::catch_unwind(|| baseline::check(temp.path(), baseline::LANES[0])).is_err(),
            "{name}"
        );
    }
}

#[test]
fn a_borrowed_language_manifest_cannot_reuse_the_other_editions_clock() {
    let temp = tempfile::tempdir().unwrap();
    for lane in baseline::LANES[..2].iter().copied() {
        let root = temp.path().join(lane.id);
        fs::create_dir(&root).unwrap();
        baseline::create(&root, lane);
    }
    fs::copy(
        temp.path().join("es/baseline.json"),
        temp.path().join("en/baseline.json"),
    )
    .unwrap();
    assert!(
        std::panic::catch_unwind(|| baseline::check(&temp.path().join("en"), baseline::LANES[1]))
            .is_err()
    );
}

#[test]
fn deterministic_fixture_refuses_reuse_of_an_existing_directory() {
    let temp = tempfile::tempdir().unwrap();
    baseline::create(temp.path(), baseline::LANES[0]);
    let before = fs::read(temp.path().join("baseline.json")).unwrap();
    assert!(
        std::panic::catch_unwind(|| baseline::create(temp.path(), baseline::LANES[0])).is_err()
    );
    assert_eq!(before, fs::read(temp.path().join("baseline.json")).unwrap());
}
