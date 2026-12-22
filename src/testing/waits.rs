//! The waits of a unit test for another thread or process (AGENTS.md, Tests): a poll with a
//! deadline far above its normal time, a signal, the steps of a job that pauses, and a fifo where
//! another thread or process waits. The tests of the core name none of them: the core
//! has no thread and does no IO (`tests/governance/core_source.rs`).
#[cfg(not(target_os = "macos"))]
use rustix::fs::{CWD, Mode, mkfifoat};
use std::cell::RefCell;
#[cfg(target_os = "macos")]
use std::ffi::CString;
#[cfg(target_os = "macos")]
use std::io;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Condvar, Mutex, MutexGuard, mpsc};
use std::thread;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The deadline of a wait of a test for another thread or process: far above its time, also on a
/// loaded machine.
pub(crate) const WITHIN: Duration = Duration::from_secs(30);

/// Waits until `done` holds, trying again each 10 ms, at most `WITHIN`; the failure names `what`.
pub(crate) fn wait_until(what: &str, done: impl FnMut() -> bool) {
    wait_until_telling(what, done, String::new);
}

/// Waits as `wait_until`; the failure also tells `seen`, what the test sees at the deadline, so
/// that a failure on another machine explains itself.
pub(crate) fn wait_until_telling(
    what: &str,
    mut done: impl FnMut() -> bool,
    seen: impl FnOnce() -> String,
) {
    let end = Instant::now() + WITHIN;
    while !done() {
        if Instant::now() >= end {
            panic!("not within {WITHIN:?}: {what}\n{}", seen());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// A fake service or disk of a test that never answers in the time of a test: it answers only
/// after twice `WITHIN`.
pub(crate) fn never_answers() {
    thread::sleep(WITHIN * 2);
}

/// A point that a thread of a test reaches or a gate that a test opens: it can be a `static`, so
/// that a fake command (a function, not a closure) of one test finds it. Once set, it stays set.
pub(crate) struct Signal {
    set: Mutex<bool>,
    changed: Condvar,
}

impl Default for Signal {
    fn default() -> Self {
        Self::new()
    }
}

impl Signal {
    pub(crate) const fn new() -> Self {
        Self {
            set: Mutex::new(false),
            changed: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, bool> {
        self.set.lock().unwrap()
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
    pub(crate) fn set_within(&self, limit: Duration) -> bool {
        *self
            .changed
            .wait_timeout_while(self.lock(), limit, |set| !*set)
            .unwrap()
            .0
    }
}

thread_local! {
    /// What each pause of this thread in a wait does in place of its time, while it returns true.
    static PAUSE: RefCell<Option<Box<dyn FnMut() -> bool>>> = const { RefCell::new(None) };
}

/// Each pause of this thread in a wait that asks `paused_by_test` (a poll, or a wait for a lock)
/// runs `step` in place of its time, while `step` returns true; then the pauses take their time.
pub(crate) fn on_pause(step: impl FnMut() -> bool + 'static) {
    PAUSE.with(|p| *p.borrow_mut() = Some(Box::new(step)));
}

/// The pause of a wait asks it first: true when the step of the test ran in its place.
pub(crate) fn paused_by_test() -> bool {
    PAUSE.with(|p| {
        let mut p = p.borrow_mut();
        let ran = p.as_mut().is_some_and(|step| step());
        if !ran {
            *p = None;
        }
        ran
    })
}

/// A job on a thread of a test that stops at each pause of its waits (`paused_by_test`) until
/// the test lets it go one step on: the test acts while the job waits at a known point.
pub(crate) struct Stepped<T> {
    thread: JoinHandle<T>,
    met: Receiver<()>,
    gate: Sender<()>,
}

/// Runs `job` on a thread that stops at each pause of its waits.
pub(crate) fn stepped<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Stepped<T> {
    let (tell, met) = mpsc::channel();
    let (gate, opened) = mpsc::channel::<()>();
    let thread = thread::spawn(move || {
        on_pause(move || tell.send(()).is_ok() && opened.recv().is_ok());
        job()
    });
    Stepped { thread, met, gate }
}

impl<T> Stepped<T> {
    /// Waits until the job stops at its next pause, at most `WITHIN`; a job that ends with no
    /// pause, or does not pause in time, fails the test with `what`.
    pub(crate) fn paused(&self, what: &str) {
        match self.met.recv_timeout(WITHIN) {
            Ok(()) => {}
            Err(RecvTimeoutError::Disconnected) => panic!("it ended with no pause: {what}"),
            Err(RecvTimeoutError::Timeout) => panic!("not within {WITHIN:?}: {what}"),
        }
    }

    /// Lets the job go on from its pause to the next one.
    pub(crate) fn step(&self) {
        let _ = self.gate.send(());
    }

    /// Lets the job go on with no more stops: its pauses take their time again. Gives its result.
    pub(crate) fn end(self) -> T {
        let Self { thread, met, gate } = self;
        drop((gate, met));
        thread.join().unwrap()
    }
}

/// A fifo at `path`, made with the mode `rw-------`: a gate where another thread or process
/// waits until the test opens it. rustix makes no fifo on macOS (no `mkfifoat`), so macOS makes
/// it with `mkfifo` of libc.
pub(crate) fn fifo(path: &Path) {
    #[cfg(not(target_os = "macos"))]
    mkfifoat(CWD, path, Mode::RUSR | Mode::WUSR).expect("a fifo of the test");
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt;
        let name = CString::new(path.as_os_str().as_bytes()).expect("a path with no 0 byte");
        // SAFETY: `name` is a string that ends with a 0 and lives across the call.
        let made = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
        assert_eq!(
            made,
            0,
            "a fifo of the test: {}",
            io::Error::last_os_error()
        );
    }
}
