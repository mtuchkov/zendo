//! What the root reads of the library of documents (COMP-2, COMP-3): its view, and the questions
//! about a path that it answers with plain data.
use super::Docs;
use crate::docs::notes::Note;
use std::path::{Path, PathBuf};

impl Docs {
    /// What the root and the screen read of the library (VIEW-1): the view of the library.
    pub fn library_view(&self) -> crate::core::app::LibraryView<'_> {
        self.files.view()
    }

    /// The document on the screen: the version that a held key shows, else the open one.
    pub fn note(&self) -> Option<&Note> {
        self.files.note()
    }

    /// The place of the open document among the documents.
    pub fn note_index(&self) -> Option<usize> {
        self.files.note_index()
    }

    /// The whole text of the document `path` as the library knows its file.
    pub fn body_of(&self, path: &Path) -> Option<&str> {
        self.files.body_of(path)
    }

    /// The text of the document `path` as the library knows its file, without the new lines at
    /// its end.
    pub fn text_of(&self, path: &Path) -> Option<String> {
        self.files.text_of(path)
    }

    /// The worktree of agent session `n`, from the repo root, when the last look found it
    /// (SESSIONS-23).
    pub fn worktree_of(&self, n: usize) -> Option<PathBuf> {
        self.files.worktree_of(n)
    }

    /// The branch of the checkout that holds `path`, as the last look found it (FILES-65).
    pub fn branch_at(&self, path: &Path) -> Option<String> {
        self.files.branch_at(path)
    }

    /// The file or folder `path` is there, as the last look found it.
    pub fn is_there(&self, path: &Path) -> bool {
        self.files.is_there(path)
    }

    /// `path` is the note of a spec task that shows as it is (SPEC-11).
    pub fn as_is(&self, path: &Path) -> bool {
        self.files.as_is(path)
    }

    /// The path `path` from the root of the repository, when it is in the repository.
    pub fn in_root(&self, path: &Path) -> Option<PathBuf> {
        self.files.in_root(path)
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
        self.files.free_path(dir, title, date, known)
    }

    /// The best folder for the last part of a typed path of the question about a file.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        self.files.complete_folder(text)
    }

    /// The text of the popup before a file action, for agent session `session`; `yes` names the
    /// key of yes (FILES-37, KEYMAP-11).
    pub fn confirm_text(&self, session: usize, yes: &str) -> Option<String> {
        self.files.confirm_text(session, yes)
    }

    /// The documents, the newest first, each with its title (FIND-2).
    pub fn titles(&self) -> Vec<(PathBuf, String)> {
        self.files.titles()
    }

    /// The templates that `project-structure.toml` names, each with the folder that uses it
    /// (STRUCT-13).
    pub fn templates(&self) -> Vec<(String, String)> {
        self.files.templates()
    }

    /// The rules of `project-structure.toml` for the file `rel` of the repository.
    pub fn rules_for(&self, rel: &Path) -> String {
        self.files.rules_for(rel)
    }

    /// The word limit of the file `rel` of the repository that `project-structure.toml` sets.
    pub fn words_for(&self, rel: &Path) -> Option<usize> {
        self.files.words_for(rel)
    }

    /// The forms of a requirement ID that `project-structure.toml` names (FIND-34).
    pub fn tag_patterns(&self) -> Vec<String> {
        self.files.tag_patterns()
    }

    /// The load of the documents that waits for its answer (TICKET-1).
    pub fn waiting_load(&self) -> Option<crate::core::shared::Ticket> {
        self.files.waiting_load()
    }
}
