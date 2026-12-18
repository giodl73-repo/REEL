//! Local, provider-neutral print production. All inputs are captured by hash
//! before rendering and outputs are budgeted before reserving a directory.
pub use reel_print_render::packet::{
    Entry, Limits, Object, Pin, Receipt, Request, check_with_inputs, plan_with_inputs,
};
use reel_print_render::packet::{Packet, object, prepare_with_inputs};
pub use reel_print_render::{Page, vector};

use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path},
};

fn ordinary(path: &Path) -> Result<fs::Metadata> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    let link = {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    };
    #[cfg(not(windows))]
    let link = metadata.file_type().is_symlink();
    ensure!(!link, "ordinary file or directory required");
    Ok(metadata)
}
fn read(path: &Path, max: u64) -> Result<Vec<u8>> {
    let m = ordinary(path)?;
    ensure!(
        m.is_file() && m.len() <= max,
        "input exceeds ordinary-file bound"
    );
    let mut raw = Vec::new();
    fs::File::open(path)?.take(max + 1).read_to_end(&mut raw)?;
    ensure!(raw.len() as u64 <= max, "input grew beyond bound");
    Ok(raw)
}
fn capture(pin: &Pin, base: &Path) -> Result<Vec<u8>> {
    let path = if pin.path.is_absolute() {
        pin.path.clone()
    } else {
        ensure!(
            !pin.path.components().any(|c| matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )),
            "relative source escapes request directory"
        );
        base.join(&pin.path)
    };
    for ancestor in path.parent().context("source parent required")?.ancestors() {
        ensure!(
            ordinary(ancestor)?.is_dir(),
            "ordinary source ancestors required"
        );
    }
    let raw = read(&path, pin.bytes)?;
    let actual = object(&raw);
    ensure!(
        actual.sha256 == pin.sha256 && actual.bytes == pin.bytes,
        "source pin mismatch"
    );
    Ok(raw)
}
fn prepare(path: &Path) -> Result<Packet> {
    let raw = read(path, 65_536)?;
    let base = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    prepare_with_inputs(&raw, |pin| capture(pin, &base))
}
fn validate_output(output: &Path) -> Result<()> {
    ensure!(
        output.is_absolute()
            && !output
                .components()
                .any(|c| matches!(c, Component::ParentDir)
                    || c.as_os_str().eq_ignore_ascii_case(".git")),
        "new absolute print directory required"
    );
    ensure!(
        fs::symlink_metadata(output).is_err(),
        "print output already exists"
    );
    for ancestor in output
        .parent()
        .context("output parent required")?
        .ancestors()
    {
        ensure!(
            ordinary(ancestor)?.is_dir(),
            "ordinary output ancestors required"
        );
    }
    Ok(())
}
fn write_packet(packet: Packet, output: &Path) -> Result<Receipt> {
    // Atomic name reservation refuses concurrent writers even for an empty dir.
    // IO failure leaves only owned incomplete staging; no receipt is published.
    fs::create_dir(output)?;
    for (name, raw) in packet
        .files
        .iter()
        .filter(|(name, _)| name.as_str() != "receipt.json")
    {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join(name))?
            .write_all(raw)?;
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join("receipt.json"))?
        .write_all(&packet.files["receipt.json"])?;
    Ok(packet.receipt)
}
pub fn render(request: &Path, output: &Path) -> Result<Receipt> {
    validate_output(output)?;
    write_packet(prepare(request)?, output)
}
pub fn check(request: &Path, output: &Path) -> Result<Receipt> {
    let packet = prepare(request)?;
    ensure!(
        ordinary(output)?.is_dir(),
        "ordinary output directory required"
    );
    let actual: std::collections::BTreeSet<_> = fs::read_dir(output)?
        .take(packet.files.len() + 1)
        .map(|e| e.map(|e| e.file_name()))
        .collect::<std::io::Result<_>>()?;
    let expected: std::collections::BTreeSet<_> =
        packet.files.keys().map(std::ffi::OsString::from).collect();
    ensure!(actual == expected, "unexpected or missing print output");
    for (name, raw) in &packet.files {
        ensure!(
            read(&output.join(name), raw.len() as u64)? == *raw,
            "print output differs from rebuilt packet file {name}"
        );
    }
    Ok(packet.receipt)
}

/// Exact packet sizing without reserving an output directory or writing files.
pub fn plan(request: &Path) -> Result<Receipt> {
    Ok(prepare(request)?.receipt)
}

pub fn render_with_inputs(
    request: &[u8],
    input: impl FnMut(&Pin) -> Result<Vec<u8>>,
    output: &Path,
) -> Result<Receipt> {
    validate_output(output)?;
    write_packet(prepare_with_inputs(request, input)?, output)
}
