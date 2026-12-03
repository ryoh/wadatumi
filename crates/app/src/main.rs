//! wadatumi application entry point.
//!
//! The app crate wires the layers together (dependency injection) and owns
//! the GUI. It must reach protocols and infrastructure only through the
//! ports and use cases of `wadatumi-core`; GUI code never calls network code
//! directly (see ADR 0001).
//!
//! Proof-of-concept stage B (TASK-M00-001): open a single window with
//! GPUI Kit to verify that the GUI stack builds and starts on each target OS.

use gpui_kit::component::label::Label;
use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, WindowOptions,
    application, assets, div, init, open_window,
};

/// Root view of the proof-of-concept window.
#[derive(Debug, Default)]
struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new(wadatumi_core::APP_NAME))
            .child(Label::new(env!("CARGO_PKG_VERSION")))
    }
}

fn main() {
    // Composition root placeholder: protocol and infrastructure adapters are
    // wired in here once the corresponding ports exist.
    let _ = (
        wadatumi_protocols::app_name(),
        wadatumi_infrastructure::app_name(),
    );

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        if let Err(error) = open_window(WindowOptions::default(), cx, |_window, cx| {
            cx.new(|_cx| RootView)
        }) {
            // No logging backend exists yet in the proof of concept; report the
            // failure on stderr and quit instead of leaving a windowless process.
            #[expect(
                clippy::print_stderr,
                reason = "no logging backend yet in the proof of concept"
            )]
            {
                eprintln!("failed to open the main window: {error}");
            }
            cx.quit();
        }
    });
}
