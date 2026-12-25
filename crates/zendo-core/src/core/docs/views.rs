//! The queries of the docs group: what the view, the runtime and the root read of its children.
use super::Docs;
#[cfg(test)]
use crate::core::docs::editor::Writer;
#[cfg(any(test, feature = "testing"))]
use crate::core::docs::large;
use crate::core::docs::tabs::Tabs;
use crate::core::docs::{conflicts, find, work};
use crate::core::shared::note::Note;
use crate::text::shared as text_shared;
use std::path::{Path, PathBuf};

impl Docs {
    /// The notes of the library: the documents of the notes folder and of the repository (ADR
    /// 0008).
    pub fn library_notes(&self) -> &[Note] {
        self.library.notes()
    }

    /// Write mode starts on the document that opens: true once its answer comes. The unit tests
    /// of the root read it.
    #[cfg(test)]
    pub(in crate::core) fn writes_when_open(&self) -> bool {
        self.library.writes_when_open()
    }

    /// What the screen draws of the find panel (FIND-1): the view of the panel.
    pub fn find_view(&self) -> find::View<'_> {
        self.find.view()
    }

    /// The note pane and the float: the unit tests of the pillar read the model.
    #[cfg(test)]
    pub(in crate::core::docs) fn writer(&self) -> &Writer {
        &self.writer
    }

    /// What the question of a backup that waits for the choice of the user shows (WRITE-18 to
    /// WRITE-20): the view of the backups.
    pub fn conflicts_view(&self) -> conflicts::View {
        self.conflicts.view()
    }

    /// A backup of `path` waits for the choice of the user: a move, a rename or a delete of the
    /// file waits too (WRITE-26).
    pub fn backup_holds(&self, path: &Path) -> bool {
        self.conflicts.holds(path)
    }

    /// The load that waited when the model asked for the write of `text` to `path` still waits:
    /// it may have read the file before the write ended (WRITE-31, S75-4, S75-9).
    pub fn load_from_before(&self, path: &Path, text: &text_shared::Shared) -> bool {
        self.load_before
            .before(path, text, self.library.waiting_load())
    }

    /// The writes that wait for the answer of a move, each with the move, as its old and new names:
    /// the exit names them when it gives them up (B4B-91).
    pub fn writes_held_by_moves(&self) -> Vec<(PathBuf, (PathBuf, PathBuf))> {
        self.moving
            .held_writes()
            .map(|(path, after)| (path.clone(), after.clone()))
            .collect()
    }

    /// The moves that the disk refused during a quit, with their words (B4B-90).
    pub fn moves_refused(&self) -> &[String] {
        &self.moving.2
    }

    /// A text of zendo that waits for the choice of a version and that no file holds: its path
    /// (S74-20); the first of `texts_in_no_file`.
    pub fn text_in_no_file(&self) -> Option<PathBuf> {
        self.texts_in_no_file().into_iter().next()
    }

    /// Each document whose write waits for the choice of a version and whose text no file holds
    /// (B4B-81).
    pub fn texts_in_no_file(&self) -> Vec<PathBuf> {
        let lost = |path: &&PathBuf| {
            self.writes
                .text_of(path)
                .is_some_and(|(_, latest)| self.conflicts.text_of_zendo(path) != Some(latest))
        };
        self.writes.held_paths().filter(lost).cloned().collect()
    }

    /// The undo history keeps the document `rel`: its name is taken (UNDO-4, NOTE-35).
    pub fn has_log(&self, rel: &str) -> bool {
        self.logs.has(rel)
    }

    /// The delta and the visit that counts: the unit tests read them.
    #[cfg(test)]
    pub fn work(&self) -> &work::Work {
        &self.work
    }

    /// What the screen shows of the delta pane: the view of the work.
    pub fn work_view(&self) -> work::View {
        self.work.view()
    }

    /// The tabs of the note pane of agent session `session`, when it has some.
    pub fn tabs(&self, session: usize) -> Option<&Tabs> {
        self.tabs.get(&session)
    }

    /// The tabs of each agent session.
    pub fn all_tabs(&self) -> impl Iterator<Item = (usize, &Tabs)> {
        self.tabs.iter().map(|(session, tabs)| (*session, tabs))
    }

    /// The large documents, and the read view of the one that the note pane shows (A6b draft): the
    /// unit tests read them (`app::testing::large_docs_of` for the runtime).
    #[cfg(any(test, feature = "testing"))]
    pub(in crate::core) fn large(&self) -> &large::LargeDocs {
        &self.large
    }

    /// The read view of the large document that the note pane shows, while it is the current
    /// document: the unit tests read it (`app::testing::large_view` for the runtime).
    #[cfg(any(test, feature = "testing"))]
    pub(in crate::core) fn large_view(&self) -> Option<&large::View> {
        self.large
            .shown()
            .filter(|view| self.library.current().map(PathBuf::as_path) == Some(view.path()))
    }
}
