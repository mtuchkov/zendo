//! The requests of the writes of each path that the core sent and that the runtime ended. The
//! writer of the runtime does only the last of the requests that wait (WRITE-2), so one answer can
//! stand for several requests; the runtime counts each request that it ended, and the core knows
//! that none is out when the counts are equal (S76-21).
use super::{Out, Writes};
use crate::core::shared::Ticket;
use crate::core::shared::library_io::Cmd as LibraryCmd;
use crate::text::shared;
use std::collections::HashMap;
use std::mem;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub(super) struct Ends {
    sent: HashMap<PathBuf, u64>,
    ended: HashMap<PathBuf, u64>,
    /// The request of each path whose answer failed last: the last request that the failed write
    /// stood for (WRITE-2).
    failed: HashMap<PathBuf, u64>,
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

    /// The requests of `path` that went to the runtime.
    #[cfg(test)]
    pub(super) fn sent_of(&self, path: &Path) -> u64 {
        self.sent.get(path).copied().unwrap_or(0)
    }

    /// The write of `path` that stood for the requests up to `request` failed; with no number told,
    /// the oldest request that is out.
    fn fail(&mut self, path: &Path, request: u64) {
        let oldest = self.ended.get(path).copied().unwrap_or(0) + 1;
        self.failed.insert(path.to_path_buf(), request.max(oldest));
    }

    /// The request of `path` that failed last is the last one that went to the runtime: no newer
    /// request can still tell how the writes of the path end.
    fn failed_last(&self, path: &Path) -> bool {
        let sent = self.sent.get(path).copied().unwrap_or(0);
        self.failed.get(path).is_some_and(|failed| *failed >= sent)
    }

    /// No request of `path` is out.
    pub(super) fn none_out(&self, path: &Path) -> bool {
        self.sent.get(path).copied().unwrap_or(0) <= self.ended.get(path).copied().unwrap_or(0)
    }
}

/// The failed writes: a failure, the end of the requests, and the loads and deletes of their
/// files (WRITE-3, WRITE-7, S76-14 to S76-21).
impl Writes {
    /// The write of `path` that stood for the requests up to `request` failed: its text waits, with
    /// no write that runs, on the file as it was; the steps after it are gone (WRITE-3, S76-14).
    pub(super) fn failed(&mut self, path: &Path, request: u64) {
        // The path is failed when the runtime has ended each of its requests: a later one may
        // still run (S76-19, S76-21).
        if let Some(waiting) = self.waiting.get_mut(path) {
            waiting.last_failed = true;
        }
        self.ends.fail(path, request);
        // A last answer that failed starts no write.
        let _ = self.settle(path);
    }

    /// A request of `path` goes to the runtime: each write that starts, counted in one place, the
    /// write that the docs group builds; the path is no longer failed (S76-25).
    pub(super) fn sent(&mut self, path: &Path) {
        self.ends.send(path);
        if let Some(waiting) = self.waiting.get_mut(path) {
            waiting.failed = false;
            if !waiting.via.iter().any(|via| via == path) {
                waiting.via.push(path.to_path_buf());
            }
        }
    }

    /// The requests of `path` that went to the runtime.
    #[cfg(test)]
    pub(in crate::core) fn sent_of(&self, path: &Path) -> u64 {
        self.ends.sent_of(path)
    }

    /// The last write of `path` failed, also while the runtime has not ended each of its requests
    /// yet, but not while a newer request can still write the text: its text is not saved
    /// (WRITE-3, S76-21).
    pub(in crate::core::docs::storage) fn failed_of(&self, path: &Path) -> bool {
        self.waiting.get(path).is_some_and(|waiting| {
            waiting.failed || (waiting.last_failed && self.ends.failed_last(path))
        })
    }

    /// The runtime ended the requests of the path `path` up to its request `done` (S76-21): each
    /// text whose requests went under that path settles.
    pub(super) fn ended(&mut self, path: &Path, done: u64) -> Vec<super::Out> {
        self.ends.end(path, done);
        let texts: Vec<PathBuf> = self
            .waiting
            .iter()
            .filter(|(key, waiting)| *key == path || waiting.via.iter().any(|via| via == path))
            .map(|(key, _)| key.clone())
            .collect();
        texts
            .into_iter()
            .filter_map(|key| self.settle(&key))
            .collect()
    }

    /// When no request of the text of `path` is out, under any of its paths: a last answer that
    /// failed makes the path failed, and the text that waits goes on the file that an answer told
    /// (S76-19, S76-21, S76-25).
    fn settle(&mut self, path: &Path) -> Option<super::Out> {
        let held = self.held.contains(path);
        let ends = &self.ends;
        let waiting = self
            .waiting
            .get_mut(path)
            .filter(|waiting| waiting.via.iter().all(|via| ends.none_out(via)))?;
        if mem::take(&mut waiting.last_failed) {
            (waiting.failed, waiting.after, waiting.known) = (true, Vec::new(), false);
            return None;
        }
        if !mem::take(&mut waiting.known) || held || waiting.disk.as_ref() == Some(&waiting.latest)
        {
            return None;
        }
        Some(super::Out::Resend {
            path: path.to_path_buf(),
            body: waiting.latest.clone(),
            base: waiting.disk.clone(),
        })
    }

    /// The document `path` was deleted in zendo: a text whose write failed goes with it (S76-16),
    /// and the words of the exit do not name it as written again.
    pub(super) fn deleted(&mut self, path: &Path) {
        if self.waiting.get(path).is_some_and(|waiting| waiting.failed) {
            self.waiting.remove(path);
        }
        self.again.retain(|again| again != path);
    }

    /// The texts whose last write failed, by path, and whether the last load found their file
    /// gone (WRITE-7, S76-12, S76-17).
    pub fn unsaved(&self) -> impl Iterator<Item = (&PathBuf, &shared::Shared, bool)> {
        self.waiting
            .iter()
            .filter(|(_, waiting)| waiting.failed)
            .map(|(path, waiting)| (path, &waiting.latest, waiting.gone))
    }

    /// A load of the documents in `dir` that reads `extra` too also reads the file of each failed
    /// write that it does not read yet, so that its answer names the ones that are gone (S76-22).
    pub(in crate::core::docs::storage) fn load(
        &self,
        ticket: Ticket,
        dir: PathBuf,
        mut extra: Vec<PathBuf>,
        open: Option<PathBuf>,
    ) -> LibraryCmd {
        let failed = self.unsaved().map(|(path, ..)| path);
        let failed: Vec<_> = failed
            .filter(|path| !extra.contains(path))
            .cloned()
            .collect();
        extra.extend(failed);
        LibraryCmd::LoadNotes {
            ticket,
            dir,
            extra,
            open,
        }
    }

    /// The user quits: each text whose write failed goes once more (WRITE-7, S76-12).
    pub(super) fn retries(&self) -> Vec<Out> {
        let retry = |(path, body, _): (&PathBuf, &shared::Shared, bool)| Out::Retry {
            path: path.clone(),
            body: body.clone(),
        };
        self.unsaved().map(retry).collect()
    }

    /// The user quits while the texts of zendo `in_no_file` are in no file: each one that no exit
    /// stopped for stops this one (WRITE-7, S74-20, B4B-94).
    pub(super) fn quit(&mut self, in_no_file: Vec<PathBuf>) -> Option<Out> {
        let lost: Vec<PathBuf> = in_no_file
            .into_iter()
            .filter(|path| !self.stopped_for(path))
            .collect();
        let stays = !lost.is_empty();
        lost.into_iter().for_each(|path| self.stop_exit(path));
        stays.then_some(Out::Stays)
    }

    /// The newest load read or found busy the files `there` and names `gone` as gone: each file of
    /// a failed write that it names is there or not; another file keeps its mark (S76-17, S76-22,
    /// S76-28).
    pub(super) fn saw(&mut self, there: &[PathBuf], gone: &[PathBuf]) {
        let failed: Vec<PathBuf> = self.unsaved().map(|(path, ..)| path.clone()).collect();
        let seen = failed.into_iter().filter_map(|path| {
            match (there.contains(&path), gone.contains(&path)) {
                (true, _) => Some((path, true)),
                (false, true) => Some((path, false)),
                (false, false) => None,
            }
        });
        seen.collect::<Vec<_>>()
            .into_iter()
            .for_each(|(path, there)| self.seen(&path, there));
    }

    /// A load found the file of `path` (`there`), or did not (S76-17).
    pub(super) fn seen(&mut self, path: &Path, there: bool) {
        // A new note never had a file: nothing deleted it (S76-22).
        if let Some(waiting) = self
            .waiting
            .get_mut(path)
            .filter(|waiting| waiting.failed && waiting.disk.is_some())
        {
            waiting.gone = !there;
        }
    }
}
