//! What the root and the screen read of the navigation group (VIEW-1): the views of the library,
//! the tree and the find panel, and the questions about a path that the library answers with plain
//! data (COMP-2, COMP-3). The docs group asks the navigation group for them.
use super::Docs;
use crate::core::docs::navigation::{find, library};
use crate::core::shared;
use crate::core::shared::base_window::BaseView;
use crate::core::shared::note::Facts;
use crate::core::shared::tree_view::TreeView;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

impl Docs {
    /// What the root and the screen read of the library (VIEW-1): the view of the library.
    pub fn library_view(&self) -> library::View<'_> {
        self.navigation.view()
    }

    /// What the screen draws of the file tree (VIEW-1): the view of the tree.
    pub fn tree_view(&self) -> TreeView<'_> {
        self.navigation.tree_view()
    }

    /// What the screen draws of the find panel (FIND-1): the view of the panel.
    pub fn find_view(&self) -> find::View<'_> {
        self.navigation.find_view()
    }

    /// The name of the base of the checkout `dir`: the chosen one, else the one that git counted
    /// from last for it (FILES-96, FILES-97).
    pub fn base_name(&self, dir: &Path) -> Option<String> {
        self.navigation.base_name(dir)
    }

    /// The base that the user chose for the checkout `dir` (FILES-93, FILES-100).
    pub fn tree_base_of(&self, dir: &Path) -> Option<String> {
        self.navigation.tree_base_of(dir)
    }

    /// The moves that zendo made, for the state (FILES-87).
    pub fn tree_moves(&self) -> Vec<(PathBuf, PathBuf)> {
        self.navigation.tree_moves()
    }

    /// The open tree was never filled, or has to fill again.
    pub fn tree_stale(&self) -> bool {
        self.navigation.tree_stale()
    }

    /// The worktree that a worktree view lists, with its base and the name of its base, for its
    /// recap (FILES-29, FILES-100).
    pub fn tree_recap(&self) -> Option<(PathBuf, Option<String>, String)> {
        self.navigation.tree_recap()
    }

    /// The checkout of the name of the worktree changed view that is a button now (FILES-91).
    pub fn base_armed(&self) -> Option<&Path> {
        self.navigation.base_armed()
    }

    /// The base window is open (FILES-92).
    pub fn base_open(&self) -> bool {
        self.navigation.base_open()
    }

    /// What the base window shows, while it is open (FILES-92).
    pub fn base_view(&self) -> Option<BaseView> {
        self.navigation.base_view()
    }

    /// The warning of a structure file that does not parse, while it does not (FAIL-4).
    pub fn structure_warning(&self) -> Option<String> {
        self.navigation.structure_warning()
    }

    /// The facts of the document on the screen: the version that a held key shows, else the open
    /// one.
    pub fn note_facts(&self) -> Option<Facts<'_>> {
        self.navigation.note_facts()
    }

    /// The place of the open document among the documents.
    pub fn note_index(&self) -> Option<usize> {
        self.navigation.note_index()
    }

    /// The whole text of the document `path` as the library knows its file.
    pub fn body_of(&self, path: &Path) -> Option<&str> {
        self.navigation.body_of(path)
    }

    /// The text of the document `path` as the library knows its file, without the new lines at
    /// its end.
    pub fn text_of(&self, path: &Path) -> Option<String> {
        self.navigation.text_of(path)
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.navigation.worktree_of(n)
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.navigation.branch_at(path)
    }

    /// The file or folder `path` is there, as the last look found it.
    pub fn is_there(&self, path: &Path) -> bool {
        self.navigation.is_there(path)
    }

    /// `path` is the note of a spec task that shows as it is (SPEC-11).
    pub fn as_is(&self, path: &Path) -> bool {
        self.navigation.as_is(path)
    }

    /// The path `path` from the root of the repository, when it is in the repository.
    pub fn in_root(&self, path: &Path) -> Option<PathBuf> {
        self.navigation.in_root(path)
    }

    /// A path for a note with `title` in `dir` that no document of the library has and that
    /// `known` does not take (NOTE-35).
    pub fn free_path(
        &self,
        dir: &Path,
        title: &str,
        date: chrono::NaiveDate,
        known: impl Fn(&Path) -> bool,
    ) -> PathBuf {
        self.navigation.free_path(dir, title, date, known)
    }

    /// The best folder for the last part of a typed path of the question about a file.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        self.navigation.complete_folder(text)
    }

    /// The text of the popup before a file action, for agent session `session`; `yes` names the
    /// key of yes (FILES-37, KEYMAP-11).
    pub fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        self.navigation.confirm_text(session, yes)
    }

    /// The documents, the newest first, each with its title (FIND-2).
    pub fn titles(&self) -> Vec<(PathBuf, String)> {
        self.navigation.titles()
    }

    /// The templates that `project-structure.toml` names, each with the folder that uses it
    /// (STRUCT-13).
    pub fn templates(&self) -> Vec<(String, String)> {
        self.navigation.templates()
    }

    /// The rules of `project-structure.toml` for the file `rel` of the repository.
    pub fn rules_for(&self, rel: &Path) -> String {
        self.navigation.rules_for(rel)
    }

    /// The word limit of the file `rel` of the repository that `project-structure.toml` sets.
    pub fn words_for(&self, rel: &Path) -> Option<usize> {
        self.navigation.words_for(rel)
    }

    /// The forms of a requirement ID that `project-structure.toml` names (FIND-34).
    pub fn tag_patterns(&self) -> Vec<String> {
        self.navigation.tag_patterns()
    }

    /// The document that the user chose: the one that opens, else the open one (DOC-12).
    pub fn chosen_document(&self) -> Option<&PathBuf> {
        self.navigation.chosen_document()
    }

    /// `path` is the open document, and no other one opens (DOC-12).
    pub fn shows(&self, path: &Path) -> bool {
        self.navigation.shows(path)
    }

    /// The screen waits for a look to follow the active agent session (FILES-38, TABS-3).
    pub fn follows(&self) -> bool {
        self.navigation.follows()
    }

    /// The move that the operation of the open question about a file waits for (B4B-261).
    pub fn prompt_waits(&self) -> Option<&Path> {
        self.navigation.prompt_waits()
    }

    /// When zendo looks next whether the recap of the worktree is out of date; none: now
    /// (FILES-29).
    pub fn recap_next(&self) -> Option<Instant> {
        self.navigation.recap_next()
    }

    /// When the head of git moved, as the last look found it (TABS-22).
    pub fn head_moved(&self) -> Option<SystemTime> {
        self.navigation.head_moved()
    }

    /// The stamps of the files of the rules of git, as the last look found them (TABS-22).
    pub fn rule_stamps(&self) -> Vec<(PathBuf, Option<(SystemTime, u64)>)> {
        self.navigation.rule_stamps()
    }

    /// The number of the last look that the library asked for: the source of the disk looks with
    /// it (SUB-3).
    pub fn last_look(&self) -> u64 {
        self.navigation.last_look()
    }

    /// The load of the documents that waits for its answer (TICKET-1).
    pub fn waiting_load(&self) -> Option<shared::Ticket> {
        self.navigation.waiting_load()
    }
}
