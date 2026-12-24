//! The terminal that the writer of the frames and the way back to the shell share (FAIL-8). The
//! writer writes through a file of its own for the terminal of stdout, opened again by its name,
//! whose writes do not block: each write call takes the lock of the terminal and checks that the
//! terminal is still the program's. The way back waits for one short write at most, and no byte
//! of a frame comes after it (S81-1). Where the terminal does not open so, the writer writes to
//! stdout and holds the lock for each frame.
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, ErrorKind, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use rustix::fs::{OFlags, fcntl_getfl};
use rustix::termios::ttyname;
use std::ffi::OsStr;
use std::path::Path;
use std::{io, thread};

/// The terminal of the writer and of the way back to the shell: the writer holds its lock while
/// it writes; once it went back, the writer writes nothing more (FAIL-8).
#[derive(Default)]
pub struct Shared {
    lock: Mutex<()>,
    back: AtomicBool,
    /// A write found the terminal full and waits outside the lock: a test waits for it.
    #[cfg(test)]
    waited: AtomicBool,
}

/// The terminal that the writer and the way back share.
pub type Given = Arc<Shared>;

impl Shared {
    /// The terminal goes back to the shell: the writer writes nothing more, and a write in flight
    /// ends first, within `wait`. The lock, when it came, is held while the caller restores.
    pub fn give_back(&self, wait: Duration) -> Option<MutexGuard<'_, ()>> {
        self.back.store(true, Ordering::SeqCst);
        let until = Instant::now() + wait;
        loop {
            match self.lock.try_lock() {
                Ok(guard) => return Some(guard),
                // The way back of the terminal runs in the hook of a panic and must not panic: with a
                // poisoned lock, which only a test makes, the terminal goes back without the lock.
                Err(TryLockError::Poisoned(_)) => return None,
                Err(TryLockError::WouldBlock) if Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(TryLockError::WouldBlock) => return None,
            }
        }
    }

    /// The lock of the terminal for one write; none once the terminal went back.
    pub(in crate::runtime) fn hold(&self) -> Option<MutexGuard<'_, ()>> {
        let guard = self.lock.lock().unwrap();
        (!self.is_back()).then_some(guard)
    }

    /// The terminal went back to the shell.
    pub fn is_back(&self) -> bool {
        self.back.load(Ordering::SeqCst)
    }

    /// A write found the terminal full, and waited outside the lock.
    #[cfg(test)]
    pub(in crate::runtime) fn waited(&self) -> bool {
        self.waited.load(Ordering::SeqCst)
    }

    /// A thread holds the lock of the terminal: a write, or the way back while it restores.
    #[cfg(test)]
    pub(in crate::runtime) fn is_held(&self) -> bool {
        matches!(self.lock.try_lock(), Err(TryLockError::WouldBlock))
    }
}

/// How the writer of the frames holds the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// For each frame and each block of bytes: the output takes no lock itself.
    EachFrame,
    /// The output takes the lock for each write call: a `Tty`.
    EachWrite,
}

/// The terminal of the program, opened again for the writer of the frames: a write that the
/// terminal does not take now waits outside the lock, and none goes after the way back.
#[derive(Clone)]
pub struct Tty {
    file: Arc<File>,
    given: Given,
}

/// A terminal that takes no byte now is asked again after this time.
const AGAIN: Duration = Duration::from_millis(5);

impl Tty {
    /// The terminal of stdout, opened again by its name as a new open file whose writes do not
    /// block: the flag does not touch the stdin and the stdout of the shell.
    pub fn open(given: Given) -> io::Result<Tty> {
        use rustix::fs::OFlags;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::OpenOptionsExt;
        let name = ttyname(io::stdout(), Vec::new())?;
        let path = Path::new(OsStr::from_bytes(name.as_bytes()));
        let flags = OFlags::NONBLOCK | OFlags::NOCTTY;
        let file = OpenOptions::new()
            .write(true)
            .custom_flags(flags.bits().cast_signed())
            .open(path)?;
        Ok(Tty {
            file: Arc::new(file),
            given,
        })
    }
}

impl Write for Tty {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        loop {
            let held = self
                .given
                .hold()
                .ok_or_else(|| io::Error::other("the terminal went back to the shell"))?;
            match (&*self.file).write(bytes) {
                Err(e) if e.kind() == ErrorKind::WouldBlock => drop(held),
                done => return done,
            }
            #[cfg(test)]
            self.given.waited.store(true, Ordering::SeqCst);
            thread::sleep(AGAIN);
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The output of the writer of the frames: the terminal opened again, or stdout.
#[derive(Clone)]
pub enum Out {
    Tty(Tty),
    Stdout,
}

impl Out {
    /// A write of this output can block: the open file has no `O_NONBLOCK`.
    pub fn blocks(&self) -> bool {
        let flags = match self {
            Out::Tty(tty) => fcntl_getfl(&*tty.file),
            Out::Stdout => fcntl_getfl(io::stdout()),
        };
        flags.is_ok_and(|flags| !flags.contains(OFlags::NONBLOCK))
    }
}

impl Write for Out {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Out::Tty(tty) => tty.write(bytes),
            Out::Stdout => io::stdout().write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Out::Tty(tty) => tty.flush(),
            Out::Stdout => io::stdout().flush(),
        }
    }
}

/// The terminal of the writer of the frames.
pub type FramesTerminal = Terminal<CrosstermBackend<BufWriter<Out>>>;

/// The terminal of the writer of the frames, its output for the bytes between frames, and how the
/// writer holds them: the terminal opened again, else stdout (S81-1).
pub fn writer_terminal(given: &Given) -> io::Result<(FramesTerminal, Out, Hold)> {
    let (out, hold) = match Tty::open(Arc::clone(given)) {
        Ok(tty) => (Out::Tty(tty), Hold::EachWrite),
        Err(_) => (Out::Stdout, Hold::EachFrame),
    };
    let terminal = Terminal::new(CrosstermBackend::new(BufWriter::new(out.clone())))?;
    Ok((terminal, out, hold))
}

#[cfg(test)]
#[path = "tty_tests.rs"]
mod tests;
