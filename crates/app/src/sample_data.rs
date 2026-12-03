//! Deterministic synthetic directory listings for the proof of concept
//! (TASK-M00-003). No file system or network access is involved.

use wadatumi_core::listing::FileEntry;

/// Every n-th entry is a directory.
const DIRECTORY_INTERVAL: usize = 50;
/// File name stems, mixing ASCII and Japanese to exercise text shaping.
const STEMS: [&str; 10] = [
    "report",
    "photo",
    "backup",
    "index",
    "style",
    "報告書",
    "写真",
    "データ",
    "議事録",
    "設定",
];
/// File extensions.
const EXTENSIONS: [&str; 10] = [
    "txt", "jpg", "png", "html", "css", "js", "pdf", "zip", "log", "md",
];
/// Earliest modification time (2020-09-13 UTC).
const BASE_TIME: i64 = 1_600_000_000;
/// Span of modification times (about 6 years).
const TIME_SPAN: u64 = 200_000_000;

/// Small xorshift generator: deterministic and dependency-free. Not for
/// anything security related.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        let len = u64::try_from(items.len()).unwrap_or(1).max(1);
        let index = usize::try_from(self.next() % len).unwrap_or(0);
        items.get(index).copied().unwrap_or_default()
    }
}

/// Generates `count` entries from `seed`. The same arguments always produce
/// the same listing.
#[must_use]
pub fn generate_entries(count: usize, seed: u64) -> Vec<FileEntry> {
    // xorshift must not start from zero.
    let mut rng = XorShift(seed | 1);
    (0..count)
        .map(|index| {
            let modified = BASE_TIME.saturating_add_unsigned(rng.next() % TIME_SPAN);
            if index % DIRECTORY_INTERVAL == 0 {
                FileEntry {
                    name: format!("folder_{index:06}"),
                    size: 0,
                    modified,
                    is_dir: true,
                }
            } else {
                let stem = rng.pick(&STEMS);
                let extension = rng.pick(&EXTENSIONS);
                // Skewed sizes: mostly small files, a few up to 1 GiB.
                let size = rng.next() % (1_u64 << (rng.next() % 31));
                FileEntry {
                    name: format!("{stem}_{index:06}.{extension}"),
                    size,
                    modified,
                    is_dir: false,
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::generate_entries;

    #[test]
    fn generation_is_deterministic() {
        assert_eq!(generate_entries(100, 7), generate_entries(100, 7));
    }

    #[test]
    fn generates_requested_count_with_unique_names() {
        let entries = generate_entries(1_000, 7);
        assert_eq!(entries.len(), 1_000);
        let mut names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 1_000);
    }

    #[test]
    fn directories_have_zero_size() {
        let entries = generate_entries(200, 7);
        assert_eq!(entries.iter().filter(|e| e.is_dir).count(), 4);
        assert!(entries.iter().filter(|e| e.is_dir).all(|e| e.size == 0));
    }
}
