//! The writes of documents that the runtime has not confirmed yet, a component of the docs group
//! (COMP-1; chapter 14 of the zendo book). The model shows a text as saved when it asks for the
//! write. This part keeps, for each path, what the file held when the model last knew it and the
//! last text that the model asked for, so that a change of the file from outside is merged with
//! that text and never written over (WRITE-10, WRITE-12, WRITE-13).
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::core::shared::AfterWrite;
use crate::text::shared::Shared;
use std::mem;

mod base;
mod choice;
mod ends;
mod msg;
mod outside;
mod view;
pub use base::Base;
pub use msg::{Msg, News, Out};

#[derive(Debug)]
struct Waiting {
    /// The file as the runtime last told it, or as the model knew it at the first request; none:
    /// no file.
    disk: Option<Shared>,
    /// The text of the last request.
    latest: Shared,
    after: Vec<AfterWrite>,
    /// What the file holds is not known: the next change from outside meets the text unless it
    /// is the text (S74-2).
    unknown: bool,
    /// The last write failed: no write runs, and the file still holds `disk`. The exit gives the
    /// text one more try, and the next write goes on `disk` (WRITE-3, WRITE-7, S76-14, S76-15).
    failed: bool,
    /// The last answer of a write of the path was a failure: when the runtime has ended each
    /// request of the path, the path is failed (S76-21).
    last_failed: bool,
    /// An answer told the file that the model knew: when the runtime has ended each request of
    /// the path, the text that waits goes on that file (S76-19).
    known: bool,
    /// The last load did not find the file of a failed write: another program deleted it (S76-17).
    gone: bool,
    /// The paths under which the requests of this text went: the path, and its old names after a
    /// rename or a placed new note (S76-25).
    via: Vec<PathBuf>,
}

impl Waiting {
    /// The text `latest` waits for the file that holds `disk`.
    fn new(disk: Option<Shared>, latest: Shared) -> Self {
        Waiting {
            disk,
            latest,
            after: Vec::new(),
            unknown: false,
            failed: false,
            last_failed: false,
            known: false,
            gone: false,
            via: Vec::new(),
        }
    }
}

/// Texts are the whole texts of the files, with the new lines at their end (WRITE-13), shared with
/// the library and the commands (BUDGET-1).
#[derive(Debug, Default)]
pub struct Writes {
    waiting: HashMap<PathBuf, Waiting>,
    /// The files whose backup waits for the choice of the user: their writes wait (WRITE-26).
    held: BTreeSet<PathBuf>,
    /// A write of this path with this text failed during an exit, and zendo stayed open: the next
    /// exit does not stop for it. A new text of the path or a write that ends clears it (WRITE-7,
    /// S76-3).
    exit_stopped: Vec<(PathBuf, Shared)>,
    /// The requests of each path that the runtime has ended (S76-21).
    ends: ends::Ends,
    /// The files that another program deleted after their write failed, and that the one more
    /// try wrote again (S76-17, S76-24).
    again: Vec<PathBuf>,
    /// The paths whose write waits, sorted, as the writes told them last (`Msg::Settle`).
    told: Vec<PathBuf>,
}

impl Writes {
    /// The model asks for the write of `text` to `path`, and knows that the file holds `known`.
    /// Gives the base of the command: what the file holds when the command runs, if nothing
    /// changes it from outside. That is the text of the request before this one, while one waits.
    fn ask(&mut self, path: &Path, text: Shared, known: Option<Shared>) -> Base {
        self.exit_stopped
            .retain(|(stopped, was)| stopped != path || *was == text);
        self.base_of(path, text, known)
    }

    /// The base of a new request of `text` to `path`.
    fn base_of(&mut self, path: &Path, text: Shared, known: Option<Shared>) -> Base {
        match self.waiting.get_mut(path) {
            // After a failed write, the file holds what it held before it (S76-15).
            Some(waiting) if waiting.failed => {
                (waiting.failed, waiting.latest) = (false, text);
                Base {
                    text: waiting.disk.clone(),
                    queued: false,
                    new: waiting.disk.is_none(),
                }
            }
            Some(waiting) => {
                let before = mem::replace(&mut waiting.latest, text);
                Base {
                    text: Some(before),
                    queued: true,
                    new: false,
                }
            }
            None => {
                let waiting = Waiting::new(known.clone(), text);
                self.waiting.insert(path.to_path_buf(), waiting);
                Base {
                    text: known,
                    queued: false,
                    new: false,
                }
            }
        }
    }

    /// The file of the writes that wait for `old` is `new` now; a file written again has its new
    /// name in the words of the exit.
    fn renamed(&mut self, old: &Path, new: &Path) {
        // A rename of a folder takes the writes of the files in it too (B4B-171).
        let moved = |path: &Path| {
            let rest = path.strip_prefix(old).ok()?;
            Some(if rest.as_os_str().is_empty() {
                new.to_path_buf()
            } else {
                new.join(rest)
            })
        };
        let inside: Vec<PathBuf> = self
            .waiting
            .keys()
            .filter(|path| path.starts_with(old))
            .cloned()
            .collect();
        for path in inside {
            if let (Some(waiting), Some(to)) = (self.waiting.remove(&path), moved(&path)) {
                self.waiting.insert(to, waiting);
            }
        }
        for again in &mut self.again {
            if let Some(to) = moved(again) {
                *again = to;
            }
        }
    }

    /// `step` goes on when the writes of `path` are done. False when none runs, also after a failed
    /// write: the caller does the step at once.
    fn then(&mut self, path: &Path, step: AfterWrite) -> bool {
        let waiting = self.waiting.get_mut(path).filter(|waiting| !waiting.failed);
        waiting.map(|waiting| waiting.after.push(step)).is_some()
    }

    /// The runtime wrote: the file holds `disk`. Gives the steps that go on now, when that was
    /// the last request for the path.
    fn written(&mut self, path: &Path, disk: &Shared) -> Vec<AfterWrite> {
        self.exit_stopped.retain(|(stopped, _)| stopped != path);
        let Some(waiting) = self.waiting.get_mut(path) else {
            return Vec::new();
        };
        (waiting.disk, waiting.last_failed) = (Some(disk.clone()), false);
        // A file that another program deleted after a failed write has the text again (S76-24).
        if mem::take(&mut waiting.gone) && waiting.latest == *disk {
            self.again.push(path.to_path_buf());
        }
        if waiting.latest != *disk {
            return Vec::new();
        }
        self.waiting
            .remove(path)
            .map(|waiting| waiting.after)
            .unwrap_or_default()
    }

    /// What the file `path` held when the model knew it last, and the text that waits for it.
    pub(in crate::core) fn text_of(&self, path: &Path) -> Option<(Option<&str>, &str)> {
        let waiting = self.waiting.get(path)?;
        Some((waiting.disk.as_deref(), &*waiting.latest))
    }

    /// The paths whose writes wait, also after a failure, when they changed since the writes told
    /// them last: they tell them, sorted (WRITE-13).
    fn tell(&mut self) -> Option<Out> {
        let mut waiting: Vec<PathBuf> = self.waiting.keys().cloned().collect();
        waiting.sort();
        (waiting != self.told).then(|| {
            self.told.clone_from(&waiting);
            Out::Waiting(waiting)
        })
    }

    /// A write of `path` waits for an answer of the runtime, or for the choice of a version.
    fn runs(&self, path: &Path) -> bool {
        self.waiting
            .get(path)
            .is_some_and(|waiting| !waiting.failed)
    }

    /// The paths whose writes run: no failed one, and none that waits for a choice.
    fn running_paths(&self) -> Vec<PathBuf> {
        let runs =
            |(path, waiting): &(&PathBuf, &Waiting)| !waiting.failed && !self.held.contains(*path);
        self.waiting
            .iter()
            .filter(runs)
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// A write of `path` waits for its answer.
    pub fn waits(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }

    /// The paths whose writes wait for the choice of a version (WRITE-26).
    pub(in crate::core) fn held_paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.held.iter()
    }

    /// A text of `path` waits, and the text of zendo `zendo` that its backup holds is not it: the
    /// text is in no file (S74-20). The one body of this rule: the storage group asks it with the
    /// text of zendo that the backups hold.
    pub(in crate::core::docs::storage) fn in_no_file(
        &self,
        path: &Path,
        zendo: Option<&str>,
    ) -> bool {
        self.text_of(path)
            .is_some_and(|(_, latest)| zendo != Some(latest))
    }

    /// A backup of `path` that holds the text of zendo `zendo` holds the writes of the file; a
    /// text that waits and that it does not hold is not saved (WRITE-3, S74-20).
    fn held(&mut self, path: PathBuf, zendo: Option<&str>) -> Option<Out> {
        self.hold(path.clone(), None, None);
        self.in_no_file(&path, zendo)
            .then_some(Out::NotWritten(path))
    }

    /// A command of the backup of `path`, which holds the text of zendo `zendo`, failed: it goes
    /// on for a held text in no file that kept a quit once (WRITE-7, S74-26).
    fn backup_failed(&self, path: PathBuf, zendo: Option<&str>) -> Option<Out> {
        let held = self.held.contains(&path) && self.in_no_file(&path, zendo);
        (held && self.stopped_for(&path)).then_some(Out::BackupFailed(path))
    }

    /// The exit stopped once for the text of `path` that waits now (S74-20).
    pub fn stopped_for(&self, path: &Path) -> bool {
        let latest = self.waiting.get(path).map(|waiting| &waiting.latest);
        self.exit_stopped
            .iter()
            .any(|(stopped, text)| stopped == path && latest == Some(text))
    }

    /// No write waits for an answer of the runtime: the writes that wait for the choice of a
    /// version get none, and the exit does not wait for them (S74-20).
    pub fn none_runs(&self) -> bool {
        self.running_paths().is_empty()
    }

    /// A write of `path` failed during an exit, which stopped for it (S76-3).
    fn stop_exit(&mut self, path: PathBuf) {
        let text = self
            .waiting
            .get(&path)
            .map(|w| w.latest.clone())
            .unwrap_or_default();
        self.exit_stopped.retain(|(stopped, _)| *stopped != path);
        self.exit_stopped.push((path, text));
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

#[cfg(test)]
#[path = "writes_tests.rs"]
mod tests;
