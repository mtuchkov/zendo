//! Helpers of the unit tests that are of no one module and name no module of zendo: the identity of
//! an app, with no runtime, so that the tests of the core do not name the runtime (CORE-8), the
//! rule of three runs for a bound on the time of a run, which times a pure function too, and the
//! wait of a thread for a CPU, the clock of a test, and the seed of the property tests. The time of
//! a message of a test is built in `core::times` from this clock. The threads that a test of base
//! starts are in `host`, the reads of the sources by a test of the core in `files`, and the
//! terminal of a test of a view of base or of the core in `screen`. The waits of a test for another
//! thread or process are in `waits`, which no test of the core names
//! (`crates/zendo-checks/tests/governance/tea_rules/source.rs`). The folders of the tests are in
//! `crate::test_folder`.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs};

use std::future::Future;

/// The clock now, for the time of a message of a test: its instant and its calendar time. The core
/// reads no clock, also in a test (CORE-1): `core::times` builds the time from these values.
pub fn clock() -> (Instant, chrono::DateTime<chrono::Local>) {
    (Instant::now(), chrono::Local::now())
}

/// The instant now, for a test of base or of the core, whose clippy file forbids the clock: a start
/// of a measure, or the time of a model of a test.
pub fn now() -> Instant {
    Instant::now()
}

/// The time since `start`, for a measure of a test of base or of the core.
pub fn since(start: Instant) -> Duration {
    start.elapsed()
}

/// The seed of the property tests: `PROPTEST_SEED` when set, else a fixed one, so that a failure
/// runs again with the same cases.
pub fn proptest_seed() -> u64 {
    env::var("PROPTEST_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(0x5eed)
}

/// A new identity of an app of a test, for `app::new::init`: no two apps of the process get the
/// same one, also beside the identities of the runtime, which count up from 1 (VIEW-6).
pub fn identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1 << 62);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// WHERE a test checks a bound on the time of a run, it runs the timed work at most three times
/// (AGENTS.md, Tests): `run` runs one after the other, and the first run within its bounds counts.
/// Each run checks what does not hang on time itself, and returns what it found over a bound.
pub async fn within_three_runs<F: Future<Output = Result<(), String>>>(mut run: impl FnMut() -> F) {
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
pub fn within_three_runs_now(mut run: impl FnMut() -> Result<(), String>) {
    let over: Vec<String> = (0..3).map_while(|_| run().err()).collect();
    assert!(over.len() < 3, "no run within its bounds: {over:#?}");
}

/// The error of a run over the bound `bound`, named `what`: none within it.
pub fn over(what: &str, took: Duration, bound: Duration) -> Result<(), String> {
    (took < bound)
        .then_some(())
        .ok_or_else(|| format!("{what}: {took:?}, the bound {bound:?}"))
}

/// The time that this thread waited for a CPU since it started, as Linux counts it; none where
/// the system does not tell it. A test that times work on the CPU leaves this wait out.
pub fn stalled() -> Duration {
    wait_of(&fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default())
}

/// The wait for a CPU in the schedule statistics of a thread: the second number, in
/// nanoseconds, after the time on the CPU.
pub fn wait_of(text: &str) -> Duration {
    Duration::from_nanos(
        text.split_whitespace()
            .nth(1)
            .and_then(|wait| wait.parse().ok())
            .unwrap_or(0),
    )
}

pub mod files;
pub mod host;
pub mod screen;
pub mod waits;
