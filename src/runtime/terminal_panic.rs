//! The end of zendo by a panic (ADR 0044). A panic of any thread ends the program at once, in
//! the hook of the panic, on the thread that panicked: the terminal goes back before the failure
//! is printed (FAIL-8), the modes that `terminal_on` set first, then the alternate screen and the
//! raw mode; the report goes to its file (FAIL-11), the message is printed (FAIL-10), and the
//! process ends. No thread goes on, and no code catches the panic (FAIL-9).
use std::backtrace::Backtrace;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use super::crash::Crash;
use super::modes::terminal_off;
use crate::runtime::frames::Given;
use std::{panic, process, thread};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
#[cfg(not(test))]
use std::sync::LazyLock;

/// The terminal is back at the shell: by the hook of a panic, or by the end of the loop. A second
/// leave of the alternate screen would put the cursor back above the failure, and the shell
/// would write over it.
static GAVE_BACK: AtomicBool = AtomicBool::new(false);

/// A panic ends the program now: a second panic, of another thread, waits for that end.
static ENDS: AtomicBool = AtomicBool::new(false);

/// Adds a report to the file of the reports.
pub type AddReport = fn(&Path, &str) -> io::Result<()>;

/// The file of the reports of the panics and what adds a report to it, when the program keeps
/// them (FAIL-11).
static REPORTS: OnceLock<(PathBuf, AddReport)> = OnceLock::new();

/// The exit status of a program that a panic ended, as Rust gives it.
const PANICKED: i32 = 101;

/// The terminal that the writer of the frames and the way back share (FAIL-8), through `given`: in
/// a test build each thread has its own.
#[cfg(not(test))]
static GIVEN: LazyLock<Given> = LazyLock::new(Default::default);

#[cfg(test)]
thread_local! {
    /// The terminal of the loop of a test of the library, on the thread of the test.
    static OWN_GIVEN: Given = Given::default();
}

/// The panic `panic` of this thread, with the trace of its stack.
fn crash_of(panic: &panic::PanicHookInfo) -> Crash {
    let payload = panic.payload();
    let text = payload.downcast_ref::<&str>().map(|s| (*s).to_string()).or_else(|| payload.downcast_ref::<String>().cloned());
    Crash {
        text: text.unwrap_or_else(|| "a panic with no message".to_string()),
        place: panic.location().map_or_else(|| "a place that is not known".to_string(), ToString::to_string),
        thread: thread::current().name().unwrap_or("with no name").to_string(),
        trace: Backtrace::force_capture().to_string(),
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

    /// The file `log` gets the report of a panic that ends the program, through `add`
    /// (FAIL-11). Without it, the program keeps no report. The first call counts.
    pub fn reports_in(log: PathBuf, add: AddReport) {
        let _ = REPORTS.set((log, add));
    }

    /// After `ratatui::init`: a panic of any thread ends the program in this hook (FAIL-9). The
    /// modes of zendo go off, then the hook of ratatui leaves the raw mode and the alternate
    /// screen and prints the panic (FAIL-8); then come the report and the message.
    pub fn arm() -> Self {
        let leave = panic::take_hook();
        panic::set_hook(Box::new(move |panic| {
            if ENDS.swap(true, Ordering::SeqCst) {
                // Another thread ends the program now: this one does nothing more.
                loop {
                    thread::park();
                }
            }
            let crash = crash_of(panic);
            if GAVE_BACK.swap(true, Ordering::SeqCst) {
                leave(panic);
            } else {
                // The writer of the frames writes nothing more (S81-1).
                Self::given_back(|| {
                    terminal_off();
                    leave(panic);
                });
            }
            let at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S %z").to_string();
            let kept = REPORTS.get().map(|(log, add)| (log.as_path(), add(log, &crash.report(&at))));
            eprintln!("{}", crash.message(kept));
            process::exit(PANICKED);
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
    }
}
