//! Generate only synthetic baseline inputs. No native admission or rendering.
#[cfg(feature = "film")]
#[path = "../tests/support/bilingual_baseline.rs"]
mod baseline;

#[cfg(feature = "film")]
fn run() -> anyhow::Result<()> {
    use anyhow::ensure;
    use serde_json::json;
    use std::{
        collections::BTreeMap,
        fs,
        io::Write,
        path::{Path, PathBuf},
    };

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(
        args.len() == 2 && args[1] == "--apply",
        "usage: bilingual-baseline NEW_ABSOLUTE_DIRECTORY --apply"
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
    fs::create_dir(&root)?;
    let mut lanes = BTreeMap::new();
    for lane in baseline::LANES {
        let directory = root.join(lane.id);
        fs::create_dir(&directory)?;
        baseline::create(&directory, lane);
        let plan = baseline::check(&directory, lane);
        lanes.insert(
            lane.id,
            json!({"manifest":baseline::reference(&directory,"baseline.json"),
            "baseline":baseline::load(&directory,"baseline.json"),"plan":plan}),
        );
    }
    let report = json!({"schema":"reel.synthetic-bilingual-inputs.v1","synthetic":true,
        "lanes":lanes,"native_custody_verified":false,"media_rendered":false,
        "selection_applied":false,"production_adopted":false});
    let raw = serde_json::to_vec(&report)?;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("baseline-inputs.json"))?;
    output.write_all(&raw)?;
    output.sync_all()?;
    println!(
        "{}",
        json!({"ok":true,"schema":"reel.synthetic-bilingual-inputs.v1",
        "sha256":reel_workflow::digest(&raw),"bytes":raw.len(),
        "native_custody_verified":false,"media_rendered":false})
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
