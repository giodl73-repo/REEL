//! Opt-in per-observation measurements. No retained samples or source identifiers.
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) enum Stage {
    Wait,
    Guards,
    Journal,
    Binding,
    Inputs,
    Projection,
    Encode,
    Commit,
}
const STAGES: [&str; 8] = [
    "wait",
    "guards",
    "journal",
    "binding",
    "inputs",
    "projection",
    "encode",
    "commit",
];

pub(super) enum Outcome {
    Fixed,
    Throttled,
    Reused,
    Projected,
}

pub(super) struct Timings {
    started: Instant,
    durations: [Duration; 8],
    calls: [u64; 8],
    pub outcome: Outcome,
    pub watches: usize,
    pub record_bytes: u64,
    pub journal_reuses: usize,
    pub projection_reuses: usize,
}
impl Timings {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            durations: [Duration::ZERO; 8],
            calls: [0; 8],
            outcome: Outcome::Projected,
            watches: 0,
            record_bytes: 0,
            journal_reuses: 0,
            projection_reuses: 0,
        }
    }
    pub fn header(&self) -> String {
        let outcome = match self.outcome {
            Outcome::Fixed => "fixed",
            Outcome::Throttled => "throttled",
            Outcome::Reused => "reused",
            Outcome::Projected => "projected",
        };
        let mut values = vec![format!(
            "observation;dur={:.3};desc=\"{outcome}\"",
            self.started.elapsed().as_secs_f64() * 1000.0
        )];
        for (index, name) in STAGES.iter().enumerate() {
            values.push(format!(
                "{name};dur={:.3};desc=\"calls={}\"",
                self.durations[index].as_secs_f64() * 1000.0,
                self.calls[index]
            ));
        }
        values.push(format!("watches;desc=\"{}\"", self.watches));
        values.push(format!("record_bytes;desc=\"{}\"", self.record_bytes));
        values.push(format!("journal_reuses;desc=\"{}\"", self.journal_reuses));
        values.push(format!(
            "projection_reuses;desc=\"{}\"",
            self.projection_reuses
        ));
        values.join(", ")
    }
}

pub(super) fn measure<T>(
    timings: &mut Option<&mut Timings>,
    stage: Stage,
    run: impl FnOnce() -> T,
) -> T {
    // The normal host path makes no diagnostic clock reads.
    let started = timings.as_ref().map(|_| Instant::now());
    let result = run();
    if let (Some(timings), Some(started)) = (timings.as_deref_mut(), started) {
        timings.durations[stage as usize] += started.elapsed();
        timings.calls[stage as usize] += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_counts_include_failed_work_and_disabled_measurement_preserves_results() {
        let mut timings = Timings::new();
        let result: Result<(), &str> =
            measure(&mut Some(&mut timings), Stage::Journal, || Err("refused"));
        assert_eq!(result, Err("refused"));
        assert_eq!(timings.calls[Stage::Journal as usize], 1);
        assert_eq!(timings.calls[Stage::Projection as usize], 0);
        assert_eq!(measure(&mut None, Stage::Projection, || 42), 42);
        let header = timings.header();
        assert!(header.contains("journal;dur="));
        assert!(header.contains("desc=\"calls=1\""));
        assert!(!header.contains(['\r', '\n']));
        assert!(header.len() < 1024);
    }
}
