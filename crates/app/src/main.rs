//! wadatumi application entry point.
//!
//! The app crate wires the layers together (dependency injection) and owns
//! the GUI. It must reach protocols and infrastructure only through the
//! ports and use cases of `wadatumi-core`; GUI code never calls network code
//! directly (see ADR 0001).
//!
//! Proof-of-concept stage B:
//! - TASK-M00-001: open a window with GPUI Kit.
//! - TASK-M00-003: a virtualized table of 100,000 entries with filtering.
//! - TASK-M00-004: run a CPU-bound job on Tokio while the GUI stays
//!   responsive, with bounded progress updates and cancellation.

mod file_table;
mod metrics;
mod os_integration;
mod runtime;
mod sample_data;
mod view;

use gpui_kit::{
    AppContext, Bounds, WindowBounds, WindowOptions, application, assets, init, open_window, px,
    size,
};

fn main() {
    // Composition root placeholder: protocol and infrastructure adapters are
    // wired in here once the corresponding ports exist.
    let _ = (
        wadatumi_protocols::app_name(),
        wadatumi_infrastructure::app_name(),
    );

    let tokio_runtime = match runtime::build_runtime() {
        Ok(runtime) => runtime,
        Err(error) => {
            report_fatal(&format!("failed to start the async runtime: {error}"));
            return;
        }
    };
    let handle = tokio_runtime.handle().clone();

    application().with_assets(assets::Assets).run(move |cx| {
        init(cx);

        // GPUI Kit leaves quitting to the application: quit when the last
        // window closes so that no background process is left behind.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.), px(800.)),
                cx,
            ))),
            ..WindowOptions::default()
        };
        if let Err(error) = open_window(options, cx, |window, cx| {
            cx.new(|cx| view::RootView::new(handle, window, cx))
        }) {
            report_fatal(&format!("failed to open the main window: {error}"));
            cx.quit();
        }
    });

    // Keep the runtime alive for the whole GUI session.
    drop(tokio_runtime);
}

/// Reports a fatal startup error. No logging backend exists yet in the proof
/// of concept, so the message goes to stderr.
fn report_fatal(message: &str) {
    #[expect(
        clippy::print_stderr,
        reason = "no logging backend yet in the proof of concept"
    )]
    {
        eprintln!("{message}");
    }
}
