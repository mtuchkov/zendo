//! The times of the writes of frames in a t-digest for each minute (FRAME-9, FRAME-10). A record
//! for each frame is too much for the telemetry; a digest needs no choice of buckets, and an
//! analytics service can join the digests of many minutes and read the quantiles later.
use std::f64::consts::PI;
use std::mem;
use std::time::Duration;

/// The most centroids of a digest (FRAME-10).
pub const CENTROIDS: usize = 100;
/// The compression of the scale function k1, whose values span `DELTA / 2`. Two neighbour
/// centroids span more than 1 together, or they would have merged: so a digest has at most
/// `DELTA + 1` centroids, within `CENTROIDS` (FRAME-10).
const DELTA: f64 = 98.0;
/// The values that wait before they go into the centroids.
const BUFFER: usize = 500;

/// A merging t-digest: centroids in order of their means, each with its count.
#[derive(Clone, Debug, Default)]
pub struct Digest {
    centroids: Vec<(f64, u64)>,
    buffer: Vec<f64>,
}

impl Digest {
    /// One more value.
    pub fn add(&mut self, value: f64) {
        self.buffer.push(value);
        if self.buffer.len() >= BUFFER {
            self.compress();
        }
    }

    /// The centroids of all the values: each with its mean and its count, at most `CENTROIDS`.
    pub fn centroids(&mut self) -> Vec<(f64, u64)> {
        self.compress();
        self.centroids.clone()
    }

    /// The number of values.
    pub fn count(&self) -> u64 {
        self.centroids.iter().map(|(_, count)| count).sum::<u64>() + self.buffer.len() as u64
    }

    /// The values that wait go into the centroids: neighbours merge while the scale function
    /// k1 grows by at most 1 over the merged centroid, so the tails keep small centroids.
    fn compress(&mut self) {
        let mut all: Vec<(f64, u64)> = mem::take(&mut self.centroids);
        all.extend(self.buffer.drain(..).map(|value| (value, 1)));
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total = all.iter().map(|(_, count)| count).sum::<u64>() as f64;
        let k = |q: f64| DELTA / (2.0 * PI) * (2.0 * q - 1.0).clamp(-1.0, 1.0).asin();
        let mut before = 0.0;
        for (mean, count) in all {
            match self.centroids.last_mut() {
                Some(last)
                    if k((before + (last.1 + count) as f64) / total) - k(before / total) <= 1.0 =>
                {
                    last.0 += (mean - last.0) * count as f64 / (last.1 + count) as f64;
                    last.1 += count;
                }
                last => {
                    before += last.map_or(0.0, |last| last.1 as f64);
                    self.centroids.push((mean, count));
                }
            }
        }
    }
}

/// The minute of `now` since the epoch: the interval of a digest (FRAME-9).
pub fn minute_of(now: chrono::DateTime<chrono::Utc>) -> i64 {
    now.timestamp().div_euclid(60)
}

/// The digest of the writes of the minute that has them now.
#[derive(Default)]
pub struct Minutes {
    minute: Option<i64>,
    digest: Digest,
}

impl Minutes {
    /// A write that took `took` in minute `minute` since the epoch: the record of the minute
    /// before, when it had writes.
    pub fn add(&mut self, minute: i64, took: Duration) -> Option<serde_json::Value> {
        let record = (self.minute != Some(minute))
            .then(|| self.flush())
            .flatten();
        self.minute = Some(minute);
        self.digest.add(took.as_micros() as f64);
        record
    }

    /// The time is in minute `minute`: the record of a minute before it that has writes, so that
    /// an idle minute does not wait for the next write (S81-19).
    pub fn tick(&mut self, minute: i64) -> Option<serde_json::Value> {
        self.minute
            .is_some_and(|current| current < minute)
            .then(|| self.flush())
            .flatten()
    }

    /// The end of the minute that has writes; none while no minute has one.
    pub fn ends(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.minute
            .and_then(|minute| chrono::DateTime::from_timestamp((minute + 1) * 60, 0))
    }

    /// The record of the minute that has writes: its start, the count, and the centroids, each
    /// with its mean in microseconds and its count (FRAME-10). Nothing for no write.
    pub fn flush(&mut self) -> Option<serde_json::Value> {
        let minute = self.minute.take()?;
        let mut digest = mem::take(&mut self.digest);
        let start = chrono::DateTime::from_timestamp(minute * 60, 0).unwrap_or_default();
        let centroids: Vec<serde_json::Value> = digest
            .centroids()
            .into_iter()
            .map(|(mean, count)| serde_json::json!([mean, count]))
            .collect();
        Some(
            serde_json::json!({ "kind": "frame_writes", "minute": start.to_rfc3339(), "count": digest.count(), "centroids": centroids }),
        )
    }
}

#[cfg(test)]
#[path = "digest_tests.rs"]
mod tests;
