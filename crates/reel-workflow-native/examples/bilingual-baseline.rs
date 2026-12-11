//! Portable synthetic inputs and optional local rendering. No native admission.
#[cfg(feature = "film")]
#[path = "../tests/support/bilingual_baseline.rs"]
mod baseline;
#[cfg(feature = "film")]
#[path = "support/bilingual_render.rs"]
mod local_render;

#[cfg(feature = "film")]
fn run() -> anyhow::Result<()> {
    use anyhow::ensure;
    use serde_json::json;
    use std::{
        fs,
        path::{Path, PathBuf},
    };

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(
        matches!(args.len(), 2 | 7) && args[1] == "--apply",
        "usage: bilingual-baseline NEW_ABSOLUTE_DIRECTORY --apply [--render --ffmpeg ABSOLUTE_PROGRAM --ffprobe ABSOLUTE_PROGRAM]"
    );
    let root = PathBuf::from(&args[0]);
    ensure!(
        root.is_absolute(),
        "choose a new absolute directory outside source"
    );
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let parent = root
        .parent()
        .ok_or_else(|| anyhow::anyhow!("choose a child directory"))?
        .canonicalize()?;
    ensure!(
        !parent.starts_with(source),
        "fixture output must be outside source"
    );
    let programs = if args.len() == 7 {
        ensure!(
            args[2] == "--render" && args[3] == "--ffmpeg" && args[5] == "--ffprobe",
            "expected --render --ffmpeg PATH --ffprobe PATH"
        );
        Some(local_render::Programs::new(
            Path::new(&args[4]),
            Path::new(&args[6]),
        )?)
    } else {
        None
    };
    fs::create_dir(&root)?;
    for lane in baseline::LANES {
        let directory = root.join(lane.id);
        fs::create_dir(&directory)?;
        baseline::create(&directory, lane);
    }
    let inputs = local_render::input_report(&root)?;
    let rendered = programs
        .as_ref()
        .map(|p| local_render::render(&root, p))
        .transpose()?;
    println!(
        "{}",
        json!({"ok":true,"schema":"reel.synthetic-bilingual-inputs.v1",
        "sha256":inputs.sha256,"bytes":inputs.bytes,"render_report":rendered,
        "native_custody_verified":false,"media_rendered":programs.is_some()})
    );
    Ok(())
}
#[cfg(feature = "film")]
fn main() -> anyhow::Result<()> {
    run()
}
#[cfg(not(feature = "film"))]
fn main() {
    eprintln!("bilingual-baseline requires --features film; no files were created");
    std::process::exit(2);
}
