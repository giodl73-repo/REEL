use crate::{OutputFormat, print_report};
use anyhow::Result;
use clap::Args;
use reel::browser_composition::{self as composition, RenderLimits, RenderOptions};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub(crate) struct RenderArgs {
    manifest: PathBuf,
    #[arg(long)]
    asset_root: PathBuf,
    /// Chromium-compatible browser executable (Chrome, Edge, or Chromium).
    #[arg(long)]
    browser: PathBuf,
    #[arg(long = "output")]
    output_path: PathBuf,
    /// Hide elements marked .reel-disclosure or data-reel-disclosure.
    #[arg(long)]
    clean_picture: bool,
    /// Retain the exact captured PNG (single-frame compositions only).
    #[arg(long)]
    poster: Option<PathBuf>,
    /// Maximum number of captured frames.
    #[arg(long, default_value_t = RenderLimits::DEFAULT_MAX_FRAMES)]
    max_frames: u64,
    /// Maximum pixels in one captured frame.
    #[arg(long, default_value_t = RenderLimits::DEFAULT_MAX_PIXELS_PER_FRAME)]
    max_pixels_per_frame: u64,
    /// Maximum estimated and actual captured PNG storage, in bytes.
    #[arg(long, default_value_t = RenderLimits::DEFAULT_MAX_FRAME_STORAGE_BYTES)]
    max_frame_storage_bytes: u64,
    #[arg(long = "format", value_enum, default_value_t = OutputFormat::Text)]
    output: OutputFormat,
}

impl RenderArgs {
    pub(crate) fn run(self) -> Result<()> {
        let report = composition::render_with_limits(
            &RenderOptions {
                manifest: self.manifest,
                asset_root: self.asset_root,
                browser: self.browser,
                output: self.output_path,
                clean_picture: self.clean_picture,
                poster: self.poster,
            },
            RenderLimits {
                max_frames: self.max_frames,
                max_pixels_per_frame: self.max_pixels_per_frame,
                max_frame_storage_bytes: self.max_frame_storage_bytes,
            },
        )?;
        print_report(&report, self.output)
    }
}

#[derive(Debug, Args)]
pub(crate) struct CheckArgs {
    report: PathBuf,
    #[arg(long)]
    manifest: PathBuf,
    #[arg(long)]
    asset_root: PathBuf,
    #[arg(long)]
    video: PathBuf,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    output: OutputFormat,
}

impl CheckArgs {
    pub(crate) fn run(self) -> Result<()> {
        let report =
            composition::check(&self.report, &self.manifest, &self.asset_root, &self.video)?;
        print_report(&report, self.output)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Cli, Command};
    use clap::Parser;

    #[test]
    fn browser_cli_preserves_output_flags_and_accepts_budget_overrides() {
        // Match the real CLI worker's stack for the compatibility parser.
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(check_browser_cli)
            .unwrap()
            .join()
            .unwrap();
    }

    fn check_browser_cli() {
        let cli = Cli::try_parse_from([
            "reel",
            "browser-composition-render",
            "composition.json",
            "--asset-root",
            "assets",
            "--browser",
            "browser",
            "--output",
            "movie.mp4",
            "--format",
            "json",
            "--max-frames",
            "4",
            "--max-pixels-per-frame",
            "9216",
            "--max-frame-storage-bytes",
            "1000000",
        ])
        .unwrap();
        let Command::BrowserCompositionRender(args) = *cli.command else {
            panic!("wrong command");
        };
        assert_eq!(args.max_frames, 4);
        assert_eq!(args.max_pixels_per_frame, 9216);
        assert_eq!(args.max_frame_storage_bytes, 1_000_000);
        assert!(
            Cli::try_parse_from([
                "reel",
                "browser-composition-check",
                "report.json",
                "--manifest",
                "composition.json",
                "--asset-root",
                "assets",
                "--video",
                "movie.mp4",
                "--output",
                "json",
            ])
            .is_ok()
        );
    }
}
