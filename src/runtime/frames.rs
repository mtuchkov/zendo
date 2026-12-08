//! The frame writer (chapter 13 of the zendo book). The loop builds each frame in memory and puts
//! it into a slot for one frame; a thread of its own writes it to the terminal, so the loop never
//! waits for the terminal (FRAME-1, FRAME-3). The bytes that the loop writes between frames, the
//! escape sequences of its commands, go through the same thread: one writer of the terminal.
use std::io::Write;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::buffer::Buffer;
use ratatui::layout::Position;

/// A frame of the loop: its number, its cells, and the place of the cursor, none for no cursor.
pub struct Frame {
    pub number: u64,
    pub buffer: Buffer,
    pub cursor: Option<Position>,
    /// The number of the last frame after messages that the core counted when the loop built
    /// this one: the frame shows the results of the messages before it (RESP-1, FRAME-7).
    pub shows: u64,
}

/// A frame that the writer wrote: its number, what it shows, and how long the write took
/// (FRAME-5, FRAME-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub number: u64,
    pub shows: u64,
    pub took: Duration,
}

/// The frame that waits for the writer, the bytes that wait, and the end.
#[derive(Default)]
struct Waits {
    frame: Option<Frame>,
    bytes: Vec<u8>,
    closed: bool,
}

/// One frame that waits for the writer, with the bytes of the loop, and the write that runs.
#[derive(Default)]
pub struct Slot {
    state: Mutex<Waits>,
    ready: Condvar,
    /// The number of the frame that the writer writes now, and the start of the write.
    writing: Mutex<Option<(u64, Instant)>>,
}

impl Slot {
    fn lock(&self) -> std::sync::MutexGuard<'_, Waits> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts a frame; a frame that still waits is replaced: the new one shows all that it showed
    /// (FRAME-2). True if one was replaced.
    pub fn put(&self, frame: Frame) -> bool {
        let mut state = self.lock();
        let old = state.frame.replace(frame);
        self.ready.notify_one();
        old.is_some()
    }

    /// Bytes for the terminal after the frame that waits; they are never replaced.
    pub fn put_bytes(&self, bytes: &[u8]) {
        self.lock().bytes.extend_from_slice(bytes);
        self.ready.notify_one();
    }

    /// Waits for a frame or bytes; `None` after `close`, when nothing waits.
    fn take(&self) -> Option<(Option<Frame>, Vec<u8>)> {
        let state = self.lock();
        let mut state = self.ready.wait_while(state, |s| s.frame.is_none() && s.bytes.is_empty() && !s.closed).unwrap_or_else(PoisonError::into_inner);
        let taken = (state.frame.take(), std::mem::take(&mut state.bytes));
        (taken.0.is_some() || !taken.1.is_empty()).then_some(taken)
    }

    fn close(&self) {
        self.lock().closed = true;
        self.ready.notify_one();
    }
}

/// The terminal of the writer and of the way back to the shell: the writer holds its lock for each
/// frame and each block of bytes; once it went back, the writer writes nothing more (FAIL-8).
#[derive(Default)]
pub struct Shared {
    lock: Mutex<()>,
    back: std::sync::atomic::AtomicBool,
}

/// The terminal that the writer and the way back share.
pub type Given = Arc<Shared>;

impl Shared {
    /// The terminal goes back to the shell: the writer writes nothing more, and a write in flight
    /// ends first, within `wait`. The lock, when it came, is held while the caller restores.
    pub fn give_back(&self, wait: Duration) -> Option<std::sync::MutexGuard<'_, ()>> {
        self.back.store(true, std::sync::atomic::Ordering::SeqCst);
        let until = Instant::now() + wait;
        loop {
            match self.lock.try_lock() {
                Ok(guard) => return Some(guard),
                Err(std::sync::TryLockError::Poisoned(guard)) => return Some(guard.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
                Err(std::sync::TryLockError::WouldBlock) => return None,
            }
        }
    }

    /// The lock of the terminal for one write; none once the terminal went back.
    fn hold(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        let guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        (!self.back.load(std::sync::atomic::Ordering::SeqCst)).then_some(guard)
    }

    /// The terminal went back to the shell.
    pub fn is_back(&self) -> bool {
        self.back.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// The writer thread of the frames, and the next number of a frame.
pub struct Writer {
    slot: Arc<Slot>,
    next: u64,
    thread: Option<JoinHandle<()>>,
}

impl Writer {
    /// Starts the writer of `terminal`; `out` takes the bytes between frames, and `written` hears
    /// of each frame that the writer wrote. While the writer writes it holds `given`; once
    /// `given` is true, the terminal went back to the shell, and the writer writes nothing more
    /// (FAIL-8).
    pub fn spawn<B>(mut terminal: Terminal<B>, mut out: impl Write + Send + 'static, given: Given, written: impl Fn(Written) + Send + 'static) -> Self
    where
        B: Backend + Send + 'static,
        B::Error: 'static,
    {
        let slot = Arc::new(Slot::default());
        let from = Arc::clone(&slot);
        let thread = std::thread::Builder::new().name("zendo-frames".into()).spawn(move || {
            while let Some((frame, bytes)) = from.take() {
                let Some(_held) = given.hold() else {
                    // The terminal went back: its end writes nothing either (FAIL-8).
                    return std::mem::forget(terminal);
                };
                match frame.map(|frame| from.write(&mut terminal, &frame)) {
                    Some(Drew::Wrote(frame)) => written(frame),
                    // A terminal that fails shows no frame more: the loop finds the writer gone.
                    Some(Drew::Failed) => return,
                    Some(Drew::Skipped) | None => {}
                }
                if !bytes.is_empty() {
                    // A failed write of a sequence changes only the look of the terminal.
                    let _ = out.write_all(&bytes).and_then(|()| out.flush());
                }
            }
        });
        Self { slot, next: 1, thread: thread.ok() }
    }

    /// The frame `buffer` with the cursor at `cursor`, which shows the frame after messages
    /// `shows`, goes to the writer: its number, and whether it replaced a frame that waited.
    pub fn show(&mut self, buffer: Buffer, cursor: Option<Position>, shows: u64) -> (u64, bool) {
        let number = self.next;
        let replaced = self.slot.put(Frame { number, buffer, cursor, shows });
        self.next += 1;
        (number, replaced)
    }

    /// The bytes of the loop for the terminal, after the frame that waits.
    pub fn bytes(&self) -> Bytes {
        Bytes(Arc::clone(&self.slot))
    }

    /// The writer thread is gone: it ended or panicked.
    pub fn gone(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Writes what waits, and ends the thread.
    pub fn finish(mut self) {
        self.end();
    }

    /// Writes what waits within `wait`, and ends the thread. A write that still runs then is left
    /// to the thread, and the end of the program does not wait for it: its number and how long
    /// it ran (FRAME-8).
    pub fn finish_within(&mut self, wait: Duration) -> Option<(u64, Duration)> {
        self.slot.close();
        let until = Instant::now() + wait;
        while !self.gone() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        match self.thread.take_if(|thread| !thread.is_finished()) {
            Some(_left) => self.slot.writing.lock().unwrap_or_else(PoisonError::into_inner).map(|(number, started)| (number, started.elapsed())),
            None => {
                self.end();
                None
            }
        }
    }

    fn end(&mut self) {
        self.slot.close();
        // At a panic the terminal went back: the thread writes nothing more, and a terminal that
        // blocks does not hold the end of the program (FAIL-8).
        if std::thread::panicking() {
            return;
        }
        if let Some(thread) = self.thread.take() {
            // A writer that panicked has nothing more to write.
            let _ = thread.join();
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.end();
    }
}

/// The bytes for the terminal that the loop writes between frames.
#[derive(Clone)]
pub struct Bytes(Arc<Slot>);

impl Write for Bytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.put_bytes(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// What the writer did with a frame.
enum Drew {
    Wrote(Written),
    /// A frame of an old size, or an interrupted write: the next frame goes on.
    Skipped,
    /// The terminal failed.
    Failed,
}

impl Slot {
    /// The terminal keeps the last frame and sends only the difference (FRAME-4). A frame of an
    /// old size is skipped: the frame of the new size is on its way, and it shows all that this
    /// one showed (FRAME-7).
    fn write<B: Backend>(&self, terminal: &mut Terminal<B>, frame: &Frame) -> Drew
    where
        B::Error: 'static,
    {
        if !terminal.size().is_ok_and(|size| size == frame.buffer.area.as_size()) {
            return Drew::Skipped;
        }
        let started = Instant::now();
        *self.writing.lock().unwrap_or_else(PoisonError::into_inner) = Some((frame.number, started));
        let drawn = terminal.draw(|f| {
            f.buffer_mut().clone_from(&frame.buffer);
            if let Some(cursor) = frame.cursor {
                f.set_cursor_position(cursor);
            }
        });
        *self.writing.lock().unwrap_or_else(PoisonError::into_inner) = None;
        match drawn {
            Ok(_) => Drew::Wrote(Written { number: frame.number, shows: frame.shows, took: started.elapsed() }),
            Err(error) if passes(&error) => Drew::Skipped,
            Err(_) => Drew::Failed,
        }
    }
}

/// An error of the terminal that the next write can pass: an interrupted write, or a terminal
/// that is not ready.
fn passes(error: &(dyn std::error::Error + 'static)) -> bool {
    error.downcast_ref::<std::io::Error>().is_some_and(|e| matches!(e.kind(), std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock))
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
