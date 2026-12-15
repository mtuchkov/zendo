//! The frame writer (chapter 13 of the zendo book). The loop builds a frame in memory and puts
//! it into a slot for one frame; a thread of its own writes it to the terminal (FRAME-1, FRAME-3).

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::buffer::Buffer;
use serde_json::json;

use super::telemetry::Telemetry;
use std::thread;

/// A write of a frame slower than this is a record of its own (FRAME-8).
const SLOW_WRITE: Duration = Duration::from_millis(100);

/// Where the loop puts each frame.
pub trait Screen {
    fn show(&mut self, frame: Buffer);
}

pub struct Frame {
    pub number: u64,
    pub buffer: Buffer,
}

/// One frame that waits for the writer, or the end.
#[derive(Default)]
pub struct Slot {
    state: Mutex<(Option<Frame>, bool)>,
    ready: Condvar,
}

impl Slot {
    /// Puts a frame; a frame that still waits is replaced (FRAME-2). True if one was replaced.
    pub fn put(&self, frame: Frame) -> bool {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let replaced = state.0.replace(frame).is_some();
        self.ready.notify_one();
        replaced
    }

    /// Waits for a frame; `None` after `close`.
    pub fn take(&self) -> Option<Frame> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self
            .ready
            .wait_while(state, |(frame, closed)| frame.is_none() && !*closed)
            .unwrap_or_else(PoisonError::into_inner);
        state.0.take()
    }

    pub fn close(&self) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).1 = true;
        self.ready.notify_one();
    }
}

pub struct Writer<B: Backend> {
    slot: Arc<Slot>,
    next: u64,
    thread: Option<JoinHandle<Terminal<B>>>,
}

impl<B: Backend + Send + 'static> Writer<B> {
    pub fn spawn(mut terminal: Terminal<B>, telemetry: Telemetry) -> Self {
        let slot = Arc::new(Slot::default());
        let from = Arc::clone(&slot);
        let thread = thread::spawn(move || {
            while let Some(frame) = from.take() {
                let started = Instant::now();
                write(&mut terminal, frame.buffer);
                let took = started.elapsed();
                // FRAME-5: the write is measured apart from the budget of the core.
                if took > SLOW_WRITE {
                    let record = json!({ "kind": "slow_frame_write", "frame": frame.number, "micros": took.as_micros() });
                    telemetry.record(record);
                }
            }
            terminal
        });
        Self {
            slot,
            next: 1,
            thread: Some(thread),
        }
    }

    /// Writes the frame that waits, and gives the terminal back.
    pub fn finish(mut self) -> Option<Terminal<B>> {
        self.slot.close();
        self.thread.take()?.join().ok()
    }
}

impl<B: Backend> Screen for Writer<B> {
    fn show(&mut self, buffer: Buffer) {
        self.slot.put(Frame {
            number: self.next,
            buffer,
        });
        self.next += 1;
    }
}

impl<B: Backend> Drop for Writer<B> {
    fn drop(&mut self) {
        self.slot.close();
        if let Some(thread) = self.thread.take() {
            // A writer that panicked has nothing more to write.
            let _ = thread.join();
        }
    }
}

/// The terminal keeps the last frame and sends only the difference (FRAME-4). A frame of an old
/// size is skipped: the frame of the new size is on its way.
fn write<B: Backend>(terminal: &mut Terminal<B>, buffer: Buffer) {
    let fits = terminal
        .size()
        .is_ok_and(|size| size == buffer.area.as_size());
    if fits {
        // A failed write shows as an old frame; the next frame tries again.
        let _ = terminal.draw(|frame| *frame.buffer_mut() = buffer);
    }
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
