//! Proof-of-concept root view (TASK-M00-001, -003, -004, -007).
//!
//! - A virtualized table of [`LISTING_SIZE`] synthetic entries with a filter
//!   box; filter latency (keystroke to result) is shown as median and p95.
//! - Controls for a dummy CPU-bound background job.
//! - A single-line filter and a multi-line notes field for checking Japanese
//!   IME composition, with the committed text echoed outside the inputs.
//! - A UI-thread timer ticks every [`HEARTBEAT`] and records how late it
//!   fires; that delay is the time the event loop was blocked.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::label::Label;
use gpui_kit::component::table::{DataTable, TableState};
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div,
};
use tokio::runtime::Handle;
use wadatumi_core::job::{CancellationFlag, JobOutcome, Progress};
use wadatumi_core::listing::Listing;

use crate::file_table::FileTableDelegate;
use crate::os_integration::OsIntegrationPanel;
use crate::runtime::{run_blocking, spawn_dummy_job};
use crate::sample_data::generate_entries;

/// Interval of the UI heartbeat used to measure event-loop stalls.
const HEARTBEAT: Duration = Duration::from_millis(16);
/// Number of steps of the dummy job.
const JOB_STEPS: u64 = 2_000;
/// CPU time spent per step (total about 10 seconds).
const JOB_STEP_COST: Duration = Duration::from_millis(5);
/// Number of synthetic entries in the listing (REQ-PERF-003).
const LISTING_SIZE: usize = 100_000;
/// Seed of the synthetic listing, fixed for reproducible measurements.
const LISTING_SEED: u64 = 0x5EED_2026;

/// State of the dummy job as shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobState {
    Idle,
    Running,
    Finished(JobOutcome),
}

/// Root view of the proof-of-concept window.
pub struct RootView {
    runtime: Handle,
    filter: Entity<InputState>,
    /// Multi-line input used to check IME composition at different caret
    /// positions (TASK-M00-007).
    notes: Entity<TextareaState>,
    /// Drag-and-drop and clipboard probe (TASK-M00-005/006).
    os_panel: Entity<OsIntegrationPanel>,
    table: Entity<TableState<FileTableDelegate>>,
    job_state: JobState,
    progress: Option<Progress>,
    cancel: Option<CancellationFlag>,
    dropped_updates: u64,
    /// Largest heartbeat delay observed since the last reset.
    max_ui_delay: Duration,
    _subscriptions: Vec<Subscription>,
}

impl RootView {
    /// Creates the view, starts the UI heartbeat and loads the listing in
    /// the background.
    pub fn new(runtime: Handle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter by name"));
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(5)
                .placeholder("IME test: type Japanese on several lines")
        });
        let os_panel = cx.new(|_| OsIntegrationPanel::new(runtime.clone()));
        let delegate = FileTableDelegate::new(runtime.clone());
        let table = cx.new(|cx| TableState::new(delegate, window, cx));

        let subscriptions = vec![
            cx.subscribe(&filter, |view, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let text = input.read(cx).value().to_string();
                    view.table
                        .update(cx, |table, cx| table.delegate_mut().set_filter(text, cx));
                }
            }),
            // Re-render the statistics whenever the table changes.
            cx.observe(&table, |_, _, cx| cx.notify()),
            // Re-render the committed-text echo whenever the notes change.
            cx.observe(&notes, |_, _, cx| cx.notify()),
        ];

        Self::start_heartbeat(cx);
        Self::load_listing(&runtime, &table, cx);

        Self {
            runtime,
            filter,
            notes,
            os_panel,
            table,
            job_state: JobState::Idle,
            progress: None,
            cancel: None,
            dropped_updates: 0,
            max_ui_delay: Duration::ZERO,
            _subscriptions: subscriptions,
        }
    }

    /// Generates the synthetic listing off the UI thread and installs it.
    fn load_listing(
        runtime: &Handle,
        table: &Entity<TableState<FileTableDelegate>>,
        cx: &mut Context<Self>,
    ) {
        let loaded = run_blocking(runtime, || {
            let started = Instant::now();
            let listing = Listing::new(generate_entries(LISTING_SIZE, LISTING_SEED));
            (Arc::new(listing), started.elapsed())
        });
        let table = table.downgrade();
        cx.spawn(async move |_, cx| {
            if let Ok((listing, elapsed)) = loaded.await {
                let _ = table.update(cx, |table, cx| {
                    table.delegate_mut().set_listing(listing, elapsed, cx);
                });
            }
        })
        .detach();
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

    fn reset_ui_delay(&mut self, cx: &mut Context<Self>) {
        self.max_ui_delay = Duration::ZERO;
        cx.notify();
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

    fn job_status_text(&self) -> String {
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

    fn listing_status_text(&self, cx: &Context<Self>) -> String {
        let delegate = self.table.read(cx).delegate();
        let Some(total) = delegate.total() else {
            return "Loading listing…".to_owned();
        };
        let metrics = delegate.metrics();
        let filter = &metrics.filter;
        format!(
            "Rows {}/{} | load {} | first query {} | filter last {} median {} p95 {} max {} (n={}) | sort {} | superseded {}",
            delegate.shown(),
            total,
            millis(metrics.load),
            millis(metrics.initial_query),
            millis(filter.last()),
            millis(filter.median()),
            millis(filter.p95()),
            millis(filter.max()),
            filter.len(),
            millis(metrics.last_sort),
            metrics.superseded,
        )
    }
}

/// Describes committed text for the IME check: character count, line count
/// and the text itself (truncated), so a commit is visible outside the input.
fn committed_text_summary(label: &str, text: &str) -> String {
    const PREVIEW_CHARS: usize = 40;
    let chars = text.chars().count();
    let lines = text.lines().count().max(usize::from(!text.is_empty()));
    let mut preview: String = text
        .chars()
        .take(PREVIEW_CHARS)
        .map(|c| if c == '\n' { '⏎' } else { c })
        .collect();
    if chars > PREVIEW_CHARS {
        preview.push('…');
    }
    format!("{label}: {chars} chars, {lines} lines \"{preview}\"")
}

/// Formats an optional duration in milliseconds, `-` when absent.
fn millis(duration: Option<Duration>) -> String {
    duration.map_or_else(
        || "-".to_owned(),
        |d| format!("{:.1} ms", d.as_secs_f64() * 1_000.0),
    )
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.job_state == JobState::Running;
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_2()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(Label::new(format!(
                        "{} {}",
                        wadatumi_core::APP_NAME,
                        env!("CARGO_PKG_VERSION")
                    )))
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
                    )
                    .child(Label::new(self.job_status_text()))
                    .child(Label::new(format!(
                        "Dropped progress updates: {}",
                        self.dropped_updates
                    )))
                    .child(Label::new(format!(
                        "Max UI delay: {} ms",
                        self.max_ui_delay.as_millis()
                    )))
                    .child(
                        Button::new("reset-ui-delay")
                            .label("Reset delay")
                            .on_click(cx.listener(|view, _, _, cx| view.reset_ui_delay(cx))),
                    )
                    .child(
                        // Window managers without server-side decorations
                        // (e.g. WSLg) show no close button: offer one here.
                        Button::new("quit")
                            .label("Quit")
                            .on_click(|_, _, cx| cx.quit()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().w_80().child(Input::new(&self.filter)))
                    .child(Label::new(self.listing_status_text(cx))),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(DataTable::new(&self.table).stripe(true)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w_80()
                            .gap_2()
                            .child(Label::new("IME test (TASK-M00-007)"))
                            .child(Textarea::new(&self.notes))
                            .child(Label::new(committed_text_summary(
                                "Notes",
                                &self.notes.read(cx).value(),
                            )))
                            .child(Label::new(committed_text_summary(
                                "Filter",
                                &self.filter.read(cx).value(),
                            )))
                            .child(self.os_panel.clone()),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::committed_text_summary;

    #[test]
    fn empty_text_has_no_lines() {
        assert_eq!(
            committed_text_summary("Notes", ""),
            "Notes: 0 chars, 0 lines \"\""
        );
    }

    #[test]
    fn counts_characters_not_bytes_and_marks_newlines() {
        assert_eq!(
            committed_text_summary("Notes", "日本語\n入力"),
            "Notes: 6 chars, 2 lines \"日本語⏎入力\""
        );
    }

    #[test]
    fn long_text_is_truncated() {
        let text = "あ".repeat(45);
        let summary = committed_text_summary("Filter", &text);
        assert!(summary.starts_with("Filter: 45 chars, 1 lines"));
        assert!(summary.ends_with("…\""));
    }
}
