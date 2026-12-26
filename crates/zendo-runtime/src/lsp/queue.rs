//! The queue of the input of a language server (ADR 0037): the connection puts frames in, and the
//! writer of the session writes them, so the loop of the session never waits for a server that
//! reads slowly. With a full text in each change (LSP-17), a change of a file that still waits is
//! useless once a newer one comes: the newer change takes its place, so the queue does not grow
//! with each key while the server does not read.

use std::collections::VecDeque;
use std::io;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::sync::Notify;

/// What a frame is, for the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A change of the whole text of its file.
    Change,
    /// A request with its id: a cancel takes it out while it waits.
    Request(u64),
    Other,
}

/// A frame that waits: the file that it is about, what it is, its bytes.
struct Entry {
    about: Option<PathBuf>,
    what: What,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct State {
    items: VecDeque<Entry>,
    /// No more frames come: the writer ends after the last one.
    closed: bool,
    /// The writer failed: the input of the server broke.
    broken: bool,
}

/// The queue, shared by the connection and the writer.
#[derive(Clone, Default)]
pub struct Queue(Arc<(Mutex<State>, Notify)>);

impl Queue {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.0.lock().unwrap()
    }

    /// Puts a frame about the file `about` in the queue. A change takes the place of the last frame
    /// of its file where that frame is a change too, else it waits behind every frame. An error
    /// after the close, or when the writer broke.
    pub fn push(&self, about: Option<&Path>, what: What, bytes: Vec<u8>) -> io::Result<()> {
        let mut state = self.state();
        if state.closed || state.broken {
            return Err(ErrorKind::BrokenPipe.into());
        }
        let last = about.and_then(|path| {
            state
                .items
                .iter_mut()
                .rev()
                .find(|e| e.about.as_deref() == Some(path))
        });
        match last {
            Some(entry) if what == What::Change && entry.what == What::Change => {
                entry.bytes = bytes
            }
            _ => state.items.push_back(Entry {
                about: about.map(Path::to_path_buf),
                what,
                bytes,
            }),
        }
        drop(state);
        self.0.1.notify_one();
        Ok(())
    }

    /// Takes the request `id` out of the queue; false when it is not there, as it went out.
    pub fn remove(&self, id: u64) -> bool {
        let mut state = self.state();
        let at = state.items.iter().position(|e| e.what == What::Request(id));
        at.and_then(|k| state.items.remove(k)).is_some()
    }

    /// No more frames: the writer writes those that wait, then ends.
    pub fn close(&self) {
        self.state().closed = true;
        self.0.1.notify_one();
    }

    /// The writer failed: the queue refuses more frames.
    pub fn broke(&self) {
        self.state().broken = true;
    }

    /// The next frame, if one waits: for a test.
    #[cfg(test)]
    pub fn try_next(&self) -> Option<Vec<u8>> {
        self.state().items.pop_front().map(|e| e.bytes)
    }

    /// The next frame, after a wait for it; none after the close, when no frame waits.
    pub async fn next(&self) -> Option<Vec<u8>> {
        loop {
            {
                let mut state = self.state();
                if let Some(entry) = state.items.pop_front() {
                    return Some(entry.bytes);
                }
                if state.closed {
                    return None;
                }
            }
            self.0.1.notified().await;
        }
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
