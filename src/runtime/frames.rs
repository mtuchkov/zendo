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
    /// The end of the write tells the loop (RESP-1, FRAME-7): the frame shows the result of
    /// messages.
    pub tell: bool,
}

/// What the writer did with a frame: its number, whether the loop waits for it, and how long the
/// write took (FRAME-5, FRAME-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub number: u64,
    pub tell: bool,
    pub took: Duration,
}

/// The frame that waits for the writer, the bytes that wait, and the end.
#[derive(Default)]
struct Waits {
    frame: Option<Frame>,
    bytes: Vec<u8>,
    closed: bool,
}

/// One frame that waits for the writer, with the bytes of the loop.
#[derive(Default)]
pub struct Slot {
    state: Mutex<Waits>,
    ready: Condvar,
}

impl Slot {
    fn lock(&self) -> std::sync::MutexGuard<'_, Waits> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts a frame; a frame that still waits is replaced, and the new one tells the loop when
    /// the old one would have (FRAME-2). True if one was replaced.
    pub fn put(&self, mut frame: Frame) -> bool {
        let mut state = self.lock();
        let old = state.frame.take();
        frame.tell |= old.as_ref().is_some_and(|old| old.tell);
        state.frame = Some(frame);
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

/// The writer thread of the frames, and the next number of a frame.
pub struct Writer {
    slot: Arc<Slot>,
    next: u64,
    thread: Option<JoinHandle<()>>,
}

impl Writer {
    /// Starts the writer of `terminal`; `out` takes the bytes between frames, and `written` hears
    /// of each frame that the writer wrote.
    pub fn spawn<B>(mut terminal: Terminal<B>, mut out: impl Write + Send + 'static, written: impl Fn(Written) + Send + 'static) -> Self
    where
        B: Backend + Send + 'static,
    {
        let slot = Arc::new(Slot::default());
        let from = Arc::clone(&slot);
        let thread = std::thread::Builder::new().name("zendo-frames".into()).spawn(move || {
            while let Some((frame, bytes)) = from.take() {
                if let Some(frame) = frame {
                    let started = Instant::now();
                    write(&mut terminal, &frame);
                    written(Written { number: frame.number, tell: frame.tell, took: started.elapsed() });
                }
                if !bytes.is_empty() {
                    // A failed write of a sequence changes only the look of the terminal.
                    let _ = out.write_all(&bytes).and_then(|()| out.flush());
                }
            }
        });
        Self { slot, next: 1, thread: thread.ok() }
    }

    /// The frame `buffer` with the cursor at `cursor` goes to the writer; its number.
    pub fn show(&mut self, buffer: Buffer, cursor: Option<Position>, tell: bool) -> u64 {
        let number = self.next;
        self.slot.put(Frame { number, buffer, cursor, tell });
        self.next += 1;
        number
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

    fn end(&mut self) {
        self.slot.close();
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

/// The terminal keeps the last frame and sends only the difference (FRAME-4). A frame of an old
/// size is skipped: the frame of the new size is on its way.
fn write<B: Backend>(terminal: &mut Terminal<B>, frame: &Frame) {
    if terminal.size().is_ok_and(|size| size == frame.buffer.area.as_size()) {
        // A failed write shows as an old frame; the next frame tries again.
        let _ = terminal.draw(|f| {
            f.buffer_mut().clone_from(&frame.buffer);
            if let Some(cursor) = frame.cursor {
                f.set_cursor_position(cursor);
            }
        });
    }
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
