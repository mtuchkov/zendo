//! The facts of the navigation group, which the docs group reads to route its messages and to
//! answer the root and the runtime: the models stay in the group (MODEL-2, PILLAR-4).
use super::{Navigation, find};
use crate::core::shared;
use crate::core::shared::base_window::BaseView;
use crate::core::shared::note::Facts;
#[cfg(test)]
use crate::core::shared::note::Note;
use crate::core::shared::tree_view::TreeView;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

impl Navigation {
    /// The warning of a structure file that does not parse, while it does not (FAIL-4).
    pub(in crate::core::docs) fn structure_warning(&self) -> Option<String> {
        self.library.structure_warning()
    }

    /// The facts of the document on the screen: the version that a held key shows, else the open
    /// one.
    pub(in crate::core::docs) fn note_facts(&self) -> Option<Facts<'_>> {
        self.library.note_facts()
    }

    /// The place of the open document among the documents.
    pub(in crate::core::docs) fn note_index(&self) -> Option<usize> {
        self.library.note_index()
    }

    /// The whole text of the document `path` as the library knows its file.
    pub(in crate::core::docs) fn body_of(&self, path: &Path) -> Option<&str> {
        self.library.body_of(path)
    }

    /// The text of the document `path` as the library knows its file, without the new lines at
    /// its end.
    pub(in crate::core::docs) fn text_of(&self, path: &Path) -> Option<String> {
        self.library.text_of(path)
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub(in crate::core::docs) fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.library.worktree_of(n)
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub(in crate::core::docs) fn branch_at(&self, path: &Path) -> Option<String> {
        self.library.branch_at(path)
    }

    /// The file or folder `path` is there, as the last look found it.
    pub(in crate::core::docs) fn is_there(&self, path: &Path) -> bool {
        self.library.is_there(path)
    }

    /// `path` is the note of a spec task that shows as it is (SPEC-11).
    pub(in crate::core::docs) fn as_is(&self, path: &Path) -> bool {
        self.library.as_is(path)
    }

    /// The path `path` from the root of the repository, when it is in the repository.
    pub(in crate::core::docs) fn in_root(&self, path: &Path) -> Option<PathBuf> {
        self.library.in_root(path)
    }

    /// A path for a note with `title` in `dir` that no document of the library has and that
    /// `known` does not take (NOTE-35).
    pub(in crate::core::docs) fn free_path(
        &self,
        dir: &Path,
        title: &str,
        date: chrono::NaiveDate,
        known: impl Fn(&Path) -> bool,
    ) -> PathBuf {
        self.library.free_path(dir, title, date, known)
    }

    /// The best folder for the last part of a typed path of the question about a file.
    pub(in crate::core::docs) fn complete_folder(&self, text: &str) -> Option<String> {
        self.library.complete_folder(text)
    }

    /// The text of the popup before a file action, for agent session `session`; `yes` names the
    /// key of yes (FILES-37, KEYMAP-11).
    pub(in crate::core::docs) fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        self.library.confirm_text(session, yes)
    }

    /// The documents, the newest first, each with its title (FIND-2).
    pub(in crate::core::docs) fn titles(&self) -> Vec<(PathBuf, String)> {
        self.library.titles()
    }

    /// The templates that `project-structure.toml` names, each with the folder that uses it
    /// (STRUCT-13).
    pub(in crate::core::docs) fn templates(&self) -> Vec<(String, String)> {
        self.library.templates()
    }

    /// The rules of `project-structure.toml` for the file `rel` of the repository.
    pub(in crate::core::docs) fn rules_for(&self, rel: &Path) -> String {
        self.library.rules_for(rel)
    }

    /// The word limit of the file `rel` of the repository that `project-structure.toml` sets.
    pub(in crate::core::docs) fn words_for(&self, rel: &Path) -> Option<usize> {
        self.library.words_for(rel)
    }

    /// The forms of a requirement ID that `project-structure.toml` names (FIND-34).
    pub(in crate::core::docs) fn tag_patterns(&self) -> Vec<String> {
        self.library.tag_patterns()
    }

    /// The document that the user chose: the one that opens, else the open one (DOC-12).
    pub(in crate::core::docs) fn chosen_document(&self) -> Option<&PathBuf> {
        self.library.chosen()
    }

    /// `path` is the open document, and no other one opens (DOC-12).
    pub(in crate::core::docs) fn shows(&self, path: &Path) -> bool {
        self.library.shows(path)
    }

    /// The screen waits for a look to follow the active agent session (FILES-38, TABS-3).
    pub(in crate::core::docs) fn follows(&self) -> bool {
        self.library.follows()
    }

    /// The move that the operation of the open question about a file waits for (B4B-261).
    pub(in crate::core::docs) fn prompt_waits(&self) -> Option<&Path> {
        self.library.prompt_waits()
    }

    /// When zendo looks next whether the recap of the worktree is out of date; none: now
    /// (FILES-29).
    pub(in crate::core::docs) fn recap_next(&self) -> Option<Instant> {
        self.library.recap_next()
    }

    /// When the head of git moved, as the last look found it (TABS-22).
    pub(in crate::core::docs) fn head_moved(&self) -> Option<SystemTime> {
        self.library.head_moved()
    }

    /// The stamps of the files of the rules of git, as the last look found them (TABS-22).
    pub(in crate::core::docs) fn rule_stamps(&self) -> Vec<(PathBuf, Option<(SystemTime, u64)>)> {
        self.library.rule_stamps().to_vec()
    }

    /// The number of the last look that the library asked for: the source of the disk looks with
    /// it (SUB-3).
    pub(in crate::core::docs) fn last_look(&self) -> u64 {
        self.library.last_look()
    }

    /// The load of the documents that waits for its answer (TICKET-1).
    pub(in crate::core::docs) fn waiting_load(&self) -> Option<shared::Ticket> {
        self.library.waiting_load()
    }

    /// The open document (DOC-12).
    pub(in crate::core::docs) fn current(&self) -> Option<&PathBuf> {
        self.library.current()
    }

    /// What the screen draws of the find panel (FIND-1): the view of the panel.
    pub(in crate::core::docs) fn find_view(&self) -> find::View<'_> {
        self.find.view()
    }

    /// What the screen draws of the file tree (VIEW-1): the view of the tree.
    pub(in crate::core::docs) fn tree_view(&self) -> TreeView<'_> {
        self.tree.view()
    }

    /// The name of the base of the checkout `dir`: the chosen one, else the one that git counted
    /// from last for it (FILES-96, FILES-97).
    pub(in crate::core::docs) fn base_name(&self, dir: &Path) -> Option<String> {
        self.tree.base_name(dir)
    }

    /// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
    pub(in crate::core::docs) fn tree_base_of(&self, dir: &Path) -> Option<String> {
        self.tree.base_of(dir)
    }

    /// The moves that zendo made, for the state (FILES-87).
    pub(in crate::core::docs) fn tree_moves(&self) -> Vec<(PathBuf, PathBuf)> {
        self.tree.own_moves()
    }

    /// The open tree was never filled, or has to fill again.
    pub(in crate::core::docs) fn tree_stale(&self) -> bool {
        self.tree.stale()
    }

    /// The worktree that a worktree view lists, with its base and the name of its base (FILES-29,
    /// FILES-100).
    pub(in crate::core::docs) fn tree_recap(&self) -> Option<(PathBuf, Option<String>, String)> {
        self.tree.recap()
    }

    /// The checkout of the name of the worktree changed view that is a button now (FILES-91).
    pub(in crate::core::docs) fn base_armed(&self) -> Option<&Path> {
        self.base_pick.armed_dir()
    }

    /// The base window is open (FILES-92).
    pub(in crate::core::docs) fn base_open(&self) -> bool {
        self.base_pick.is_open()
    }

    /// What the base window shows, while it is open (FILES-92).
    pub(in crate::core::docs) fn base_view(&self) -> Option<BaseView> {
        self.base_pick.view()
    }
}

/// The facts of the models of the group that only the unit tests of the docs group read.
#[cfg(test)]
impl Navigation {
    /// Write mode starts on the document that opens: true once its answer comes.
    pub(in crate::core::docs) fn writes_when_open(&self) -> bool {
        self.library.writes_when_open()
    }

    /// The documents of the library.
    pub(in crate::core::docs) fn notes(&self) -> &[Note] {
        self.library.notes()
    }

    /// The day that the library takes as today (FILES-69).
    pub(in crate::core::docs) fn today(&self) -> chrono::NaiveDate {
        self.library.today()
    }

    /// The error of the structure file that does not parse (FAIL-4).
    pub(in crate::core::docs) fn structure_error(&self) -> Option<&str> {
        self.library.structure_error()
    }
}
