//! Cooperative local-file rehearsal for all desktop hosts, using REEL's
//! existing scene renderer/checker. No native custody or managed execution.
use super::baseline;
use anyhow::{Context, Result, ensure};
use reel::scene_delivery::{self, FileRef, InputFiles, MediaProgram};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

pub struct Programs {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
}
impl Programs {
    #[allow(dead_code)] // Shared entry point for the git-asset native revision fixture.
    pub fn ffmpeg(&self) -> &Path {
        &self.ffmpeg
    }
    pub fn new(ffmpeg: &Path, ffprobe: &Path) -> Result<Self> {
        ensure!(
            ffmpeg.is_absolute() && ffprobe.is_absolute(),
            "media program paths must be absolute"
        );
        let value = Self {
            ffmpeg: ffmpeg.canonicalize()?,
            ffprobe: ffprobe.canonicalize()?,
        };
        value.pins()?;
        Ok(value)
    }
    pub fn pins(&self) -> Result<Value> {
        Ok(json!({"ffmpeg":pin(&self.ffmpeg)?,"ffprobe":pin(&self.ffprobe)?}))
    }
}
fn pin(path: &Path) -> Result<Value> {
    let mut file = fs::File::open(path)?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= 512 * 1024 * 1024,
        "bounded ordinary file required"
    );
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= 512 * 1024 * 1024, "file grew beyond limit");
        hash.update(&buffer[..n]);
    }
    ensure!(bytes == metadata.len(), "file changed length");
    let sha256: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(json!({"sha256":sha256,"bytes":bytes}))
}
struct Local<'a> {
    root: &'a Path,
    programs: &'a Programs,
}
impl InputFiles for Local<'_> {
    fn verified_path(&self, item: &FileRef) -> Result<PathBuf> {
        self.root.verified_path(item)
    }
    fn media_program(&self, program: MediaProgram) -> Result<PathBuf> {
        Ok(match program {
            MediaProgram::Ffmpeg => &self.programs.ffmpeg,
            MediaProgram::Ffprobe => &self.programs.ffprobe,
        }
        .clone())
    }
}
fn decode(programs: &Programs, path: &Path, options: &[String]) -> Result<Vec<u8>> {
    let output = Command::new(&programs.ffmpeg)
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(path)
        .args(options)
        .output()
        .context("run explicit FFmpeg")?;
    ensure!(
        output.status.success(),
        "FFmpeg decode failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}
pub fn verify_media(
    root: &Path,
    output: &Path,
    lane: baseline::Lane,
    programs: &Programs,
) -> Result<()> {
    let mut colors = [[0u8; 3]; 2];
    for (name, color) in ["red.ppm", "blue.ppm"].into_iter().zip(&mut colors) {
        let cel = fs::read(root.join(name))?;
        ensure!(
            cel.starts_with(b"P6\n2 2\n255\n") && cel.len() == 23,
            "synthetic cel shape changed"
        );
        color.copy_from_slice(&cel[11..14]);
        ensure!(
            cel[11..].chunks(3).all(|pixel| pixel == color),
            "synthetic cel must be uniform"
        );
    }
    let raw = decoded_picture(output, programs)?;
    ensure!(
        raw.len() == (lane.samples / 2000) as usize * 64 * 64 * 3,
        "decoded picture frame count mismatch"
    );
    for (frame, pixels) in raw.chunks(64 * 64 * 3).enumerate() {
        let expected = colors[usize::from(frame >= (lane.cut / 2000) as usize)];
        ensure!(
            pixels
                .chunks(3)
                .all(|pixel| pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 4)),
            "wrong cel pixels at frame {frame}"
        );
    }
    let recording = fs::read(root.join("a.wav"))?;
    for name in ["D.wav", "mix.wav"] {
        let raw = decode(
            programs,
            &output.join(name),
            &[
                "-map".into(),
                "0:a:0".into(),
                "-c:a".into(),
                "pcm_s24le".into(),
                "-f".into(),
                "s24le".into(),
                "-".into(),
            ],
        )?;
        ensure!(
            raw == recording[44..],
            "decoded {name} differs from selected synthetic recording"
        );
    }
    Ok(())
}
pub fn decoded_picture(output: &Path, programs: &Programs) -> Result<Vec<u8>> {
    decode(
        programs,
        &output.join("picture.mkv"),
        &[
            "-pix_fmt".into(),
            "rgb24".into(),
            "-f".into(),
            "rawvideo".into(),
            "-".into(),
        ],
    )
}
pub fn render_lane(
    root: &Path,
    output: &Path,
    lane: baseline::Lane,
    programs: &Programs,
) -> Result<()> {
    let before = programs.pins()?;
    baseline::check(root, lane);
    let local = Local { root, programs };
    scene_delivery::render_with_inputs(&root.join("job.json"), &local, output)?;
    let receipt = scene_delivery::check_with_inputs(&root.join("job.json"), &local, output)?;
    ensure!(
        receipt.content_samples == u64::from(lane.samples)
            && receipt.delivery_frames == u64::from(lane.samples / 2000),
        "language clock mismatch"
    );
    verify_media(root, output, lane, programs)?;
    ensure!(before == programs.pins()?, "media programs changed");
    Ok(())
}
pub fn input_report(root: &Path) -> Result<FileRef> {
    let mut lanes = BTreeMap::new();
    for lane in baseline::LANES {
        let directory = root.join(lane.id);
        let plan = baseline::check(&directory, lane);
        lanes.insert(
            lane.id,
            json!({"manifest":baseline::reference(&directory,"baseline.json"),
            "baseline":baseline::load(&directory,"baseline.json"),"plan":plan}),
        );
    }
    let raw = serde_json::to_vec(
        &json!({"schema":"reel.synthetic-bilingual-inputs.v1","synthetic":true,
        "lanes":lanes,"native_custody_verified":false,"media_rendered":false,
        "selection_applied":false,"production_adopted":false}),
    )?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("baseline-inputs.json"))?;
    file.write_all(&raw)?;
    file.sync_all()?;
    Ok(baseline::reference(root, "baseline-inputs.json"))
}
pub fn render(root: &Path, programs: &Programs) -> Result<FileRef> {
    let before = programs.pins()?;
    // Validate the entire declared synthetic input set before starting any tool.
    for lane in baseline::LANES {
        let directory = root.join(lane.id);
        ensure!(
            baseline::load(&directory, "baseline.json") == baseline::manifest(&directory, lane),
            "baseline input pins changed"
        );
        ensure!(
            !directory.join("delivery").exists(),
            "existing delivery preserved; use original evidence for diagnosis"
        );
    }
    ensure!(
        !root.join("baseline-render.json").exists(),
        "existing render report preserved"
    );
    let mut versions = BTreeMap::new();
    for (name, path) in [("ffmpeg", &programs.ffmpeg), ("ffprobe", &programs.ffprobe)] {
        let output = Command::new(path).arg("-version").output()?;
        ensure!(
            output.status.success(),
            "media program version check failed"
        );
        versions.insert(
            name,
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned(),
        );
    }
    let mut lanes = BTreeMap::new();
    for lane in baseline::LANES {
        let directory = root.join(lane.id);
        let output = directory.join("delivery");
        let local = Local {
            root: &directory,
            programs,
        };
        render_lane(&directory, &output, lane, programs)?;
        let receipt =
            scene_delivery::check_with_inputs(&directory.join("job.json"), &local, &output)?;
        ensure!(
            receipt.content_samples == u64::from(lane.samples)
                && receipt.delivery_frames == u64::from(lane.samples / 2000),
            "language clock mismatch"
        );
        ensure!(
            receipt.plan.pictures[1].start_sample == u64::from(lane.cut),
            "semantic cut mismatch"
        );
        lanes.insert(
            lane.id,
            json!({"inputs":baseline::reference(&directory,"baseline.json"),
            "receipt":baseline::reference(&output,"receipt.json"),"outputs":receipt.outputs,
            "content_samples":receipt.content_samples,"delivery_frames":receipt.delivery_frames,
            "decoded_pixels_verified":true,"decoded_pcm_verified":true}),
        );
    }
    ensure!(
        before == programs.pins()?,
        "media program pins changed during rehearsal"
    );
    let raw = serde_json::to_vec(&json!({"schema":"reel.synthetic-bilingual-local-render.v1",
        "platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,
        "programs":before,"versions":versions,"lanes":lanes,"synthetic":true,
        "input_report":baseline::reference(root,"baseline-inputs.json"),
        "native_custody_verified":false,"managed_execution":false,
        "selection_applied":false,"production_adopted":false}))?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("baseline-render.json"))?;
    file.write_all(&raw)?;
    file.sync_all()?;
    Ok(baseline::reference(root, "baseline-render.json"))
}
