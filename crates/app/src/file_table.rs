//! Virtualized file table backed by a core [`Listing`] (TASK-M00-003).
//!
//! Filtering and sorting run on Tokio's blocking pool; the table only keeps
//! the resulting row indices and renders the visible rows. A newer query
//! cancels the one in flight, and stale results are discarded.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::component::table::{Column, ColumnSort, TableDelegate, TableState};
use gpui_kit::{App, Context, IntoElement, SharedString, Window, px};
use tokio::runtime::Handle;
use wadatumi_core::job::CancellationFlag;
use wadatumi_core::listing::{Listing, ListingQuery, SortKey, SortOrder};

use crate::metrics::LatencyStats;
use crate::runtime::run_blocking;

/// Number of filter latency samples kept for the statistics.
const LATENCY_SAMPLES: usize = 1_000;

const COL_NAME: usize = 0;
const COL_KIND: usize = 1;
const COL_SIZE: usize = 2;
const COL_MODIFIED: usize = 3;

/// What triggered a query; decides where its latency is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QueryKind {
    Initial,
    Filter,
    Sort,
}

/// Measurements shown by the proof-of-concept UI.
#[derive(Debug, Clone)]
pub struct TableMetrics {
    /// Time to generate the listing and build its search keys.
    pub load: Option<Duration>,
    /// Time of the first query after loading.
    pub initial_query: Option<Duration>,
    /// Keystroke-to-result latency of filter queries.
    pub filter: LatencyStats,
    /// Latency of the last sort.
    pub last_sort: Option<Duration>,
    /// Queries superseded before they finished.
    pub superseded: u64,
}

/// Table delegate holding the listing and the rows currently displayed.
pub struct FileTableDelegate {
    runtime: Handle,
    listing: Option<Arc<Listing>>,
    rows: Vec<usize>,
    columns: Vec<Column>,
    query: ListingQuery,
    generation: u64,
    in_flight: Option<CancellationFlag>,
    metrics: TableMetrics,
}

impl FileTableDelegate {
    /// Creates an empty delegate; the table shows a loading view until
    /// [`Self::set_listing`] is called.
    #[must_use]
    pub fn new(runtime: Handle) -> Self {
        Self {
            runtime,
            listing: None,
            rows: Vec::new(),
            columns: vec![
                Column::new("name", "Name").width(px(360.)).ascending(),
                Column::new("kind", "Type").width(px(90.)),
                Column::new("size", "Size")
                    .width(px(110.))
                    .text_right()
                    .sortable(),
                Column::new("modified", "Modified (UTC)")
                    .width(px(170.))
                    .sortable(),
            ],
            query: ListingQuery {
                filter: String::new(),
                sort: Some((SortKey::Name, SortOrder::Ascending)),
            },
            generation: 0,
            in_flight: None,
            metrics: TableMetrics {
                load: None,
                initial_query: None,
                filter: LatencyStats::new(LATENCY_SAMPLES),
                last_sort: None,
                superseded: 0,
            },
        }
    }

    /// Total number of entries, if loaded.
    #[must_use]
    pub fn total(&self) -> Option<usize> {
        self.listing.as_ref().map(|listing| listing.len())
    }

    /// Number of rows currently displayed.
    #[must_use]
    pub fn shown(&self) -> usize {
        self.rows.len()
    }

    /// Measurements collected so far.
    #[must_use]
    pub fn metrics(&self) -> &TableMetrics {
        &self.metrics
    }

    /// Installs the listing and runs the first query.
    pub fn set_listing(
        &mut self,
        listing: Arc<Listing>,
        load: Duration,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.listing = Some(listing);
        self.metrics.load = Some(load);
        self.run_query(QueryKind::Initial, cx);
    }

    /// Changes the filter text and re-runs the query.
    pub fn set_filter(&mut self, filter: String, cx: &mut Context<TableState<Self>>) {
        if self.query.filter == filter {
            return;
        }
        self.query.filter = filter;
        self.run_query(QueryKind::Filter, cx);
    }

    fn run_query(&mut self, kind: QueryKind, cx: &mut Context<TableState<Self>>) {
        let Some(listing) = self.listing.clone() else {
            return;
        };
        if let Some(previous) = self.in_flight.take() {
            previous.cancel();
            self.metrics.superseded += 1;
        }
        self.generation += 1;
        let generation = self.generation;
        let cancel = CancellationFlag::new();
        self.in_flight = Some(cancel.clone());
        let query = self.query.clone();
        let started = Instant::now();
        let result = run_blocking(&self.runtime, move || listing.query(&query, &cancel));

        cx.spawn(async move |table, cx| {
            // A dropped sender or a cancelled query means a newer one exists.
            let Ok(Some(rows)) = result.await else {
                return;
            };
            let _ = table.update(cx, |table, cx| {
                let delegate = table.delegate_mut();
                if delegate.generation != generation {
                    return;
                }
                let elapsed = started.elapsed();
                delegate.in_flight = None;
                delegate.rows = rows;
                match kind {
                    QueryKind::Initial => delegate.metrics.initial_query = Some(elapsed),
                    QueryKind::Filter => delegate.metrics.filter.record(elapsed),
                    QueryKind::Sort => delegate.metrics.last_sort = Some(elapsed),
                }
                let has_rows = !delegate.rows.is_empty();
                if kind == QueryKind::Filter && has_rows {
                    table.scroll_to_row(0, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Text of a cell, shared by rendering, accessibility and export.
    fn text(&self, row_ix: usize, col_ix: usize) -> String {
        let Some(entry) = self
            .rows
            .get(row_ix)
            .and_then(|&index| self.listing.as_ref()?.entry(index))
        else {
            return String::new();
        };
        match col_ix {
            COL_NAME => entry.name.clone(),
            COL_KIND => if entry.is_dir { "Folder" } else { "File" }.to_owned(),
            COL_SIZE if entry.is_dir => String::new(),
            COL_SIZE => format_size(entry.size),
            COL_MODIFIED => format_timestamp(entry.modified),
            _ => String::new(),
        }
    }
}

impl TableDelegate for FileTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        self.columns
            .get(col_ix)
            .cloned()
            .unwrap_or_else(|| Column::new("unknown", ""))
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        let key = match col_ix {
            COL_NAME => SortKey::Name,
            COL_SIZE => SortKey::Size,
            COL_MODIFIED => SortKey::Modified,
            _ => return,
        };
        self.query.sort = match sort {
            ColumnSort::Ascending => Some((key, SortOrder::Ascending)),
            ColumnSort::Descending => Some((key, SortOrder::Descending)),
            ColumnSort::Default => None,
        };
        self.run_query(QueryKind::Sort, cx);
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        SharedString::from(self.text(row_ix, col_ix))
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _cx: &App) -> Option<SharedString> {
        Some(self.text(row_ix, col_ix).into())
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, _cx: &App) -> String {
        self.text(row_ix, col_ix)
    }

    fn loading(&self, _cx: &App) -> bool {
        self.listing.is_none()
    }
}

/// Formats a byte count with binary units, e.g. `1.5 MiB`.
#[must_use]
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "the value is only displayed with one decimal"
    )]
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// Formats Unix seconds as `YYYY-MM-DD HH:MM` in UTC.
#[must_use]
pub fn format_timestamp(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let secs_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        secs_of_day / 3_600,
        secs_of_day % 3_600 / 60
    )
}

/// Converts days since 1970-01-01 to a proleptic Gregorian date
/// (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::{format_size, format_timestamp};

    #[test]
    fn sizes_use_binary_units() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KiB");
        assert_eq!(format_size(1_572_864), "1.5 MiB");
        assert_eq!(format_size(1 << 30), "1.0 GiB");
    }

    #[test]
    fn timestamps_are_formatted_in_utc() {
        assert_eq!(format_timestamp(0), "1970-01-01 00:00");
        assert_eq!(format_timestamp(1_600_000_000), "2020-09-13 12:26");
        assert_eq!(format_timestamp(951_782_400), "2000-02-29 00:00");
        assert_eq!(format_timestamp(-1), "1969-12-31 23:59");
    }
}
