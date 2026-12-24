//! The threads of a test of base or of the core, whose clippy files forbid them (ADR 0049): such a
//! test starts a thread or waits on its own only here.
use std::thread;
use std::time::Duration;

/// Runs `job` on a thread of its own, which the test does not wait for.
pub fn spawn(job: impl FnOnce() + Send + 'static) {
    thread::spawn(job);
}

/// The thread of the test waits `time`: a gap of a probe, never a wait for another thread
/// (AGENTS.md, Tests).
pub fn sleep(time: Duration) {
    thread::sleep(time);
}
