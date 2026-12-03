//! In-memory directory listing with filtering and sorting (REQ-FS-001).
//!
//! The listing is immutable once built and can be shared between threads, so
//! queries run off the UI thread. A query returns the indices of the matching
//! entries in display order; the UI renders only the visible rows.

use std::cmp::Ordering;

use crate::job::CancellationFlag;

/// How many entries are scanned between two cancellation checks.
const CANCEL_CHECK_INTERVAL: usize = 4_096;

/// One entry of a directory listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// File name without the parent path.
    pub name: String,
    /// Size in bytes (0 for directories).
    pub size: u64,
    /// Modification time in seconds since the Unix epoch (UTC).
    pub modified: i64,
    /// Whether the entry is a directory.
    pub is_dir: bool,
}

/// Column a listing can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// File name, case-insensitive.
    Name,
    /// Size in bytes.
    Size,
    /// Modification time.
    Modified,
}

/// Direction of a sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// Parameters of a listing query.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListingQuery {
    /// Case-insensitive substring the name must contain; empty matches all.
    pub filter: String,
    /// Sort to apply; `None` keeps the original order. Directories always
    /// come first when sorting.
    pub sort: Option<(SortKey, SortOrder)>,
}

/// Immutable listing with precomputed search keys.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    entries: Vec<FileEntry>,
    /// Lower-cased names, used for filtering and name sorting.
    folded: Vec<String>,
}

impl Listing {
    /// Builds a listing and precomputes the search keys.
    #[must_use]
    pub fn new(entries: Vec<FileEntry>) -> Self {
        let folded = entries.iter().map(|e| e.name.to_lowercase()).collect();
        Self { entries, folded }
    }

    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the listing has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entry at `index`, if any.
    #[must_use]
    pub fn entry(&self, index: usize) -> Option<&FileEntry> {
        self.entries.get(index)
    }

    /// Returns the indices of the entries matching `query`, in display
    /// order, or `None` if `cancel` was set while the query ran.
    #[must_use]
    pub fn query(&self, query: &ListingQuery, cancel: &CancellationFlag) -> Option<Vec<usize>> {
        let needle = query.filter.trim().to_lowercase();
        let mut rows = Vec::new();
        for (index, folded) in self.folded.iter().enumerate() {
            if index % CANCEL_CHECK_INTERVAL == 0 && cancel.is_cancelled() {
                return None;
            }
            if needle.is_empty() || folded.contains(&needle) {
                rows.push(index);
            }
        }
        if cancel.is_cancelled() {
            return None;
        }
        if let Some((key, order)) = query.sort {
            rows.sort_unstable_by(|&a, &b| self.compare(a, b, key, order));
        }
        Some(rows)
    }

    /// Orders two entries: directories first, then by `key` in `order`,
    /// then by name and index so that the result is deterministic.
    fn compare(&self, a: usize, b: usize, key: SortKey, order: SortOrder) -> Ordering {
        let (ea, eb) = (&self.entries[a], &self.entries[b]);
        let by_name = || {
            self.folded[a]
                .cmp(&self.folded[b])
                .then_with(|| ea.name.cmp(&eb.name))
        };
        let primary = match key {
            SortKey::Name => by_name(),
            SortKey::Size => ea.size.cmp(&eb.size).then_with(by_name),
            SortKey::Modified => ea.modified.cmp(&eb.modified).then_with(by_name),
        };
        let primary = match order {
            SortOrder::Ascending => primary,
            SortOrder::Descending => primary.reverse(),
        };
        eb.is_dir
            .cmp(&ea.is_dir)
            .then(primary)
            .then_with(|| a.cmp(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::{FileEntry, Listing, ListingQuery, SortKey, SortOrder};
    use crate::job::CancellationFlag;

    fn entry(name: &str, size: u64, modified: i64, is_dir: bool) -> FileEntry {
        FileEntry {
            name: name.to_owned(),
            size,
            modified,
            is_dir,
        }
    }

    fn sample() -> Listing {
        Listing::new(vec![
            entry("beta.txt", 30, 300, false),
            entry("Alpha.txt", 10, 200, false),
            entry("docs", 0, 100, true),
            entry("報告書.pdf", 20, 400, false),
            entry("alpha.log", 10, 500, false),
        ])
    }

    fn names(listing: &Listing, rows: &[usize]) -> Vec<String> {
        rows.iter()
            .filter_map(|&i| listing.entry(i).map(|e| e.name.clone()))
            .collect()
    }

    fn run(listing: &Listing, filter: &str, sort: Option<(SortKey, SortOrder)>) -> Vec<String> {
        let query = ListingQuery {
            filter: filter.to_owned(),
            sort,
        };
        let rows = listing
            .query(&query, &CancellationFlag::new())
            .unwrap_or_default();
        names(listing, &rows)
    }

    #[test]
    fn empty_filter_keeps_original_order() {
        let listing = sample();
        assert_eq!(
            run(&listing, "", None),
            ["beta.txt", "Alpha.txt", "docs", "報告書.pdf", "alpha.log"]
        );
    }

    #[test]
    fn filter_is_case_insensitive_and_trimmed() {
        let listing = sample();
        assert_eq!(run(&listing, "  ALPHA ", None), ["Alpha.txt", "alpha.log"]);
    }

    #[test]
    fn filter_matches_non_ascii_names() {
        let listing = sample();
        assert_eq!(run(&listing, "報告", None), ["報告書.pdf"]);
    }

    #[test]
    fn filter_without_match_returns_no_rows() {
        let listing = sample();
        assert_eq!(run(&listing, "zzz", None), Vec::<String>::new());
    }

    #[test]
    fn name_sort_puts_directories_first_and_ignores_case() {
        let listing = sample();
        assert_eq!(
            run(&listing, "", Some((SortKey::Name, SortOrder::Ascending))),
            ["docs", "alpha.log", "Alpha.txt", "beta.txt", "報告書.pdf"]
        );
    }

    #[test]
    fn descending_sort_keeps_directories_first() {
        let listing = sample();
        assert_eq!(
            run(&listing, "", Some((SortKey::Size, SortOrder::Descending))),
            ["docs", "beta.txt", "報告書.pdf", "Alpha.txt", "alpha.log"]
        );
    }

    #[test]
    fn modified_sort_orders_by_time() {
        let listing = sample();
        assert_eq!(
            run(
                &listing,
                "",
                Some((SortKey::Modified, SortOrder::Ascending))
            ),
            ["docs", "Alpha.txt", "beta.txt", "報告書.pdf", "alpha.log"]
        );
    }

    #[test]
    fn cancelled_query_returns_none() {
        let listing = sample();
        let cancel = CancellationFlag::new();
        cancel.cancel();
        assert_eq!(listing.query(&ListingQuery::default(), &cancel), None);
    }

    #[test]
    fn accessors_report_size_and_bounds() {
        let listing = sample();
        assert_eq!(listing.len(), 5);
        assert!(!listing.is_empty());
        assert_eq!(listing.entry(5), None);
        assert!(Listing::default().is_empty());
    }
}
