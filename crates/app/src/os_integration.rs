//! Probe for OS file-manager integration (TASK-M00-005, TASK-M00-006).
//!
//! Exercises what GPUI offers natively, without new dependencies or unsafe
//! code:
//! - drop files from the OS file manager onto the window (`ExternalPaths`),
//! - read file paths from the clipboard (`ClipboardEntry::ExternalPaths`),
//! - drag the received paths back out (`external_drag_payload`),
//! - write the received paths to the clipboard.
//!
//! The probe never creates, modifies or deletes files: it only reports paths
//! and offers paths it was given back to the OS. Whether the OS accepted a
//! drag-out or a clipboard write is checked manually in the file manager.

use std::collections::VecDeque;
use std::path::PathBuf;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::label::Label;
use gpui_kit::{
    AppContext, ClipboardEntry, ClipboardItem, Context, ExternalDragPayload, ExternalPaths,
    FileDragPaths, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div,
};
use tokio::runtime::Handle;

use crate::runtime::run_blocking;

/// Number of log lines kept.
const LOG_CAPACITY: usize = 12;
/// Number of paths listed in the log per event.
const LOGGED_PATHS: usize = 5;

/// Paths carried by an internal drag that may be promoted to a native drag.
#[derive(Debug, Clone)]
struct DraggedFiles(Vec<(PathBuf, bool)>);

/// Small view shown under the cursor while dragging inside the window.
struct DragPreview(String);

impl Render for DragPreview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(Label::new(self.0.clone()))
    }
}

/// Panel with a drop zone, a drag source and clipboard buttons.
pub struct OsIntegrationPanel {
    runtime: Handle,
    /// Last received paths, each with whether it is a directory.
    paths: Vec<(PathBuf, bool)>,
    log: VecDeque<String>,
}

impl OsIntegrationPanel {
    /// Creates an empty panel.
    #[must_use]
    pub fn new(runtime: Handle) -> Self {
        Self {
            runtime,
            paths: Vec::new(),
            log: VecDeque::with_capacity(LOG_CAPACITY),
        }
    }

    fn push_log(&mut self, line: String) {
        if self.log.len() == LOG_CAPACITY {
            self.log.pop_front();
        }
        self.log.push_back(line);
    }

    /// Records received paths and resolves whether each one is a directory
    /// off the UI thread.
    fn accept_paths(&mut self, source: &str, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.push_log(format!("{source}: {} path(s)", paths.len()));
        for path in paths.iter().take(LOGGED_PATHS) {
            self.push_log(format!("  {}", path.display()));
        }
        let resolved = run_blocking(&self.runtime, move || {
            paths
                .into_iter()
                .map(|path| {
                    // Do not follow the path further than a metadata query.
                    let is_dir = std::fs::metadata(&path).is_ok_and(|m| m.is_dir());
                    (path, is_dir)
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            if let Ok(entries) = resolved.await {
                let _ = this.update(cx, |panel, cx| {
                    panel.paths = entries;
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    fn paste_from_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            self.push_log("Clipboard: empty or unreadable".to_owned());
            cx.notify();
            return;
        };
        let paths = file_paths(item.entries());
        if paths.is_empty() {
            self.push_log(format!(
                "Clipboard: no file paths ({} other entries)",
                item.entries().len()
            ));
            cx.notify();
        } else {
            self.accept_paths("Clipboard", paths, cx);
        }
    }

    fn copy_to_clipboard(&mut self, cx: &mut Context<Self>) {
        if self.paths.is_empty() {
            self.push_log("Copy: nothing received yet".to_owned());
        } else {
            let paths = ExternalPaths(self.paths.iter().map(|(path, _)| path.clone()).collect());
            cx.write_to_clipboard(ClipboardItem::from(ClipboardEntry::ExternalPaths(paths)));
            self.push_log(format!(
                "Copy: offered {} path(s); paste in the file manager to verify",
                self.paths.len()
            ));
        }
        cx.notify();
    }
}

/// Extracts every file path from clipboard entries.
fn file_paths(entries: &[ClipboardEntry]) -> Vec<PathBuf> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().iter().cloned()),
            _ => None,
        })
        .flatten()
        .collect()
}

impl Render for OsIntegrationPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drop_zone = div()
            .id("drop-zone")
            .h_16()
            .flex()
            .items_center()
            .justify_center()
            .border_2()
            .border_color(cx.theme().border)
            .drag_over::<ExternalPaths>(|style, _, _, cx| style.border_color(cx.theme().primary))
            .on_drop(cx.listener(|panel, paths: &ExternalPaths, _, cx| {
                panel.accept_paths("Drop", paths.paths().to_vec(), cx);
            }))
            .child(Label::new("Drop files or folders here"));

        let source_label = if self.paths.is_empty() {
            "Drag source: drop or paste files first".to_owned()
        } else {
            format!("Drag me out: {} path(s)", self.paths.len())
        };
        let mut drag_source = div()
            .id("drag-source")
            .px_2()
            .py_1()
            .border_1()
            .border_color(cx.theme().border)
            .child(Label::new(source_label));
        if !self.paths.is_empty() {
            drag_source = drag_source
                .on_drag(DraggedFiles(self.paths.clone()), |files, _, _, cx| {
                    let text = format!("{} path(s)", files.0.len());
                    cx.new(|_| DragPreview(text))
                })
                .external_drag_payload(|files: &DraggedFiles, _, _| {
                    Some(ExternalDragPayload::Files(FileDragPaths::new(
                        files.0.iter().cloned(),
                    )))
                });
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Label::new("OS integration (TASK-M00-005/006)"))
            .child(drop_zone)
            .child(drag_source)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("paste-files").label("Paste files").on_click(
                            cx.listener(|panel, _, _, cx| panel.paste_from_clipboard(cx)),
                        ),
                    )
                    .child(
                        Button::new("copy-files")
                            .label("Copy files")
                            .on_click(cx.listener(|panel, _, _, cx| panel.copy_to_clipboard(cx))),
                    ),
            )
            .children(self.log.iter().map(|line| Label::new(line.clone())))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui_kit::{ClipboardEntry, ExternalPaths};

    use super::file_paths;

    #[test]
    fn extracts_paths_and_ignores_text() {
        let entries = vec![
            ClipboardEntry::from("plain text".to_owned()),
            ClipboardEntry::ExternalPaths(ExternalPaths(
                [PathBuf::from("a.txt"), PathBuf::from("dir")]
                    .into_iter()
                    .collect(),
            )),
        ];
        assert_eq!(
            file_paths(&entries),
            vec![PathBuf::from("a.txt"), PathBuf::from("dir")]
        );
    }

    #[test]
    fn text_only_clipboard_has_no_paths() {
        let entries = vec![ClipboardEntry::from("x".to_owned())];
        assert_eq!(file_paths(&entries), Vec::<PathBuf>::new());
    }
}
