//! The end of zendo by a panic (ADR 0044). A panic of any thread ends the program in the hook of
//! the panic, on the thread that panicked, in this order. No command and no write starts any more
//! (FAIL-9), and the end gets its time limit. The report goes to its file (FAIL-11). The terminal
//! goes back, when zendo holds it (FAIL-8): the modes that `terminal_on` set first, then the
//! alternate screen and the raw mode. The panic and the message are printed (FAIL-10), and the
//! process ends with a failure (FAIL-13). No thread unwinds, and no code catches the panic.
use std::backtrace::Backtrace;
use std::path::{Path, PathBuf};
#[cfg(not(test))]
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Once, OnceLock};
use std::time::Duration;
use std::{io, panic, process, thread};

use super::crash::Crash;
use super::modes::terminal_off;
use crate::atomic;
use crate::runtime::platform::frames::Given;

/// zendo holds the terminal: `arm` ran, after `ratatui::init`.
static ARMED: AtomicBool = AtomicBool::new(false);

/// A hook of a panic.
type Hook = Box<dyn Fn(&panic::PanicHookInfo) + Send + Sync>;

/// The hook that prints a panic as Rust does, from before zendo set its own.
static PRINTS: OnceLock<Hook> = OnceLock::new();

/// The hook of the end is set once.
static ENDING: Once = Once::new();

/// The terminal is back at the shell: by the hook of a panic, or by the end of the loop. A second
/// leave of the alternate screen would put the cursor back above the failure, and the shell
/// would write over it.
static GAVE_BACK: AtomicBool = AtomicBool::new(false);

/// A panic ends the program now: a second panic, of another thread, waits for that end.
static ENDS: AtomicBool = AtomicBool::new(false);

/// A thread waits for the end by a panic: `ENDS` holds it, and `ENDS` never goes back.
static WAITS: AtomicBool = AtomicBool::new(false);

/// Adds a report to the file of the reports.
pub type AddReport = fn(&Path, &str) -> io::Result<()>;

/// The file of the reports of the panics and what adds a report to it, when the program keeps
/// them (FAIL-11).
static REPORTS: OnceLock<(PathBuf, AddReport)> = OnceLock::new();

/// The exit status of a program that a panic ended, as Rust gives it.
const PANICKED: i32 = 101;

/// The longest time from a panic to the end of the process, in milliseconds: a terminal that
/// does not read blocks the way back and the message, and does not keep zendo alive (FAIL-9).
static END_LIMIT_MS: AtomicU64 = AtomicU64::new(5000);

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
    let text = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned());
    Crash {
        text: text.unwrap_or_else(|| "a panic with no message".to_string()),
        place: panic.location().map_or_else(
            || "a place that is not known".to_string(),
            ToString::to_string,
        ),
        thread: thread::current()
            .name()
            .unwrap_or("with no name")
            .to_string(),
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

    /// The end by a panic takes at most `limit` (FAIL-9): a test program gives a short one.
    pub fn ends_within(limit: Duration) {
        END_LIMIT_MS.store(
            u64::try_from(limit.as_millis()).unwrap_or(u64::MAX),
            Ordering::SeqCst,
        );
    }

    /// A panic ends the program now: the thread that asks waits for that end, and does not go on
    /// to the end of `main` with the status of a success (FAIL-13).
    pub fn wait_for_the_end() {
        while ENDS.load(Ordering::SeqCst) {
            WAITS.store(true, Ordering::SeqCst);
            thread::park();
        }
    }

    /// A thread waits in `wait_for_the_end`, where it stays until the end: the hook of a test
    /// program asks it in place of a time (FAIL-13).
    #[doc(hidden)]
    pub fn waits_for_the_end() -> bool {
        WAITS.load(Ordering::SeqCst)
    }

    /// From now on a panic of any thread ends the program (FAIL-9). A program calls it first,
    /// before it gives work to a thread, and before `ratatui::init`.
    pub fn ends_by_panic() {
        ENDING.call_once(|| {
            let _ = PRINTS.set(panic::take_hook());
            panic::set_hook(Box::new(end));
        });
    }

    /// After `ratatui::init`: zendo holds the terminal, and the hook of the end gives it back
    /// before it prints (FAIL-8). The hook of ratatui, which would leave the screen with no wait
    /// for the writer of the frames, goes.
    pub fn arm() -> Self {
        Self::ends_by_panic();
        // `set_hook` drops the hook of ratatui: no moment has the hook of Rust.
        panic::set_hook(Box::new(end));
        ARMED.store(true, Ordering::SeqCst);
        Self
    }
}

/// The end of the program by the panic `panic`, on its thread.
fn end(panic: &panic::PanicHookInfo) {
    // First: no command and no write starts from now on, on any thread (FAIL-9).
    atomic::stop();
    if ENDS.swap(true, Ordering::SeqCst) {
        // Another thread ends the program now: this one does nothing more.
        loop {
            thread::park();
        }
    }
    // The end has a limit, also when the terminal takes no byte. A thread that does not start,
    // as at the limit of the threads, leaves the end with no limit.
    let limit = Duration::from_millis(END_LIMIT_MS.load(Ordering::SeqCst));
    drop(thread::Builder::new().spawn(move || {
        thread::sleep(limit);
        process::exit(PANICKED);
    }));
    let crash = crash_of(panic);
    // The report needs no terminal: it is written before the way back, which can block.
    let at = chrono::Local::now()
        .format("%Y-%m-%d %H:%M:%S %z")
        .to_string();
    let kept = REPORTS
        .get()
        .map(|(log, add)| (log.as_path(), add(log, &crash.report(&at))));
    let armed = ARMED.load(Ordering::SeqCst);
    if armed && !GAVE_BACK.swap(true, Ordering::SeqCst) {
        // The writer of the frames writes nothing more (S81-1).
        Restore::given_back(|| {
            terminal_off();
            ratatui::restore();
        });
    }
    if let Some(prints) = PRINTS.get() {
        prints(panic);
    }
    eprintln!("{}", crash.message(armed, kept));
    process::exit(PANICKED);
}

impl Drop for Restore {
    fn drop(&mut self) {
        // A panic of another thread ends the program now: its hook holds the terminal, and this
        // thread, the loop, does not go on to the end of `main` (FAIL-9, FAIL-10).
        Self::wait_for_the_end();
        if !GAVE_BACK.swap(true, Ordering::SeqCst) {
            Self::given_back(|| {
                terminal_off();
                ratatui::restore();
            });
        }
    }
}
