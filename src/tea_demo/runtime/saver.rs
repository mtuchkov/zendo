//! The queue of the writes of the state file (WRITE-1, WRITE-2, WRITE-9). It only decides when:
//! the text and the base come from the model at the moment of the write, so a write never
//! carries the base of an older write.

use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Saver {
    debounce: Duration,
    /// The last version that the queue saw.
    seen: u64,
    /// The core still has a version that is not on the disk: after a failed write too.
    unsaved: bool,
    due: Option<Instant>,
    running: bool,
}

impl Saver {
    pub fn new(debounce: Duration) -> Self {
        Self {
            debounce,
            seen: 0,
            unsaved: false,
            due: None,
            running: false,
        }
    }

    /// A new version waits for the debounce; ten changes in a row give one write. A version
    /// that the queue saw already is not due again: after a failed write, the next change or
    /// the exit tries again (WRITE-3).
    pub fn note(&mut self, version: Option<u64>, now: Instant) {
        self.unsaved = version.is_some();
        match version {
            Some(v) if v > self.seen => {
                self.seen = v;
                self.due = Some(now + self.debounce);
            }
            Some(_) => {}
            None => self.due = None,
        }
    }

    /// True when a write starts now: it is due, and no other write runs.
    pub fn start(&mut self, now: Instant) -> bool {
        let ready = !self.running && self.due.is_some_and(|due| due <= now);
        if ready {
            self.due = None;
            self.running = true;
        }
        ready
    }

    pub fn done(&mut self) {
        self.running = false;
    }

    /// At the exit, each version that is not saved goes at once: one that waits for the
    /// debounce, and one whose write failed (WRITE-7).
    pub fn hurry(&mut self, now: Instant) {
        self.debounce = Duration::ZERO;
        if self.unsaved {
            self.due = Some(now);
        }
    }

    pub fn wake(&self) -> Option<Instant> {
        self.due.filter(|_| !self.running)
    }

    pub fn is_idle(&self) -> bool {
        !self.running && self.due.is_none()
    }
}

#[cfg(test)]
#[path = "saver_tests.rs"]
mod tests;
