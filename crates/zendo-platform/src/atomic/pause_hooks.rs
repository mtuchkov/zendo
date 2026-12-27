//! The hooks of the tests in the pauses of a lock (ADR 0049): the first pause of a thread can do
//! what the test set in place of its time (A3R-1), each pause of a thread counts (A3R-20), and a
//! test of the program above the platform can step a job at each pause (`pause_by`). Only the
//! tests turn them on; they name std only.
use std::cell::{self, RefCell};
use std::sync::RwLock;

thread_local! {
    /// What the next pause of this thread does in place of its time, once.
    static FIRST: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    /// The pauses of this thread between two tries of a lock.
    static PAUSES: cell::Cell<u32> = const { cell::Cell::new(0) };
}

/// What each pause of a lock asks in a test of the program above the platform: true when a step
/// of the test ran in its place (`testing::waits::paused_by_test`).
static PAUSED_BY: RwLock<Option<fn() -> bool>> = RwLock::new(None);

/// One pause of this thread: it counts, and true when a hook of the test took its place.
pub(super) fn paused() -> bool {
    PAUSES.with(|n| n.set(n.get() + 1));
    if let Some(wait) = FIRST.with(|w| w.borrow_mut().take()) {
        wait();
        return true;
    }
    PAUSED_BY.read().unwrap().is_some_and(|paused| paused())
}

/// Each pause of a lock asks `paused` from now on, in this test process: a test of the program
/// steps a job that waits for a lock (ADR 0049).
pub fn pause_by(paused: fn() -> bool) {
    *PAUSED_BY.write().unwrap() = Some(paused);
}

/// The next pause of this thread between two tries of a lock runs `wait` in place of its time:
/// a test lets a second holder go when this thread met its lock, not after a time.
pub fn on_first_pause(wait: impl FnOnce() + 'static) {
    FIRST.with(|w| *w.borrow_mut() = Some(Box::new(wait)));
}

/// The pauses of this thread between two tries of a lock so far.
pub fn pauses() -> u32 {
    PAUSES.with(cell::Cell::get)
}
