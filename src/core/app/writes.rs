//! The writes of documents that the runtime has not confirmed yet (chapter 14 of the zendo book).
//! The model shows a text as saved when it asks for the write. This part keeps, for each path,
//! what the file held when the model last knew it and the last text that the model asked for, so
//! that a change of the file from outside is merged with that text and never written over
//! (WRITE-10, WRITE-12, WRITE-13).
use crate::text::ot::Op;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// What goes on when no write of a path waits any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AfterWrite {
    Undo,
    Redo,
    /// The tabs of the note pane change: write mode ends first (TABS-11).
    Tab(TabChange),
}

/// A change of the tabs of the note pane (docs/zendo/panes/tabs.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabChange {
    /// The next tab for 1, the previous for -1, around the ends (TABS-8).
    Step(isize),
    /// The active tab closes (TABS-9).
    Close,
    /// The tab of this index is active (TABS-8, TABS-18).
    Show(usize),
    /// A link opens the file in its tab, or in a new one, at its line from 1 (TABS-1, TABS-2).
    Open { path: PathBuf, line: Option<u32> },
    /// A link to the line, from 1, of the open document: a jump inside it (JUMP-1).
    Jump(u32),
}

#[derive(Debug)]
struct Waiting {
    /// The file as the runtime last told it, or as the model knew it at the first request; none:
    /// no file.
    disk: Option<String>,
    /// The text of the last request.
    latest: String,
    after: Vec<AfterWrite>,
}

/// Texts are without the new lines at their end.
#[derive(Debug, Default)]
pub struct Writes {
    waiting: HashMap<PathBuf, Waiting>,
}

impl Writes {
    /// The model asks for the write of `text` to `path`, and knows that the file holds `known`.
    /// Gives the base of the command: what the file holds when the command runs, if nothing
    /// changes it from outside. That is the text of the request before this one, while one waits.
    fn ask(&mut self, path: &Path, text: &str, known: Option<&str>) -> Option<String> {
        match self.waiting.get_mut(path) {
            Some(waiting) => Some(std::mem::replace(&mut waiting.latest, text.to_string())),
            None => {
                self.waiting.insert(path.to_path_buf(), Waiting { disk: known.map(str::to_string), latest: text.to_string(), after: Vec::new() });
                known.map(str::to_string)
            }
        }
    }

    /// The file of the writes that wait for `old` is `new` now.
    fn renamed(&mut self, old: &Path, new: &Path) {
        if let Some(waiting) = self.waiting.remove(old) {
            self.waiting.insert(new.to_path_buf(), waiting);
        }
    }

    /// `step` goes on when the writes of `path` are done. False when none waits: the caller does
    /// the step at once.
    fn then(&mut self, path: &Path, step: AfterWrite) -> bool {
        self.waiting.get_mut(path).map(|waiting| waiting.after.push(step)).is_some()
    }

    /// The runtime wrote: the file holds `disk`. Gives the steps that go on now, when that was
    /// the last request for the path.
    fn written(&mut self, path: &Path, disk: &str) -> Vec<AfterWrite> {
        let Some(waiting) = self.waiting.get_mut(path) else { return Vec::new() };
        waiting.disk = Some(disk.to_string());
        if waiting.latest != disk {
            return Vec::new();
        }
        self.waiting.remove(path).map(|waiting| waiting.after).unwrap_or_default()
    }

    /// The runtime did not write: the file holds `disk`, which no request of the model made.
    /// Gives the text to write over it: the last request with the change from outside merged in.
    /// None when the model knows this change already, from the answer to an earlier request.
    fn outside(&mut self, path: &Path, disk: &str) -> Option<String> {
        let waiting = self.waiting.get_mut(path)?;
        if waiting.disk.as_deref() == Some(disk) {
            return None;
        }
        let merged = merge(waiting.disk.as_deref().unwrap_or(""), &waiting.latest, disk);
        waiting.disk = Some(disk.to_string());
        waiting.latest = merged.clone();
        Some(merged)
    }

    /// The write of `path` failed: its requests are gone, and so are the steps after them.
    fn failed(&mut self, path: &Path) -> Vec<AfterWrite> {
        self.waiting.remove(path).map(|waiting| waiting.after).unwrap_or_default()
    }

    /// The changes of the tabs wait for no write any more: the answer did not come in time.
    fn drop_tabs(&mut self) -> Vec<AfterWrite> {
        let is_tab = |step: &AfterWrite| matches!(step, AfterWrite::Tab(_));
        let dropped = self.waiting.values().flat_map(|waiting| waiting.after.iter().filter(|step| is_tab(step)).cloned()).collect();
        self.waiting.values_mut().for_each(|waiting| waiting.after.retain(|step| !is_tab(step)));
        dropped
    }

    /// The paths whose writes wait.
    pub fn waiting_paths(&self) -> Vec<PathBuf> {
        self.waiting.keys().cloned().collect()
    }

    /// A write of `path` waits for its answer.
    pub fn waits(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

/// `mine` with the change from `base` to `theirs` in it. When the two changes do not fit
/// together, `mine` stays as it is.
fn merge(base: &str, mine: &str, theirs: &str) -> String {
    let (ours, outside) = (Op::diff(base, mine), Op::diff(base, theirs));
    let (_, over) = Op::transform(&ours, &outside);
    over.apply(mine).unwrap_or_else(|| mine.to_string())
}

#[path = "writes_msg.rs"]
pub(crate) mod writes_msg;

#[cfg(test)]
#[path = "writes_tests.rs"]
mod tests;
