//! Helpers of the unit tests that are of no one module: the time of a message and the identity of
//! an app, with no runtime, so that the tests of the core do not name the runtime (CORE-8). The
//! folders of the tests are in `crate::test_folder`.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use crate::core::app::At;

/// The time now, for a message of a test.
pub(crate) fn now() -> At {
    at(Instant::now())
}

/// The time of `instant`, for a message of a test.
pub(crate) fn at(instant: Instant) -> At {
    At { instant, local: chrono::Local::now() }
}

/// A new identity of an app of a test, for `app::new::init`: no two apps of the process get the
/// same one, also beside the identities of the runtime, which count up from 1 (VIEW-6).
pub(crate) fn identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1 << 62);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The deadline of a wait of a test for another thread or process: far above its time, also on a
/// loaded machine.
pub(crate) const WITHIN: std::time::Duration = std::time::Duration::from_secs(30);

/// Waits until `done` holds, trying again each 10 ms, at most `WITHIN`; the failure names `what`.
pub(crate) fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + WITHIN;
    while !done() {
        assert!(Instant::now() < end, "not within {WITHIN:?}: {what}");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// A bound on the time of a run is a performance requirement (AGENTS.md, Tests): `run` runs at
/// most three times, one after the other, and the first run within its bounds counts. Each run
/// checks what does not hang on time itself, and returns what it found over a bound.
pub(crate) async fn within_three_runs<F: std::future::Future<Output = Result<(), String>>>(mut run: impl FnMut() -> F) {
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
pub(crate) fn over(what: &str, took: std::time::Duration, bound: std::time::Duration) -> Result<(), String> {
    (took < bound).then_some(()).ok_or_else(|| format!("{what}: {took:?}, the bound {bound:?}"))
}

/// A fake service or disk of a test that never answers in the time of a test: it answers only
/// after twice `WITHIN`.
pub(crate) fn never_answers() {
    std::thread::sleep(WITHIN * 2);
}

/// A point that a thread of a test reaches or a gate that a test opens: it can be a `static`, so
/// that a fake command (a function, not a closure) of one test finds it. Once set, it stays set.
pub(crate) struct Signal {
    set: std::sync::Mutex<bool>,
    changed: std::sync::Condvar,
}

impl Default for Signal {
    fn default() -> Self {
        Self::new()
    }
}

impl Signal {
    pub(crate) const fn new() -> Self {
        Self { set: std::sync::Mutex::new(false), changed: std::sync::Condvar::new() }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, bool> {
        self.set.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn set(&self) {
        *self.lock() = true;
        self.changed.notify_all();
    }

    /// Waits until the signal is set, at most `WITHIN`; the failure names `what`.
    pub(crate) fn wait(&self, what: &str) {
        assert!(self.set_within(WITHIN), "not within {WITHIN:?}: {what}");
    }

    /// Waits until the signal is set, at most `limit`: true when it is set. A held fake waits
    /// with twice `WITHIN`, so that a test that never opens its gate ends, and fails.
    pub(crate) fn set_within(&self, limit: std::time::Duration) -> bool {
        *self.changed.wait_timeout_while(self.lock(), limit, |set| !*set).unwrap_or_else(std::sync::PoisonError::into_inner).0
    }
}
