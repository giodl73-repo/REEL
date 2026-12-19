//! Bounded child-process primitives for trusted callers. Callers own admission and workspace custody.

/// Maximum explicit committed-memory allowance for a contained quiet child tree.
/// This is an admission ceiling, not a default or a reservation of host memory.
pub const MAX_QUIET_CHILD_MEMORY_BYTES: u64 = 24 * 1024 * 1024 * 1024;

/// OS-enforced aggregate committed-memory/process bounds for one owned child
/// tree. This is not capacity admission, a disk quota or a network sandbox.
#[derive(Clone, Copy)]
pub struct QuietLimits {
    pub memory_bytes: usize,
    pub processes: u32,
}

/// Observations from the runner's held primary-process handle. These are not
/// child assertions, aggregate job memory, or a substitute for source guards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuietProcess {
    pub process_id: u32,
    pub peak_working_set_bytes: usize,
    /// The runner has observed the process handle signaled, not merely a PID
    /// file or a child's claimed completion. Descendants may still need reaping.
    pub exit_observed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuietEvent {
    BeforeStart,
    Process(QuietProcess),
    /// The existing job shutdown and member-handle barriers actually completed.
    Reaped,
}

/// Maximum allowed duration for one contained step.
pub const MAX_STEP_TIMEOUT_SECONDS: u64 = 24 * 60 * 60;

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{
    BorrowedPseudoConsole, current_peak_working_set_bytes, run_logged, run_pseudoconsole_observed,
    run_quiet, run_quiet_observed,
};
