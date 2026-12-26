//! The threads and the channels of a test of base or of the core, whose clippy files forbid them
//! (ADR 0049): such a test starts a thread, takes its results or waits on its own only here.
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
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

/// A channel from the threads of a test to the test.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    mpsc::channel()
}

/// The next value of `rx`, or the timeout after `time`: a frame of a probe, never a wait for a
/// thread to get somewhere (AGENTS.md, Tests).
pub fn recv_timeout<T>(rx: &Receiver<T>, time: Duration) -> Result<T, RecvTimeoutError> {
    rx.recv_timeout(time)
}
