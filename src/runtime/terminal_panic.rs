//! The terminal after a panic (FAIL-8). A panic of the loop gives the terminal back before the
//! failure is printed: the modes that `terminal_on` set go off, then the alternate screen and the
//! raw mode. A panic of another thread leaves the screen to the loop, which still draws: its text
//! is kept, and the end of the program prints it.
use std::sync::Mutex;

use super::modes::terminal_off;

/// What the threads beside the loop said when they panicked.
static OTHERS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The hook of a panic of the loop gave the terminal back and printed the failure: a second
/// leave of the alternate screen would put the cursor back above the failure, and the shell
/// would write over it.
static GAVE_BACK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The terminal that the writer of the frames and the way back share (FAIL-8), through `given`: in
/// a test build each thread has its own.
#[cfg(not(test))]
static GIVEN: std::sync::LazyLock<crate::runtime::frames::Given> = std::sync::LazyLock::new(Default::default);

#[cfg(test)]
thread_local! {
    /// The terminal of the loop of a test of the library, on the thread of the test.
    static OWN_GIVEN: crate::runtime::frames::Given = crate::runtime::frames::Given::default();
}

/// How long the way back waits for a write of a frame in flight, when the writer holds the
/// terminal for each frame: a terminal that blocks does not keep the failure from the user. The
/// writer of a terminal of its own holds it for one write call that does not block (S81-1).
const WRITE_IN_FLIGHT: std::time::Duration = std::time::Duration::from_millis(500);

/// Gives the terminal back on each way out of the loop: its end, an error, and a panic.
pub struct Restore;

impl Restore {
    /// The terminal that the writer of the frames holds while it writes (FAIL-8). In a test of
    /// the library, the loop of each test runs on the thread of its test and has a terminal of
    /// its own: a write that a test leaves blocked holds no writer of a later test.
    pub fn given() -> crate::runtime::frames::Given {
        #[cfg(test)]
        return OWN_GIVEN.with(std::sync::Arc::clone);
        #[cfg(not(test))]
        std::sync::Arc::clone(&GIVEN)
    }

    /// The terminal of the writer goes back to the shell: the writer writes nothing more, and
    /// `restore` runs with the lock of the terminal, after a write in flight ends (FAIL-8). The
    /// terminal is the one of `given`, which the writer holds: in a test build that of the thread.
    pub(super) fn given_back(restore: impl FnOnce()) {
        let given = Self::given();
        let _terminal = given.give_back(WRITE_IN_FLIGHT);
        restore();
    }

    /// After `ratatui::init`, on the thread of the loop: the hook of ratatui, which leaves the
    /// raw mode and the alternate screen and prints, acts for a panic of this thread only, after
    /// the modes of zendo went off.
    pub fn arm() -> Self {
        let (of_loop, leave) = (std::thread::current().id(), std::panic::take_hook());
        std::panic::set_hook(Box::new(move |panic| {
            if std::thread::current().id() == of_loop {
                GAVE_BACK.store(true, std::sync::atomic::Ordering::SeqCst);
                // The writer of the frames writes nothing more, also after the unwind (S81-1).
                Self::given_back(|| {
                    terminal_off();
                    leave(panic);
                });
            } else {
                let thread = std::thread::current();
                let said = format!("the thread {} {panic}", thread.name().unwrap_or("with no name"));
                OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(said);
            }
        }));
        Self
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        if !GAVE_BACK.swap(true, std::sync::atomic::Ordering::SeqCst) {
            Self::given_back(|| {
                terminal_off();
                ratatui::restore();
            });
        }
        // The screen of the shell is back: the failures of the other threads show on it.
        for said in std::mem::take(&mut *OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
            eprintln!("zendo: {said}");
        }
    }
}
