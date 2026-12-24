//! Helpers of the unit tests that are of no one module: the time of a message and the identity of
//! an app, with no runtime, so that the tests of the core do not name the runtime (CORE-8), and
//! the rule of three runs for a bound on the time of a run, which times a pure function too. The
//! waits of a test for another thread or process are in `waits`, which no test of the core names
//! (`tests/governance/core_source.rs`). The folders of the tests are in `crate::test_folder`.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::core::app::At;
use std::future::Future;

/// The time now, for a message of a test.
pub(crate) fn now() -> At {
    at(Instant::now())
}

/// The time of `instant`, for a message of a test.
pub(crate) fn at(instant: Instant) -> At {
    At {
        instant,
        local: chrono::Local::now(),
    }
}

/// A time for a test that needs a date: its calendar time is noon of `day` in the local zone, and
/// its instant is the instant of now.
pub(crate) fn noon(day: chrono::NaiveDate) -> At {
    let noon = day
        .and_hms_opt(12, 0, 0)
        .and_then(|t| t.and_local_timezone(chrono::Local).single());
    At {
        local: noon.expect("noon of a day is a local time"),
        ..now()
    }
}

/// A new identity of an app of a test, for `app::new::init`: no two apps of the process get the
/// same one, also beside the identities of the runtime, which count up from 1 (VIEW-6).
pub(crate) fn identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1 << 62);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// WHERE a test checks a bound on the time of a run, it runs the timed work at most three times
/// (AGENTS.md, Tests): `run` runs one after the other, and the first run within its bounds counts.
/// Each run checks what does not hang on time itself, and returns what it found over a bound.
pub(crate) async fn within_three_runs<F: Future<Output = Result<(), String>>>(
    mut run: impl FnMut() -> F,
) {
    let mut over = Vec::new();
    for _ in 0..3 {
        match run().await {
            Ok(()) => return,
            Err(found) => over.push(found),
        }
    }
    panic!("no run within its bounds: {over:#?}");
}

/// `within_three_runs` for a run with no `await`.
pub(crate) fn within_three_runs_now(mut run: impl FnMut() -> Result<(), String>) {
    let over: Vec<String> = (0..3).map_while(|_| run().err()).collect();
    assert!(over.len() < 3, "no run within its bounds: {over:#?}");
}

/// The error of a run over the bound `bound`, named `what`: none within it.
pub(crate) fn over(what: &str, took: Duration, bound: Duration) -> Result<(), String> {
    (took < bound)
        .then_some(())
        .ok_or_else(|| format!("{what}: {took:?}, the bound {bound:?}"))
}

/// The time that this thread waited for a CPU since it started, as Linux counts it; none where
/// the system does not tell it. A test that times work on the CPU leaves this wait out.
pub(crate) fn stalled() -> Duration {
    wait_of(&fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default())
}

/// The wait for a CPU in the schedule statistics of a thread: the second number, in
/// nanoseconds, after the time on the CPU.
pub(crate) fn wait_of(text: &str) -> Duration {
    Duration::from_nanos(
        text.split_whitespace()
            .nth(1)
            .and_then(|wait| wait.parse().ok())
            .unwrap_or(0),
    )
}

#[cfg(test)]
pub(crate) mod waits;
