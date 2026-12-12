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
