//! The terminal after a panic (FAIL-8). A panic of the loop gives the terminal back before the
//! failure is printed: the modes that `terminal_on` set go off, then the alternate screen and the
//! raw mode. A panic of another thread leaves the screen to the loop, which still draws: its text
//! is kept, and the end of the program prints it. So does a panic that a guard of the runtime
//! catches on the thread of the loop: the loop goes on and draws (COMMAND-10).
use std::cell::Cell;
use std::sync::{Arc, Mutex, PoisonError};

use super::modes::terminal_off;
use crate::runtime::frames::Given;
use std::{mem, panic, thread};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
#[cfg(not(test))]
use std::sync::LazyLock;

/// What the threads beside the loop said when they panicked.
static OTHERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The hook of a panic of the loop gave the terminal back and printed the failure: a second
/// leave of the alternate screen would put the cursor back above the failure, and the shell
/// would write over it.
static GAVE_BACK: AtomicBool = AtomicBool::new(false);

/// The terminal that the writer of the frames and the way back share (FAIL-8), through `given`: in
/// a test build each thread has its own.
#[cfg(not(test))]
static GIVEN: LazyLock<Given> = LazyLock::new(Default::default);

#[cfg(test)]
thread_local! {
    /// The terminal of the loop of a test of the library, on the thread of the test.
    static OWN_GIVEN: Given = Given::default();
}

thread_local! {
    /// How many works of a guard of the runtime run now on this thread: a panic in one of them
    /// does not end the loop, as the guard catches it (COMMAND-10).
    static GUARDED: Cell<usize> = const { Cell::new(0) };
}

/// Whether the hook of a panic gives the terminal back: only for a panic of the thread of the loop
/// `of_loop` that no guard catches, as the TUI ends then (FAIL-8). A panic of another thread, or
/// one in `guarded` works of a guard, leaves the terminal to the loop, which goes on (COMMAND-10).
fn gives_back(of_loop: thread::ThreadId, current: thread::ThreadId, guarded: usize) -> bool {
    current == of_loop && guarded == 0
}

/// The end of a guarded work, also by a panic: the count of the thread goes down.
struct Unguard;

impl Drop for Unguard {
    fn drop(&mut self) {
        GUARDED.with(|depth| depth.set(depth.get() - 1));
    }
}

/// How long the way back waits for a write of a frame in flight, when the writer holds the
/// terminal for each frame: a terminal that blocks does not keep the failure from the user. The
/// writer of a terminal of its own holds it for one write call that does not block (S81-1).
const WRITE_IN_FLIGHT: Duration = Duration::from_millis(500);

/// Gives the terminal back on each way out of the loop: its end, an error, and a panic.
pub struct Restore;

impl Restore {
    /// The terminal that the writer of the frames holds while it writes (FAIL-8). In a test of
    /// the library, the loop of each test runs on the thread of its test and has a terminal of
    /// its own: a write that a test leaves blocked holds no writer of a later test.
    pub fn given() -> Given {
        #[cfg(test)]
        return OWN_GIVEN.with(Arc::clone);
        #[cfg(not(test))]
        Arc::clone(&GIVEN)
    }

    /// The terminal of the writer goes back to the shell: the writer writes nothing more, and
    /// `restore` runs with the lock of the terminal, after a write in flight ends (FAIL-8). The
    /// terminal is the one of `given`, which the writer holds: in a test build that of the thread.
    pub(super) fn given_back(restore: impl FnOnce()) {
        let given = Self::given();
        let _terminal = given.give_back(WRITE_IN_FLIGHT);
        restore();
    }

    /// `work`, whose panic a guard of the runtime catches: on the thread of the loop the hook of
    /// the panic keeps its text as for another thread, and does not give the terminal back
    /// (COMMAND-10, FAIL-8). The hook runs before the guard catches the panic.
    pub(in crate::runtime) fn guarded<R>(work: impl FnOnce() -> R) -> R {
        GUARDED.with(|depth| depth.set(depth.get() + 1));
        let _unguard = Unguard;
        work()
    }

    /// How many guarded works run now on this thread.
    pub(in crate::runtime) fn depth() -> usize {
        GUARDED.with(Cell::get)
    }

    /// After `ratatui::init`, on the thread of the loop: the hook of ratatui, which leaves the
    /// raw mode and the alternate screen and prints, acts for a panic of this thread only, after
    /// the modes of zendo went off; a panic that a guard catches does not end the loop.
    pub fn arm() -> Self {
        let (of_loop, leave) = (thread::current().id(), panic::take_hook());
        panic::set_hook(Box::new(move |panic| {
            if gives_back(of_loop, thread::current().id(), Self::depth()) {
                GAVE_BACK.store(true, Ordering::SeqCst);
                // The writer of the frames writes nothing more, also after the unwind (S81-1).
                Self::given_back(|| {
                    terminal_off();
                    leave(panic);
                });
            } else {
                let thread = thread::current();
                let said = format!("the thread {} {panic}", thread.name().unwrap_or("with no name"));
                OTHERS.lock().unwrap_or_else(PoisonError::into_inner).push(said);
            }
        }));
        Self
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        if !GAVE_BACK.swap(true, Ordering::SeqCst) {
            Self::given_back(|| {
                terminal_off();
                ratatui::restore();
            });
        }
        // The screen of the shell is back: the failures of the other threads show on it.
        for said in mem::take(&mut *OTHERS.lock().unwrap_or_else(PoisonError::into_inner)) {
            eprintln!("zendo: {said}");
        }
    }
}

#[cfg(test)]
#[path = "terminal_panic_tests.rs"]
mod tests;
