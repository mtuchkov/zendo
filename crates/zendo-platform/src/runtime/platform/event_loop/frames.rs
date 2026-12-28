//! The frame writer (chapter 13 of the zendo book). The loop builds each frame in memory and puts
//! it into a slot for one frame; a thread of its own writes it to the terminal, so the loop never
//! waits for the terminal (FRAME-1, FRAME-3). The bytes that the loop writes between frames, the
//! escape sequences of its commands, go through the same thread: one writer of the terminal.
use std::io::{ErrorKind, Write};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::buffer::Buffer;
use ratatui::layout::Position;

pub use super::tty::{Given, Hold, Shared};
use std::{error, io, mem, thread};

/// A frame of the loop: its number, its cells, and the place of the cursor, none for no cursor.
pub struct Frame {
    pub number: u64,
    pub buffer: Buffer,
    pub cursor: Option<Position>,
    /// The number of the last frame after messages that the core counted when the loop built
    /// this one: the frame shows the results of the messages before it (RESP-1, FRAME-7).
    pub shows: u64,
}

/// A frame that the writer wrote: its number, what it shows, and how long the write took; no time
/// when the terminal got nothing, as for a frame equal to the one that it shows (FRAME-4, FRAME-5,
/// FRAME-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub number: u64,
    pub shows: u64,
    pub took: Option<Duration>,
}

/// The cells and the cursor that the terminal shows.
type OnScreen = (Buffer, Option<Position>);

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
    fn lock(&self) -> MutexGuard<'_, Waits> {
        self.state.lock().unwrap()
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
        let mut state = self
            .ready
            .wait_while(state, |s| {
                s.frame.is_none() && s.bytes.is_empty() && !s.closed
            })
            .unwrap();
        let taken = (state.frame.take(), mem::take(&mut state.bytes));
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
    /// of each frame that the writer wrote. The writer holds `given` as `hold` says; once the
    /// terminal went back to the shell, the writer writes nothing more, also at its end (FAIL-8).
    /// The end of the thread drops `written`: the loop hears that the writer is gone (S81-12).
    pub fn spawn<B>(
        mut terminal: Terminal<B>,
        mut out: impl Write + Send + 'static,
        (given, hold): (Given, Hold),
        written: impl Fn(Written) + Send + 'static,
    ) -> Self
    where
        B: Backend + Send + 'static,
        B::Error: 'static,
    {
        let slot = Arc::new(Slot::default());
        let from = Arc::clone(&slot);
        let thread = Builder::new().name("zendo-frames".into()).spawn(move || {
            serve(&from, (&mut terminal, &mut out), (&given, hold), written);
            if given.is_back() {
                // The terminal went back: the end of the terminal writes nothing either (S81-9).
                mem::forget(terminal);
            }
        });
        Self {
            slot,
            next: 1,
            thread: thread.ok(),
        }
    }

    /// The frame `buffer` with the cursor at `cursor`, which shows the frame after messages
    /// `shows`, goes to the writer: its number, and whether it replaced a frame that waited.
    pub fn show(&mut self, buffer: Buffer, cursor: Option<Position>, shows: u64) -> (u64, bool) {
        let number = self.next;
        let replaced = self.slot.put(Frame {
            number,
            buffer,
            cursor,
            shows,
        });
        self.next += 1;
        (number, replaced)
    }

    /// The bytes of the loop for the terminal, after the frame that waits.
    pub fn bytes(&self) -> Bytes {
        Bytes(Arc::clone(&self.slot))
    }

    /// The writer thread is gone: it ended; in a test, it can have panicked.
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
            thread::sleep(Duration::from_millis(5));
        }
        match self.thread.take_if(|thread| !thread.is_finished()) {
            Some(_left) => self
                .slot
                .writing
                .lock()
                .unwrap()
                .map(|(number, started)| (number, started.elapsed())),
            None => {
                self.end();
                None
            }
        }
    }

    fn end(&mut self) {
        self.slot.close();
        // A test that fails unwinds: its writer can wait on a terminal that takes no byte.
        #[cfg(test)]
        if thread::panicking() {
            return;
        }
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the writer of the frames panicked");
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
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.put_bytes(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The loop of the writer thread: each frame and the bytes after it, until the end, a terminal
/// that fails, or the way back to the shell.
fn serve<B>(
    from: &Slot,
    (terminal, out): (&mut Terminal<B>, &mut impl Write),
    (given, hold): (&Given, Hold),
    written: impl Fn(Written),
) where
    B: Backend,
    B::Error: 'static,
{
    // What the terminal shows after the last frame; none after bytes of the loop, which can move
    // the cursor (FRAME-4).
    let mut on_screen = None;
    while let Some((frame, bytes)) = from.take() {
        let held = match hold {
            Hold::EachFrame => given.hold().map(Some),
            Hold::EachWrite => (!given.is_back()).then_some(None),
        };
        let Some(_held) = held else { return };
        match frame.map(|frame| from.write(terminal, frame, &mut on_screen)) {
            Some(Drew::Wrote(frame)) => written(frame),
            // A terminal that fails shows no frame more: the loop finds the writer gone.
            Some(Drew::Failed) => return,
            Some(Drew::Skipped) | None => {}
        }
        if !bytes.is_empty() {
            on_screen = None;
            // A failed write of a sequence changes only the look of the terminal.
            let _ = out.write_all(&bytes).and_then(|()| out.flush());
        }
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
    /// The terminal keeps the last frame and sends only the difference (FRAME-4): a frame with
    /// the cells and the cursor that `on_screen` holds, as a move of the mouse that changes
    /// nothing builds, sends nothing, no cursor and no flush either (issue #152). A frame of an
    /// old size is skipped: the frame of the new size is on its way, and it shows all that this
    /// one showed (FRAME-7).
    fn write<B: Backend>(
        &self,
        terminal: &mut Terminal<B>,
        frame: Frame,
        on_screen: &mut Option<OnScreen>,
    ) -> Drew
    where
        B::Error: 'static,
    {
        if !terminal
            .size()
            .is_ok_and(|size| size == frame.buffer.area.as_size())
        {
            return Drew::Skipped;
        }
        let (number, shows) = (frame.number, frame.shows);
        let seen = (frame.buffer, frame.cursor);
        if on_screen.as_ref() == Some(&seen) {
            return Drew::Wrote(Written {
                number,
                shows,
                took: None,
            });
        }
        *on_screen = None;
        let started = Instant::now();
        *self.writing.lock().unwrap() = Some((number, started));
        let drawn = terminal.draw(|f| {
            f.buffer_mut().clone_from(&seen.0);
            if let Some(cursor) = seen.1 {
                f.set_cursor_position(cursor);
            }
        });
        *self.writing.lock().unwrap() = None;
        match drawn {
            Ok(_) => {
                let took = Some(started.elapsed());
                *on_screen = Some(seen);
                Drew::Wrote(Written {
                    number,
                    shows,
                    took,
                })
            }
            Err(error) if passes(&error) => Drew::Skipped,
            Err(_) => Drew::Failed,
        }
    }
}

/// An error of the terminal that the next write can pass: an interrupted write, or a terminal
/// that is not ready.
fn passes(error: &(dyn error::Error + 'static)) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|e| matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock))
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
