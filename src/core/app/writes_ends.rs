//! The requests of the writes of each path that the core sent and that the runtime ended. The
//! writer of the runtime does only the last of the requests that wait (WRITE-2), so one answer can
//! stand for several requests; the runtime counts each request that it ended, and the core knows
//! that none is out when the counts are equal (S76-21).
use super::Writes;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub(super) struct Ends {
    sent: HashMap<PathBuf, u64>,
    ended: HashMap<PathBuf, u64>,
}

impl Ends {
    /// A request of `path` goes to the runtime.
    pub(super) fn send(&mut self, path: &Path) {
        *self.sent.entry(path.to_path_buf()).or_default() += 1;
    }

    /// The runtime ended the requests of `path` up to its request `done`.
    pub(super) fn end(&mut self, path: &Path, done: u64) {
        self.ended.insert(path.to_path_buf(), done);
    }

    /// No request of `path` is out.
    pub(super) fn none_out(&self, path: &Path) -> bool {
        self.sent.get(path).copied().unwrap_or(0) <= self.ended.get(path).copied().unwrap_or(0)
    }
}

/// The failed writes: a failure, the end of the requests, and the loads and deletes of their
/// files (WRITE-3, WRITE-7, S76-14 to S76-21).
impl Writes {
    /// The write of `path` failed: its text waits, with no write that runs, on the file as it was;
    /// the steps after it are gone (WRITE-3, S76-14).
    pub(super) fn failed(&mut self, path: &Path) {
        // The path is failed when the runtime has ended each of its requests: a later one may
        // still run (S76-19, S76-21).
        if let Some(waiting) = self.waiting.get_mut(path) {
            waiting.last_failed = true;
        }
        drop(self.settle(path));
    }

    /// The runtime ended the requests of `path` up to its request `done` (S76-21).
    pub(super) fn ended(&mut self, path: &Path, done: u64) -> Option<super::writes_msg::Out> {
        self.ends.end(path, done);
        self.settle(path)
    }

    /// When no request of `path` is out: a last answer that failed makes the path failed, and the
    /// text that waits goes on the file that an answer told (S76-19, S76-21).
    fn settle(&mut self, path: &Path) -> Option<super::writes_msg::Out> {
        let held = self.held.contains(path);
        let waiting = self.waiting.get_mut(path).filter(|_| self.ends.none_out(path))?;
        if std::mem::take(&mut waiting.last_failed) {
            (waiting.failed, waiting.after, waiting.known) = (true, Vec::new(), false);
            return None;
        }
        if !std::mem::take(&mut waiting.known) || held || waiting.disk.as_deref() == Some(waiting.latest.as_str()) {
            return None;
        }
        self.ends.send(path);
        Some(super::writes_msg::Out::Again { body: waiting.latest.clone(), base: waiting.disk.clone() })
    }

    /// The document `path` was deleted in zendo: a text whose write failed goes with it (S76-16).
    pub(super) fn deleted(&mut self, path: &Path) {
        if self.waiting.get(path).is_some_and(|waiting| waiting.failed) {
            self.waiting.remove(path);
        }
    }

    /// The last write of `path` failed and found no file: the next one is of a new note, which
    /// a file that came meanwhile does not take (NOTE-35, S76-18).
    pub fn new_again(&self, path: &Path) -> bool {
        self.waiting.get(path).is_some_and(|waiting| waiting.failed && waiting.disk.is_none())
    }

    /// The texts whose last write failed, by path, and whether the last load found their file
    /// gone (WRITE-7, S76-12, S76-17).
    pub fn unsaved(&self) -> impl Iterator<Item = (&PathBuf, &String, bool)> {
        self.waiting.iter().filter(|(_, waiting)| waiting.failed).map(|(path, waiting)| (path, &waiting.latest, waiting.gone))
    }

    /// A load found the file of `path` (`there`), or did not (S76-17).
    pub(super) fn seen(&mut self, path: &Path, there: bool) {
        // A new note never had a file: nothing deleted it (S76-22).
        if let Some(waiting) = self.waiting.get_mut(path).filter(|waiting| waiting.failed && waiting.disk.is_some()) {
            waiting.gone = !there;
        }
    }
}
