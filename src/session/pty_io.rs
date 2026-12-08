//! The input and the output of a program in its terminal (S81-33, S81-37): each on a thread of
//! its own, on a file of the master whose reads and writes do not block. A thread waits for the
//! terminal with `poll` and a time limit, so it ends when the terminal stops or its program is
//! gone, and the input that waits goes with it.
use super::screen::Shared;
use rustix::event::{PollFd, PollFlags, Timespec};
use rustix::io::Errno;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The input of the program: the keys, the pastes and the answers to its queries, in order.
pub(super) type Input = Sender<Vec<u8>>;
/// The wake of the loop, and whether the model watches the screen.
pub(super) type Wake = (Arc<tokio::sync::Notify>, Arc<AtomicBool>);

/// How long a thread waits for the terminal before it looks whether it still has to.
const WAIT: Duration = Duration::from_millis(100);

/// The threads of the terminal of `master`: the queue of the input, and the flag that keeps the
/// threads; the stop of the terminal clears it, and so does the end of its program.
pub(super) fn start(master: &dyn portable_pty::MasterPty, (screen, last): (Arc<Shared>, Arc<Mutex<Instant>>), wake: Wake) -> std::io::Result<(Input, Arc<AtomicBool>)> {
    let raw = master.as_raw_fd().ok_or_else(|| std::io::Error::other("the terminal has no file"))?;
    // SAFETY: `master` owns the file `raw` and keeps it open during this call; the threads get
    // copies of their own, which they close.
    let output = rustix::io::fcntl_dupfd_cloexec(unsafe { BorrowedFd::borrow_raw(raw) }, 0)?;
    // The copy shares its open file with the master, so the master does not block either (S81-45):
    // only these two threads read and write the terminal; the `Cli` uses the master for its size
    // and for the group of its program, which neither read nor write.
    rustix::fs::fcntl_setfl(&output, rustix::fs::fcntl_getfl(&output)? | rustix::fs::OFlags::NONBLOCK)?;
    let input_file = output.try_clone()?;
    let alive = Arc::new(AtomicBool::new(true));
    let (input, queue) = std::sync::mpsc::channel();
    let keeps = Arc::clone(&alive);
    std::thread::Builder::new().name("zendo-pty-input".into()).spawn(move || write_input(&input_file, &queue, &keeps))?;
    let (answers, keeps) = (input.clone(), Arc::clone(&alive));
    std::thread::Builder::new().name("zendo-pty-output".into()).spawn(move || read_output(&output, (&screen, &last), &answers, (&wake, &keeps)))?;
    Ok((input, alive))
}

/// Waits at most `WAIT` until the terminal can take or give bytes.
fn wait(file: &OwnedFd, flags: PollFlags) {
    let mut fds = [PollFd::new(file, flags)];
    let limit = Timespec { tv_sec: 0, tv_nsec: i64::try_from(WAIT.as_nanos()).unwrap_or(0) };
    let _ = rustix::event::poll(&mut fds, Some(&limit));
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
            match rustix::io::write(file, rest) {
                Ok(n) => rest = &rest[n..],
                Err(Errno::AGAIN) => wait(file, PollFlags::OUT),
                Err(Errno::INTR) => {}
                Err(_) => return,
            }
        }
    }
}

/// Feed the output of the program to its screen, and answer its queries. The output wakes the
/// terminal loop while the model watches the screen; the end of the program always does, and it
/// ends the input too.
fn read_output(file: &OwnedFd, (screen, last): (&Shared, &Mutex<Instant>), answers: &Input, (wake, alive): (&Wake, &AtomicBool)) {
    let (notify, watching) = wake;
    let mut buf = [0u8; 8192];
    while alive.load(Ordering::SeqCst) {
        let n = match rustix::io::read(file, &mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(Errno::AGAIN) => {
                wait(file, PollFlags::IN);
                continue;
            }
            Err(Errno::INTR) => continue,
            Err(_) => break,
        };
        let replies = {
            let mut p = screen.lock_for_output();
            p.process(&buf[..n]);
            p.callbacks_mut().1.feed(&buf[..n]);
            std::mem::take(&mut p.callbacks_mut().0)
        };
        if !replies.is_empty() {
            let _ = answers.send(replies);
        }
        if let Ok(mut t) = last.lock() {
            *t = Instant::now();
        }
        if watching.load(Ordering::Relaxed) {
            notify.notify_one();
        }
    }
    alive.store(false, Ordering::SeqCst);
    notify.notify_one();
}
