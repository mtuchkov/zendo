//! The facts of the storage group, which the docs group reads to route its messages and to answer
//! the root and the runtime: the models stay in the group (MODEL-2, PILLAR-4).
use super::Storage;
use crate::core::shared::Ticket;
use crate::text::shared as text_shared;
use std::path::{Path, PathBuf};

impl Storage {
    /// No write of a document runs (S76-36).
    pub(in crate::core::docs) fn writes_none_run(&self) -> bool {
        self.writes.none_runs()
    }

    /// The files whose write runs: no failed one, and none that waits for a choice.
    pub(in crate::core::docs) fn writes_running(&self) -> Vec<PathBuf> {
        self.writes.view().running
    }

    /// The files whose last write failed: their text is not saved (WRITE-7).
    pub(in crate::core::docs) fn writes_failed(&self) -> Vec<PathBuf> {
        self.writes.view().failed
    }

    /// The files that another program deleted after their write failed, and that a write of zendo
    /// made again (S76-17, S76-22).
    pub(in crate::core::docs) fn writes_again(&self) -> Vec<PathBuf> {
        self.writes.view().again
    }

    /// The files whose write waits: a load has no news of them (WRITE-13).
    pub(in crate::core::docs) fn waiting_paths(&self) -> Vec<PathBuf> {
        self.writes.waiting_paths()
    }

    /// The files of the texts whose write failed: each load looks whether they are there (S76-22).
    pub(in crate::core::docs) fn unsaved_paths(&self) -> Vec<PathBuf> {
        self.writes
            .unsaved()
            .map(|(path, ..)| path.clone())
            .collect()
    }

    /// No write and no backup of `path` waits: the editors take a change of its file (WRITE-12).
    pub(in crate::core::docs) fn settled(&self, path: &Path) -> bool {
        !self.writes.waits(path) && !self.conflicts.holds(path)
    }

    /// A backup of `path` waits for the choice of the user: a move, a rename or a delete of the
    /// file waits too (WRITE-26).
    pub(in crate::core::docs) fn backup_holds(&self, path: &Path) -> bool {
        self.conflicts.holds(path)
    }

    /// The load `waiting` waited when the model asked for the write of `text` to `path`, and still
    /// waits: it may have read the file before the write ended (WRITE-31, S75-4, S75-9).
    pub(in crate::core::docs) fn load_from_before(
        &self,
        path: &Path,
        text: &text_shared::Shared,
        waiting: Option<Ticket>,
    ) -> bool {
        self.load_before.before(path, text, waiting)
    }

    /// Each document whose write waits for the choice of a version and whose text no file holds
    /// (B4B-81).
    pub(in crate::core::docs) fn texts_in_no_file(&self) -> Vec<PathBuf> {
        let lost = |path: &&PathBuf| {
            self.writes
                .text_of(path)
                .is_some_and(|(_, latest)| self.conflicts.text_of_zendo(path) != Some(latest))
        };
        self.writes.held_paths().filter(lost).cloned().collect()
    }

    /// The warning of the texts of zendo in no file that kept the quit once: it holds while they
    /// wait for the choice of a version (WRITE-34, FAIL-4).
    pub(in crate::core::docs) fn quit_warning(&self) -> Option<String> {
        let held = self.texts_in_no_file().into_iter();
        let held: Vec<PathBuf> = held.filter(|p| self.writes.stopped_for(p)).collect();
        stays_words(&held)
    }

    /// The undo history keeps the document `rel`: its name is taken (UNDO-4, NOTE-35).
    pub(in crate::core::docs) fn has_log(&self, rel: &str) -> bool {
        self.logs.has(rel)
    }

    /// The writes that wait for the answer of a move, each with the move, as its old and new names
    /// (B4B-91).
    pub(in crate::core::docs) fn writes_held_by_moves(&self) -> Vec<(PathBuf, (PathBuf, PathBuf))> {
        self.moving
            .held_writes()
            .map(|(path, after)| (path.clone(), after.clone()))
            .collect()
    }

    /// The moves that the disk refused during a quit, with their words (B4B-90).
    pub(in crate::core::docs) fn moves_refused(&self) -> &[String] {
        &self.moving.2
    }

    /// A move of `path` that the core asked for waits for its answer (S76-30).
    pub(in crate::core::docs) fn moves_from(&self, path: &Path) -> bool {
        self.moving.from(path)
    }

    /// A move that the core asked for waits for its answer (S76-36).
    pub(in crate::core::docs) fn moves_wait(&self) -> bool {
        self.moving.any()
    }

    /// The moves that wait for their answers, as their old and new names, in the order of their
    /// asks (S76-38). With `sent` false only the held ones, which never went to the runtime.
    pub(in crate::core::docs) fn moves_waiting(&self, sent: bool) -> Vec<(PathBuf, PathBuf)> {
        self.moving
            .0
            .iter()
            .filter(|ask| sent || !ask.sent)
            .map(|ask| (ask.old.clone(), ask.new.clone()))
            .collect()
    }

    /// A move that the core asked for goes to `path` and waits for its answer (S76-35).
    pub(in crate::core::docs) fn moves_into(&self, path: &Path) -> bool {
        self.moving.goes_to(path)
    }

    /// A move that the core asked for goes to `path`, into the folder `path`, or to a name that
    /// holds `path`, and waits for its answer (S76-37, S76-40, S76-41).
    pub(in crate::core::docs) fn moves_under(&self, path: &Path) -> bool {
        self.moving.goes_under(path)
    }

    /// The moves that wait for the move to `path`, in order (S76-34).
    pub(in crate::core::docs) fn held_after(&self, path: &Path) -> Vec<(PathBuf, PathBuf)> {
        self.moving.held_after(path)
    }

    /// The old name of a move of the tree that waits and that a file operation of the tree on
    /// `path` would reach (B4B-221, B4B-222).
    pub(in crate::core::docs) fn tree_moves_under(&self, path: &Path) -> Option<PathBuf> {
        self.moving.tree_under(path)
    }

    /// The names of the waiting move that the runtime has as `old` and `new`, as they are now
    /// (B4B-190).
    pub(in crate::core::docs) fn moves_now(
        &self,
        old: &Path,
        new: &Path,
    ) -> Option<(PathBuf, PathBuf)> {
        self.moving.now(old, new)
    }
}

/// The facts of the models of the group that only the unit tests of the docs group read.
#[cfg(test)]
impl Storage {
    /// A write of `path` waits for its answer or for a choice.
    pub(in crate::core::docs) fn write_waits(&self, path: &Path) -> bool {
        self.writes.waits(path)
    }

    /// For each text whose write failed, whether its file is gone.
    pub(in crate::core::docs) fn unsaved_marks(&self) -> Vec<bool> {
        self.writes.unsaved().map(|(_, _, gone)| gone).collect()
    }

    /// The texts whose write failed.
    pub(in crate::core::docs) fn unsaved_texts(&self) -> Vec<String> {
        self.writes
            .unsaved()
            .map(|(_, text, _)| text.to_string())
            .collect()
    }

    /// The writes of `path` that went to the runtime.
    pub(in crate::core::docs) fn sent_of(&self, path: &Path) -> u64 {
        self.writes.sent_of(path)
    }

    /// No write waits for its answer with the load that waited for it.
    pub(in crate::core::docs) fn loads_empty(&self) -> bool {
        self.load_before.is_empty()
    }

    /// The writes of `path` that wait for an answer with the load that waited for them.
    pub(in crate::core::docs) fn loads_of(&self, path: &Path) -> usize {
        self.load_before.len(path)
    }

    /// The time of the last save of the history of `rel`.
    pub(in crate::core::docs) fn log_at(
        &self,
        rel: &str,
    ) -> Option<chrono::DateTime<chrono::Local>> {
        self.logs.get(rel).map(|doc| doc.at)
    }
}

/// The words of the texts of zendo in no file `held` that keep the quit once.
fn stays_words(held: &[PathBuf]) -> Option<String> {
    let name = |path: &PathBuf| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let names: Vec<String> = held.iter().map(name).collect();
    (!names.is_empty()).then(|| {
        format!(
            "{}: the text of zendo is in no file: it waits for the choice of a version; choose it, or quit again to leave without it",
            names.join(", ")
        )
    })
}
