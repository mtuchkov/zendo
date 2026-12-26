//! The t-digest of the writes of frames.
use super::{CENTROIDS, Digest, Duration, Minutes};
use crate::runtime::platform::digest;

/// The value at rank `q` that the centroids give: between the centers of two centroids, the
/// value goes on a line.
fn quantile(centroids: &[(f64, u64)], q: f64) -> f64 {
    let total: u64 = centroids.iter().map(|(_, count)| count).sum();
    let rank = q * total as f64;
    let mut before = 0.0;
    let centers: Vec<(f64, f64)> = centroids
        .iter()
        .map(|(mean, count)| {
            let center = before + *count as f64 / 2.0;
            before += *count as f64;
            (center, *mean)
        })
        .collect();
    let at = centers.partition_point(|(center, _)| *center < rank);
    match (
        at.checked_sub(1).map(|i| centers[i]),
        centers.get(at).copied(),
    ) {
        (Some((c0, m0)), Some((c1, m1))) => m0 + (m1 - m0) * (rank - c0) / (c1 - c0),
        (None, Some((_, mean))) | (Some((_, mean)), None) => mean,
        (None, None) => 0.0,
    }
}

/// The rank of `value` among `sorted`, from 0 to 1.
fn rank(sorted: &[f64], value: f64) -> f64 {
    sorted.partition_point(|v| *v < value) as f64 / sorted.len() as f64
}

/// Times of writes as a terminal gives them: most fast, a long tail of slow ones.
fn times(n: usize, seed: u64) -> Vec<f64> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let uniform = (state >> 11) as f64 / (1u64 << 53) as f64;
            // A log-normal time around 2 ms.
            2000.0 * (3.0 * (uniform - 0.5)).exp()
        })
        .collect()
}

// FRAME-9, FRAME-10: the digest of a minute of writes holds at most 100 centroids, each with its
// mean and its count, and the quantiles from p50 to p99.9 are within half a percentage point of
// rank.
#[test]
fn a_digest_keeps_the_quantiles_in_100_centroids() {
    let values = times(3600, 7);
    let mut digest = Digest::default();
    values.iter().for_each(|value| digest.add(*value));
    let centroids = digest.centroids();
    assert!(
        centroids.len() <= CENTROIDS,
        "{} centroids",
        centroids.len()
    );
    assert_eq!(
        centroids.iter().map(|(_, count)| count).sum::<u64>(),
        3600,
        "each write counts once"
    );
    assert!(
        centroids.windows(2).all(|pair| pair[0].0 <= pair[1].0),
        "the centroids are in order"
    );
    let mut sorted = values;
    sorted.sort_by(f64::total_cmp);
    for q in [0.5, 0.9, 0.99, 0.999] {
        let error = (rank(&sorted, quantile(&centroids, q)) - q).abs();
        assert!(error < 0.005, "q {q}: rank error {error}");
    }
}

// FRAME-9: the writes of one minute go to the telemetry as one record when the next minute has a
// write, and at the end; a minute with no write has no record.
#[test]
fn each_minute_with_writes_is_one_record() {
    let mut minutes = Minutes::default();
    assert!(
        minutes.add(10, Duration::from_micros(1500)).is_none(),
        "the minute goes on"
    );
    assert!(minutes.add(10, Duration::from_micros(2500)).is_none());
    let record = minutes
        .add(12, Duration::from_micros(700))
        .expect("the record of minute 10");
    assert_eq!(
        (record["kind"].as_str(), record["count"].as_u64()),
        (Some("frame_writes"), Some(2)),
        "{record}"
    );
    assert_eq!(
        record["minute"].as_str(),
        Some("1970-01-01T00:10:00+00:00"),
        "{record}"
    );
    assert_eq!(
        record["centroids"],
        serde_json::json!([[1500.0, 1], [2500.0, 1]]),
        "the mean in microseconds and the count"
    );
    let last = minutes.flush().expect("the record of minute 12");
    assert_eq!(last["count"].as_u64(), Some(1));
    assert!(minutes.flush().is_none(), "no write, no record");
}

// FRAME-10: also many writes in order of their times, the hardest order for the merge, keep at
// most 100 centroids.
#[test]
fn many_writes_keep_at_most_100_centroids() {
    let mut digest = Digest::default();
    (0..100_000).for_each(|n| digest.add(f64::from(n)));
    assert!(digest.centroids().len() <= CENTROIDS);
}

// FRAME-9 (S81-16): the interval of a digest is the minute of the clock: the seconds of one
// minute share it, and the next minute is another.
#[test]
fn the_interval_is_a_minute() {
    let at =
        |seconds: i64| digest::minute_of(chrono::DateTime::from_timestamp(seconds, 0).unwrap());
    assert_eq!((at(600), at(659), at(660)), (10, 10, 11));
}

// FRAME-9 (S81-19): the tick of a later minute sends the minute that ended; the tick of the same
// minute sends nothing.
#[test]
fn a_tick_sends_the_minute_that_ended() {
    let mut minutes = Minutes::default();
    assert!(minutes.add(10, Duration::from_millis(2)).is_none());
    assert!(minutes.tick(10).is_none(), "the minute runs");
    assert!(minutes.tick(11).is_some_and(|record| record["count"] == 1));
    assert!(minutes.tick(12).is_none(), "sent once");
}
