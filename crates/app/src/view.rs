//! Proof-of-concept root view (TASK-M00-001, TASK-M00-004).
//!
//! Shows the application name and version, a text input to check that typing
//! stays responsive, and controls for a dummy background job. A UI-thread
//! timer ticks every [`HEARTBEAT`] and records how late it fires; that delay
//! is the time the event loop was blocked, i.e. the UI response latency.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
};
use tokio::runtime::Handle;
use wadatumi_core::job::{CancellationFlag, JobOutcome, Progress};

use crate::runtime::spawn_dummy_job;

/// Interval of the UI heartbeat used to measure event-loop stalls.
const HEARTBEAT: Duration = Duration::from_millis(16);
/// Number of steps of the dummy job.
const JOB_STEPS: u64 = 2_000;
/// CPU time spent per step (total about 10 seconds).
const JOB_STEP_COST: Duration = Duration::from_millis(5);

/// State of the dummy job as shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobState {
    Idle,
    Running,
    Finished(JobOutcome),
}

/// Root view of the proof-of-concept window.
#[derive(Debug)]
pub struct RootView {
    runtime: Handle,
    input: Entity<InputState>,
    job_state: JobState,
    progress: Option<Progress>,
    cancel: Option<CancellationFlag>,
    dropped_updates: u64,
    /// Largest heartbeat delay observed since the last job started.
    max_ui_delay: Duration,
}

impl RootView {
    /// Creates the view and starts the UI heartbeat.
    pub fn new(runtime: Handle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        Self::start_heartbeat(cx);
        Self {
            runtime,
            input,
            job_state: JobState::Idle,
            progress: None,
            cancel: None,
            dropped_updates: 0,
            max_ui_delay: Duration::ZERO,
        }
    }

    /// Ticks every [`HEARTBEAT`] on the UI thread and records the lateness.
    fn start_heartbeat(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let scheduled = Instant::now();
                cx.background_executor().timer(HEARTBEAT).await;
                let delay = scheduled.elapsed().saturating_sub(HEARTBEAT);
                let alive = this.update(cx, |view, cx| {
                    if delay > view.max_ui_delay {
                        view.max_ui_delay = delay;
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn start_job(&mut self, cx: &mut Context<Self>) {
        if self.job_state == JobState::Running {
            return;
        }
        let job = spawn_dummy_job(&self.runtime, JOB_STEPS, JOB_STEP_COST);
        self.job_state = JobState::Running;
        self.progress = None;
        self.dropped_updates = 0;
        self.max_ui_delay = Duration::ZERO;
        self.cancel = Some(job.cancel.clone());
        let mut progress_rx = job.progress;
        let outcome_rx = job.outcome;
        let dropped = job.dropped_updates;

        cx.spawn(async move |this, cx| {
            while let Some(progress) = progress_rx.recv().await {
                let alive = this.update(cx, |view, cx| {
                    view.progress = Some(progress);
                    cx.notify();
                });
                if alive.is_err() {
                    return;
                }
            }
            let outcome = outcome_rx.await;
            let _ = this.update(cx, |view, cx| {
                view.job_state = match outcome {
                    Ok(outcome) => JobState::Finished(outcome),
                    // The worker vanished without reporting: treat as cancelled.
                    Err(_) => JobState::Finished(JobOutcome::Cancelled {
                        completed: view.progress.map_or(0, |p| p.completed),
                    }),
                };
                view.cancel = None;
                view.dropped_updates = dropped.load(Ordering::Relaxed);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn cancel_job(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = &self.cancel {
            cancel.cancel();
            cx.notify();
        }
    }

    fn status_text(&self) -> String {
        let progress = self.progress.map_or_else(
            || "0%".to_owned(),
            |p| format!("{:.1}% ({}/{})", p.fraction() * 100.0, p.completed, p.total),
        );
        match self.job_state {
            JobState::Idle => "Job: idle".to_owned(),
            JobState::Running => format!("Job: running {progress}"),
            JobState::Finished(JobOutcome::Completed) => {
                format!("Job: completed {progress}")
            }
            JobState::Finished(JobOutcome::Cancelled { completed }) => {
                format!("Job: cancelled after {completed} steps")
            }
        }
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.job_state == JobState::Running;
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new(wadatumi_core::APP_NAME))
            .child(Label::new(env!("CARGO_PKG_VERSION")))
            .child(div().w_96().child(Input::new(&self.input)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("start-job")
                            .primary()
                            .label("Start job")
                            .disabled(running)
                            .on_click(cx.listener(|view, _, _, cx| view.start_job(cx))),
                    )
                    .child(
                        Button::new("cancel-job")
                            .label("Cancel")
                            .disabled(!running)
                            .on_click(cx.listener(|view, _, _, cx| view.cancel_job(cx))),
                    ),
            )
            .child(Label::new(self.status_text()))
            .child(Label::new(format!(
                "Max UI delay: {} ms",
                self.max_ui_delay.as_millis()
            )))
            .child(Label::new(format!(
                "Dropped progress updates: {}",
                self.dropped_updates
            )))
    }
}
