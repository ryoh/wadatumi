//! Bounded latency statistics for the proof-of-concept measurements.

use std::collections::VecDeque;
use std::time::Duration;

/// Keeps the most recent latency samples (bounded) and reports percentiles.
#[derive(Debug, Clone)]
pub struct LatencyStats {
    samples: VecDeque<Duration>,
    capacity: usize,
}

impl LatencyStats {
    /// Creates an empty collection keeping at most `capacity` samples.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity),
            capacity: capacity.max(1),
        }
    }

    /// Records a sample, dropping the oldest one when full.
    pub fn record(&mut self, sample: Duration) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
    }

    /// Number of samples kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Most recent sample.
    #[must_use]
    pub fn last(&self) -> Option<Duration> {
        self.samples.back().copied()
    }

    /// Median (nearest-rank 50th percentile).
    #[must_use]
    pub fn median(&self) -> Option<Duration> {
        self.percentile(50)
    }

    /// Nearest-rank 95th percentile.
    #[must_use]
    pub fn p95(&self) -> Option<Duration> {
        self.percentile(95)
    }

    /// Largest sample.
    #[must_use]
    pub fn max(&self) -> Option<Duration> {
        self.samples.iter().max().copied()
    }

    /// Nearest-rank percentile, `percent` in `1..=100`.
    fn percentile(&self, percent: usize) -> Option<Duration> {
        if self.samples.is_empty() {
            return None;
        }
        let mut sorted: Vec<_> = self.samples.iter().copied().collect();
        sorted.sort_unstable();
        let rank = (percent.clamp(1, 100) * sorted.len()).div_ceil(100);
        sorted.get(rank.saturating_sub(1)).copied()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::LatencyStats;

    fn ms(value: u64) -> Duration {
        Duration::from_millis(value)
    }

    #[test]
    fn empty_stats_report_nothing() {
        let stats = LatencyStats::new(10);
        assert_eq!(stats.len(), 0);
        assert_eq!(stats.last(), None);
        assert_eq!(stats.median(), None);
        assert_eq!(stats.p95(), None);
        assert_eq!(stats.max(), None);
    }

    #[test]
    fn percentiles_use_nearest_rank() {
        let mut stats = LatencyStats::new(100);
        for value in 1..=20 {
            stats.record(ms(value));
        }
        assert_eq!(stats.median(), Some(ms(10)));
        assert_eq!(stats.p95(), Some(ms(19)));
        assert_eq!(stats.max(), Some(ms(20)));
        assert_eq!(stats.last(), Some(ms(20)));
    }

    #[test]
    fn single_sample_is_every_percentile() {
        let mut stats = LatencyStats::new(4);
        stats.record(ms(7));
        assert_eq!(stats.median(), Some(ms(7)));
        assert_eq!(stats.p95(), Some(ms(7)));
    }

    #[test]
    fn oldest_samples_are_dropped_when_full() {
        let mut stats = LatencyStats::new(3);
        for value in [100, 1, 2, 3] {
            stats.record(ms(value));
        }
        assert_eq!(stats.len(), 3);
        assert_eq!(stats.max(), Some(ms(3)));
    }
}
