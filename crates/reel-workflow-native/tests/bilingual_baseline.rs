#![cfg(feature = "film")]
#[path = "support/bilingual_baseline.rs"]
mod baseline;

use std::fs;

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
