use serde::Serialize;

/// Compiled surfaces only: this report performs no tool or provider I/O.
#[derive(Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub platform: &'static str,
    pub architecture: &'static str,
    pub local_file_rendering: bool,
    pub offline_browser_composition: bool,
    pub tig_source_metadata: bool,
    pub guarded_tig_input_paths: bool,
    pub external_runtime_requirements: [&'static str; 3],
    pub native_custody_verified: bool,
}

pub fn report() -> Report {
    Report {
        schema: "reel.capabilities.v0.1",
        platform: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        local_file_rendering: true,
        offline_browser_composition: true,
        tig_source_metadata: cfg!(feature = "tig"),
        guarded_tig_input_paths: cfg!(all(windows, feature = "tig")),
        external_runtime_requirements: [
            "ffmpeg",
            "ffprobe",
            "Chromium-compatible browser for browser compositions",
        ],
        native_custody_verified: false,
    }
}
