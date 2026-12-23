//! The input, the output and the looks of a program in its terminal (S81-33, S81-37, S81-56):
//! each on a thread of its own, on a file of the master whose reads and writes do not block. A
//! thread waits for the terminal with `poll` and a time limit, so it ends when the terminal stops
//! or its program is gone, and the input that waits goes with it.
use super::screen::Shared;
use super::teller::{Tell, Teller};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
use rustix::io::{Errno, fcntl_dupfd_cloexec, read, write};
use std::os::fd::{BorrowedFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::Builder;
use std::time::{Duration, Instant};
use std::{io as std_io, mem, thread};
use tokio::sync::Notify;

/// The input of the program: the keys, the pastes and the answers to its queries, in order.
pub(super) type Input = Sender<Vec<u8>>;
/// The wake of the loop, and whether the model watches the screen.
pub(super) type Wake = (Arc<Notify>, Arc<AtomicBool>);

/// How long a thread waits for the terminal before it looks whether it still has to.
const WAIT: Duration = Duration::from_millis(100);

/// The threads of a terminal, as the `Cli` holds them.
pub(super) struct Threads {
    /// The queue of the input.
    pub input: Input,
    /// The flag that keeps the threads; the stop of the terminal clears it, and so does the end of
    /// its program.
    pub alive: Arc<AtomicBool>,
    /// Asks the thread that waits for the program to stop it.
    pub stop: Sender<()>,
    /// The thread that waits for the program reaped it: its pid is no longer the program's.
    pub reaped: Arc<AtomicBool>,
}

/// The threads of the terminal of `master`: its input, its output, the looks of `teller` at the
/// facts of the terminal, and the wait for its program `child`, which tells its end (ASYNC-1,
/// ASYNC-7). The thread of the output only reads the terminal: a look at a file that hangs stops
/// only the thread of the looks (S81-56).
pub(super) fn start(
    master: &dyn portable_pty::MasterPty,
    (screen, last): (Arc<Shared>, Arc<Mutex<Instant>>),
    wake: Wake,
    (child, teller): (Box<dyn portable_pty::Child + Send + Sync>, Teller),
) -> std_io::Result<Threads> {
    let raw = master
        .as_raw_fd()
        .ok_or_else(|| std_io::Error::other("the terminal has no file"))?;
    // SAFETY: `master` owns the file `raw` and keeps it open during this call; the threads get
    // copies of their own, which they close.
    let output = fcntl_dupfd_cloexec(unsafe { BorrowedFd::borrow_raw(raw) }, 0)?;
    // The copy shares its open file with the master, so the master does not block either (S81-45):
    // only these two threads read and write the terminal; the `Cli` uses the master for its size,
    // which neither reads nor writes.
    fcntl_setfl(&output, fcntl_getfl(&output)? | OFlags::NONBLOCK)?;
    let (input_file, look_file) = (output.try_clone()?, output.try_clone()?);
    let alive = Arc::new(AtomicBool::new(true));
    let (input, queue) = mpsc::channel();
    let keeps = Arc::clone(&alive);
    Builder::new()
        .name("zendo-pty-input".into())
        .spawn(move || write_input(&input_file, &queue, &keeps))?;
    let (stop, stops) = mpsc::channel();
    let ends = teller.ender();
    let reaped = Arc::new(AtomicBool::new(false));
    let marks = Arc::clone(&reaped);
    Builder::new()
        .name("zendo-pty-wait".into())
        .spawn(move || wait_child(child, &stops, (&ends, &marks)))?;
    let (looked, printed, keeps) = (Arc::clone(&screen), Arc::clone(&last), Arc::clone(&alive));
    Builder::new()
        .name("zendo-pty-look".into())
        .spawn(move || look(&look_file, (&looked, &printed), teller, &keeps))?;
    let (answers, keeps) = (input.clone(), Arc::clone(&alive));
    Builder::new()
        .name("zendo-pty-output".into())
        .spawn(move || read_output(&output, (&screen, &last), &answers, (&wake, &keeps)))?;
    Ok(Threads {
        input,
        alive,
        stop,
        reaped,
    })
}

/// Waits for the end of the program, and tells it; a stop of the terminal stops the program, off
/// the loop: a hang-up, then a kill when it does not end soon. A terminal that went with no stop
/// leaves its program to end by itself.
fn wait_child(
    mut child: Box<dyn portable_pty::Child + Send + Sync>,
    stops: &Receiver<()>,
    (ends, reaped): (&Tell, &AtomicBool),
) {
    while matches!(child.try_wait(), Ok(None)) {
        match stops.recv_timeout(WAIT) {
            Ok(()) => {
                let _ = child.kill();
                let _ = child.wait();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => drop(child.wait()),
        }
    }
    reaped.store(true, Ordering::SeqCst);
    ends.send(vec![super::watch::Change::Ended]);
}

/// Waits at most `WAIT` until the terminal can take or give bytes.
fn wait(file: &OwnedFd, flags: PollFlags) {
    let mut fds = [PollFd::new(file, flags)];
    let limit = Timespec {
        tv_sec: 0,
        tv_nsec: i64::try_from(WAIT.as_nanos()).unwrap_or(0),
    };
    let _ = poll(&mut fds, Some(&limit));
}

/// The input goes to the terminal in order; a program that does not read holds only this thread
/// (S81-33). The queue keeps each byte that the user gave until the program reads it, or until
/// the terminal or its program is gone (S81-37).
fn write_input(file: &OwnedFd, queue: &Receiver<Vec<u8>>, alive: &AtomicBool) {
    while alive.load(Ordering::SeqCst) {
        let bytes = match queue.recv_timeout(WAIT) {
            Ok(bytes) => bytes,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let mut rest = &bytes[..];
        while !rest.is_empty() && alive.load(Ordering::SeqCst) {
            match write(file, rest) {
                Ok(n) => rest = &rest[n..],
                Err(Errno::AGAIN) => wait(file, PollFlags::OUT),
                Err(Errno::INTR) => {}
                Err(_) => return,
            }
        }
    }
}

/// The looks of `teller` at the facts of the terminal, each `WAIT`, while the terminal lives: the
/// time of the last output comes from the thread of the output.
fn look(
    file: &OwnedFd,
    (screen, last): (&Shared, &Mutex<Instant>),
    mut teller: Teller,
    alive: &AtomicBool,
) {
    let mut seen = *last.lock().unwrap();
    while alive.load(Ordering::SeqCst) {
        let at = *last.lock().unwrap();
        if at > seen {
            seen = at;
            teller.printed(at);
        }
        teller.look(file, screen, Instant::now());
        thread::sleep(WAIT);
    }
}

/// Feed the output of the program to its screen, and answer its queries. The output wakes the
/// terminal loop while the model watches the screen. The end of the output ends the input and the
/// looks too, and wakes the loop.
fn read_output(
    file: &OwnedFd,
    (screen, last): (&Shared, &Mutex<Instant>),
    answers: &Input,
    (wake, alive): (&Wake, &AtomicBool),
) {
    let mut buf = [0u8; 8192];
    while alive.load(Ordering::SeqCst) {
        match read(file, &mut buf) {
            Ok(0) => break,
            Ok(n) => fed(&buf[..n], (screen, last), answers, wake),
            Err(Errno::AGAIN) => wait(file, PollFlags::IN),
            Err(Errno::INTR) => {}
            Err(_) => break,
        }
    }
    alive.store(false, Ordering::SeqCst);
    wake.0.notify_one();
}

/// The bytes go to the screen; the answers to the queries of the program go to its input.
fn fed(
    bytes: &[u8],
    (screen, last): (&Shared, &Mutex<Instant>),
    answers: &Input,
    (notify, watching): &Wake,
) {
    let replies = shown(bytes, screen, || {
        *last.lock().unwrap() = Instant::now();
    });
    if !replies.is_empty() {
        let _ = answers.send(replies);
    }
    if watching.load(Ordering::Relaxed) {
        notify.notify_one();
    }
}

/// The bytes go to the screen, and `stamp` sets the time of the output before the lock of the
/// screen goes: a thread that sees the bytes on the screen sees their time too, so the next
/// snapshot of `Sessions::screens`, which skips a screen whose time did not change, has them. The
/// loop gets them either way, with the wake that follows; a test that reads the screen and then
/// draws needs this order (`tests/sessions_term/terminal_mouse.rs`, TERM-46). The answers to the
/// queries of the program come back.
fn shown(bytes: &[u8], screen: &Shared, stamp: impl FnOnce()) -> Vec<u8> {
    let mut p = screen.lock_for_output();
    p.process(bytes);
    p.callbacks_mut().1.feed(bytes);
    if p.callbacks_mut().1.probe_rest.is_some() {
        let screen = p.screen().contents();
        p.callbacks_mut().1.probe_echoed(&screen);
    }
    stamp();
    mem::take(&mut p.callbacks_mut().0)
}

#[cfg(test)]
#[path = "pty_io_tests.rs"]
mod tests;
