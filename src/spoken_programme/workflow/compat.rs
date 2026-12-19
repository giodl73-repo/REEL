use super::*;

/// Execute the approved recipe through the existing local registry runner.
pub fn dispatch_rebuild(
    project: &Path,
    request: &Path,
    previous_root: &Path,
    root: &Path,
    expected_job: &str,
    dispatch: &Path,
) -> Result<Value> {
    dispatch_rebuild_with_runner(
        project,
        request,
        previous_root,
        root,
        expected_job,
        dispatch,
        reel_assets::jobs::run,
    )
}
