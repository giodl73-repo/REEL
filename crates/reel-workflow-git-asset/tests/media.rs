#![cfg(feature = "media-fixtures")]
#[path = "common/bilingual_media.rs"]
mod media;

#[test]
fn authored_fixture_envelope_roundtrips_original_bilingual_inputs() {
    let root = tempfile::tempdir().unwrap();
    media::unpack(root.path(), &media::inputs());
    for lane in media::baseline::LANES {
        media::baseline::check(&root.path().join(lane.id), lane);
    }
}

#[test]
#[ignore = "explicit FFmpeg/FFprobe; portable rehearsal only, no native custody"]
fn local_bilingual_media_roundtrip_checks_all_frames_and_exact_pcm() {
    let root = tempfile::tempdir().unwrap();
    let output = media::render(
        &root.path().join("render"),
        &media::inputs(),
        &media::request(),
    );
    media::replay(&root.path().join("replay"), &output);
}

#[test]
#[ignore = "explicit FFmpeg/FFprobe; real renderer interruption, portable rehearsal only"]
fn portable_selective_revision_recovers_an_interrupted_renderer() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("authored-work");
    let request = media::revision::request();
    let action = media::revision::begin(&root, &media::revision::inputs(), &request);
    let progress = temp.path().join("renderer-progress.json");
    let mut renderer = media::revision::start_renderer(&root, &action, &request, &progress);
    assert!(renderer.try_wait().unwrap().is_none());
    renderer.kill().unwrap();
    assert!(!renderer.wait().unwrap().success());
    let output = media::revision::finish(&root, &action, &progress);
    media::revision::replay(&temp.path().join("historical-media"), &output);
}
