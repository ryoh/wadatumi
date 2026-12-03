//! Bridge between the Tokio runtime and the GUI (ADR 0010).
//!
//! Jobs run on Tokio's blocking pool so that the GPUI event loop never waits
//! on them. Progress travels over a bounded channel; when the GUI falls
//! behind, intermediate updates are dropped instead of blocking the job.
//! Tokio's `sync` primitives are executor-agnostic, so the GUI side awaits
//! them directly on the GPUI executor.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use tokio::runtime::{Builder, Handle, Runtime};
use tokio::sync::{mpsc, oneshot};
use wadatumi_core::job::{CancellationFlag, JobOutcome, Progress, ProgressSink, run_steps};

/// Capacity of the progress channel. Small on purpose: progress is only a
/// display hint and the latest value supersedes older ones.
pub const PROGRESS_CHANNEL_CAPACITY: usize = 16;

/// Builds the application's Tokio runtime with a fixed, small worker pool.
///
/// # Errors
/// Returns the I/O error reported by Tokio when the runtime cannot start.
pub fn build_runtime() -> io::Result<Runtime> {
    Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("wadatumi-worker")
        .enable_time()
        .build()
}

/// [`ProgressSink`] that forwards progress over a bounded channel without
/// ever blocking; updates that do not fit are counted and dropped.
#[derive(Debug)]
struct ChannelSink {
    sender: mpsc::Sender<Progress>,
    dropped: Arc<AtomicU64>,
}

impl ProgressSink for ChannelSink {
    fn report(&mut self, progress: Progress) {
        if self.sender.try_send(progress).is_err() {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Handle held by the GUI for one running job.
#[derive(Debug)]
pub struct JobHandle {
    /// Signal used to request cancellation.
    pub cancel: CancellationFlag,
    /// Progress updates; closed when the job ends.
    pub progress: mpsc::Receiver<Progress>,
    /// Final outcome of the job.
    pub outcome: oneshot::Receiver<JobOutcome>,
    /// Number of progress updates dropped because the GUI was behind.
    pub dropped_updates: Arc<AtomicU64>,
}

/// Starts a CPU-bound dummy job of `total` steps, each busy for `step_cost`,
/// on Tokio's blocking pool.
#[must_use]
pub fn spawn_dummy_job(runtime: &Handle, total: u64, step_cost: Duration) -> JobHandle {
    let (sender, progress) = mpsc::channel(PROGRESS_CHANNEL_CAPACITY);
    let (outcome_sender, outcome) = oneshot::channel();
    let cancel = CancellationFlag::new();
    let dropped_updates = Arc::new(AtomicU64::new(0));

    let job_cancel = cancel.clone();
    let mut sink = ChannelSink {
        sender,
        dropped: Arc::clone(&dropped_updates),
    };
    // The JoinHandle is not needed: the outcome is delivered over the oneshot
    // channel, and the task is not detached from cancellation.
    drop(runtime.spawn_blocking(move || {
        let result = run_steps(total, &job_cancel, &mut sink, |_| busy_for(step_cost));
        // The receiver may already be gone if the window was closed.
        let _ = outcome_sender.send(result);
    }));

    JobHandle {
        cancel,
        progress,
        outcome,
        dropped_updates,
    }
}

/// Runs `work` on Tokio's blocking pool and returns a receiver for its
/// result. The receiver can be awaited from the GPUI executor.
pub fn run_blocking<T, F>(runtime: &Handle, work: F) -> oneshot::Receiver<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (sender, receiver) = oneshot::channel();
    drop(runtime.spawn_blocking(move || {
        // The receiver may be gone if the caller lost interest.
        let _ = sender.send(work());
    }));
    receiver
}

/// Keeps the current thread busy for `duration` to simulate CPU work such as
/// hashing.
fn busy_for(duration: Duration) {
    let start = Instant::now();
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    while start.elapsed() < duration {
        state = std::hint::black_box(state.rotate_left(5) ^ 0x2545_F491_4F6C_DD1D);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use wadatumi_core::job::JobOutcome;

    use super::{PROGRESS_CHANNEL_CAPACITY, build_runtime, run_blocking, spawn_dummy_job};

    #[test]
    fn run_blocking_delivers_the_result() -> std::io::Result<()> {
        let runtime = build_runtime()?;
        let result = runtime.block_on(run_blocking(runtime.handle(), || 6 * 7));
        assert_eq!(result, Ok(42));
        Ok(())
    }

    #[test]
    fn job_completes_and_progress_channel_closes() -> std::io::Result<()> {
        let runtime = build_runtime()?;
        let mut job = spawn_dummy_job(runtime.handle(), 5, Duration::ZERO);

        let outcome = runtime.block_on(async {
            let mut last = None;
            while let Some(progress) = job.progress.recv().await {
                last = Some(progress);
            }
            (last, job.outcome.await)
        });

        assert_eq!(outcome.1, Ok(JobOutcome::Completed));
        // The final update may have been dropped only if the channel was full,
        // which cannot happen for 5 updates with this capacity.
        const { assert!(PROGRESS_CHANNEL_CAPACITY >= 5) };
        assert_eq!(outcome.0.map(|p| p.completed), Some(5));
        Ok(())
    }

    #[test]
    fn cancellation_stops_the_job_early() -> std::io::Result<()> {
        let runtime = build_runtime()?;
        let job = spawn_dummy_job(runtime.handle(), 10_000, Duration::from_millis(1));
        job.cancel.cancel();

        let outcome = runtime.block_on(job.outcome);

        assert!(
            matches!(outcome, Ok(JobOutcome::Cancelled { completed }) if completed < 10_000),
            "unexpected outcome: {outcome:?}"
        );
        Ok(())
    }

    #[test]
    fn slow_consumer_drops_updates_without_blocking_the_job() -> std::io::Result<()> {
        let runtime = build_runtime()?;
        // Nobody reads progress while the job runs: the job must still finish.
        let job = spawn_dummy_job(runtime.handle(), 1_000, Duration::ZERO);

        let outcome = runtime.block_on(job.outcome);

        assert_eq!(outcome, Ok(JobOutcome::Completed));
        let dropped = job
            .dropped_updates
            .load(std::sync::atomic::Ordering::Relaxed);
        assert_eq!(dropped, 1_000 - PROGRESS_CHANNEL_CAPACITY as u64);
        Ok(())
    }
}
