//! The stop of the writes when zendo ends by a panic (ADR 0044, FAIL-9): the hook of the panic
//! stops them as its first step, and from then on no write of user data or of a backup starts in
//! this process. A write that runs then ends with the process, and its backup stays (FAIL-7).
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

/// zendo ends by a panic.
static STOPPED: AtomicBool = AtomicBool::new(false);

/// No write starts from now on. Only the hook of a panic calls it: the process ends then.
pub(super) fn stop() {
    STOPPED.store(true, Ordering::SeqCst);
}

/// zendo ends by a panic: no command and no write starts.
pub(super) fn stopped() -> bool {
    STOPPED.load(Ordering::SeqCst)
}

/// The error of a write that would start while zendo ends by a panic.
pub(super) fn alive() -> io::Result<()> {
    refuse(stopped())
}

/// The error of a write that would start after the stop.
fn refuse(stopped: bool) -> io::Result<()> {
    match stopped {
        true => Err(io::Error::other(
            "zendo ends by a defect of its own: no write starts",
        )),
        false => Ok(()),
    }
}

#[cfg(test)]
#[path = "stop_tests.rs"]
mod tests;
