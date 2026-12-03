//! Runtime-independent building blocks for long-running jobs.
//!
//! The core crate must not depend on an async runtime (ADR 0001, ADR 0010).
//! Jobs therefore report progress through the [`ProgressSink`] port and poll a
//! [`CancellationFlag`]; adapters in the app crate bridge these to Tokio and to
//! the GUI event loop.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Progress of a job as a count of completed steps out of a known total.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// Number of steps completed so far.
    pub completed: u64,
    /// Total number of steps of the job.
    pub total: u64,
}

impl Progress {
    /// Completed fraction in the range `0.0..=1.0`; an empty job counts as done.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "the fraction is only used for display"
    )]
    pub fn fraction(self) -> f64 {
        if self.total == 0 {
            1.0
        } else {
            self.completed as f64 / self.total as f64
        }
    }
}

/// Port through which a job publishes progress.
///
/// Implementations must never block the job: when the consumer is slow they
/// should drop intermediate updates (the next update supersedes them).
pub trait ProgressSink: Send {
    /// Publishes a progress update.
    fn report(&mut self, progress: Progress);
}

/// Cooperative cancellation signal shared between a job and its controller.
#[derive(Debug, Clone, Default)]
pub struct CancellationFlag(Arc<AtomicBool>);

impl CancellationFlag {
    /// Creates a flag that is not cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests cancellation. Idempotent.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    /// Returns whether cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// Final state of a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobOutcome {
    /// All steps were completed.
    Completed,
    /// The job stopped early because cancellation was requested.
    Cancelled {
        /// Steps completed before the job stopped.
        completed: u64,
    },
}

/// Runs `total` steps, calling `step` for each one, reporting progress after
/// every step and checking for cancellation before every step.
///
/// The function is synchronous so that it can run on any worker thread; the
/// caller decides where (for example Tokio's blocking pool).
pub fn run_steps<F>(
    total: u64,
    cancel: &CancellationFlag,
    sink: &mut dyn ProgressSink,
    mut step: F,
) -> JobOutcome
where
    F: FnMut(u64),
{
    for index in 0..total {
        if cancel.is_cancelled() {
            return JobOutcome::Cancelled { completed: index };
        }
        step(index);
        sink.report(Progress {
            completed: index + 1,
            total,
        });
    }
    JobOutcome::Completed
}

#[cfg(test)]
mod tests {
    use super::{CancellationFlag, JobOutcome, Progress, ProgressSink, run_steps};

    #[derive(Default)]
    struct RecordingSink(Vec<Progress>);

    impl ProgressSink for RecordingSink {
        fn report(&mut self, progress: Progress) {
            self.0.push(progress);
        }
    }

    #[test]
    fn completes_all_steps_and_reports_each_one() {
        let cancel = CancellationFlag::new();
        let mut sink = RecordingSink::default();
        let mut visited = Vec::new();

        let outcome = run_steps(3, &cancel, &mut sink, |index| visited.push(index));

        assert_eq!(outcome, JobOutcome::Completed);
        assert_eq!(visited, vec![0, 1, 2]);
        assert_eq!(
            sink.0.last(),
            Some(&Progress {
                completed: 3,
                total: 3
            })
        );
        assert_eq!(sink.0.len(), 3);
    }

    #[test]
    fn stops_before_the_next_step_when_cancelled() {
        let cancel = CancellationFlag::new();
        let mut sink = RecordingSink::default();
        let flag = cancel.clone();

        let outcome = run_steps(10, &cancel, &mut sink, |index| {
            if index == 3 {
                flag.cancel();
            }
        });

        assert_eq!(outcome, JobOutcome::Cancelled { completed: 4 });
        assert_eq!(sink.0.len(), 4);
    }

    #[test]
    fn already_cancelled_job_runs_no_step() {
        let cancel = CancellationFlag::new();
        cancel.cancel();
        let mut sink = RecordingSink::default();
        let mut steps = 0;

        let outcome = run_steps(5, &cancel, &mut sink, |_| steps += 1);

        assert_eq!(outcome, JobOutcome::Cancelled { completed: 0 });
        assert_eq!(steps, 0);
        assert_eq!(sink.0, Vec::<Progress>::new());
    }

    #[test]
    fn empty_job_completes_immediately() {
        let cancel = CancellationFlag::new();
        let mut sink = RecordingSink::default();

        let outcome = run_steps(0, &cancel, &mut sink, |_| {});

        assert_eq!(outcome, JobOutcome::Completed);
        assert_eq!(sink.0, Vec::<Progress>::new());
    }

    #[test]
    fn fraction_handles_zero_total_and_partial_progress() {
        let empty = Progress {
            completed: 0,
            total: 0,
        };
        let half = Progress {
            completed: 1,
            total: 2,
        };
        assert!((empty.fraction() - 1.0).abs() < f64::EPSILON);
        assert!((half.fraction() - 0.5).abs() < f64::EPSILON);
    }
}
