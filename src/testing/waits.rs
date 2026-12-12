//! The waits of a unit test for another thread or process (AGENTS.md, Tests): a poll with a
//! deadline far above its normal time, a signal, the steps of a job that pauses, and the looks at
//! the processes and the locks of the system. The tests of the core name none of them: the core
//! has no thread and does no IO (`tests/governance/core_source.rs`).
use std::time::Instant;

/// The deadline of a wait of a test for another thread or process: far above its time, also on a
/// loaded machine.
pub(crate) const WITHIN: std::time::Duration = std::time::Duration::from_secs(30);

/// Waits until `done` holds, trying again each 10 ms, at most `WITHIN`; the failure names `what`.
pub(crate) fn wait_until(what: &str, done: impl FnMut() -> bool) {
    wait_until_telling(what, done, String::new);
}

/// Waits as `wait_until`; the failure also tells `seen`, what the test sees at the deadline, so
/// that a failure on another machine explains itself.
pub(crate) fn wait_until_telling(what: &str, mut done: impl FnMut() -> bool, seen: impl FnOnce() -> String) {
    let end = Instant::now() + WITHIN;
    while !done() {
        if Instant::now() >= end {
            panic!("not within {WITHIN:?}: {what}\n{}", seen());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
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

thread_local! {
    /// What each pause of this thread in a wait does in place of its time, while it returns true.
    static PAUSE: std::cell::RefCell<Option<Box<dyn FnMut() -> bool>>> = const { std::cell::RefCell::new(None) };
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
    thread: std::thread::JoinHandle<T>,
    met: std::sync::mpsc::Receiver<()>,
    gate: std::sync::mpsc::Sender<()>,
}

/// Runs `job` on a thread that stops at each pause of its waits.
pub(crate) fn stepped<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Stepped<T> {
    let (tell, met) = std::sync::mpsc::channel();
    let (gate, opened) = std::sync::mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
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
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => panic!("it ended with no pause: {what}"),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("not within {WITHIN:?}: {what}"),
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

/// True when a thread of this process waits for a lock of the file `lock`: the lock holds it back.
/// It reads the list of the locks of the system, `/proc/locks` of Linux (the tests and CI run on
/// Linux): a waiter is a line `N: -> FLOCK ADVISORY WRITE <pid> <major>:<minor>:<inode> ...`,
/// with the pid of this process and the device and the inode of the file. On btrfs the device
/// of a file is the one of its subvolume, which `/proc/locks` does not show: the tests run on
/// ext4 and xfs.
pub(crate) fn lock_waits(lock: &std::path::Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(file) = std::fs::metadata(lock) else { return false };
    let (dev, pid) = (file.dev(), std::process::id().to_string());
    // The major and the minor number of a device number of Linux.
    let (major, minor) = (((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff), (dev & 0xff) | ((dev >> 12) & 0xffff_ff00));
    let place = format!("{major:02x}:{minor:02x}:{}", file.ino());
    let locks = std::fs::read_to_string("/proc/locks").unwrap_or_default();
    locks.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()).any(|words| words.get(1) == Some(&"->") && words.get(5) == Some(&pid.as_str()) && words.get(6) == Some(&place.as_str()))
}

/// True when the process `pid` ignores the hang-up now: the bit of SIGHUP in `SigIgn` of its
/// status.
pub(crate) fn ignores_hang_up(pid: u32) -> bool {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    status.lines().find_map(|line| line.strip_prefix("SigIgn:")).and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok()).is_some_and(|mask| mask & 1 == 1)
}

/// A fifo at `path`, made with the mode `rw-------`: a gate where another thread or process
/// waits until the test opens it. rustix makes no fifo on macOS (no `mkfifoat`), so macOS makes
/// it with `mkfifo` of libc.
pub(crate) fn fifo(path: &std::path::Path) {
    #[cfg(not(target_os = "macos"))]
    rustix::fs::mkfifoat(rustix::fs::CWD, path, rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR).expect("a fifo of the test");
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).expect("a path with no 0 byte");
        // SAFETY: `name` is a string that ends with a 0 and lives across the call.
        let made = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
        assert_eq!(made, 0, "a fifo of the test: {}", std::io::Error::last_os_error());
    }
}
