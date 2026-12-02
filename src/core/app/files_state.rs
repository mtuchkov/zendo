//! The files: which documents there are and which one is open, the file tree, the find panel, and
//! the questions about a file (ADR 0008). The files do not see the app: a change in the chat, the
//! sessions or the focus goes back as an `Effect`. The file actions are in `files_ops.rs` and
//! `files_new.rs`, the tree in `files_tree.rs`, its keys in `tree_keys.rs`.
use super::version::Peek;
use super::{At, Effect, FilePrompt, Find, Latest, Ticket, WorktreeUi};
use crate::docs::notes::{Note, Store};
use crate::docs::tree::Tree;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A place in the open document for the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A row of the screen text.
    Row(usize),
    /// A line of the source.
    Line(usize),
    /// A place of the screen, and the place of the cursor in the text (DOC-4): the first rows of
    /// a known width put the cursor on it.
    At { scroll: usize, row: usize, col: usize, text: Option<(usize, usize)> },
}

#[derive(smart_default::SmartDefault)]
pub struct Files {
    store: Store,
    /// The documents as the last load from the disk gave them, with the texts that zendo wrote
    /// since then (TICKET-2, TICKET-12).
    notes: Latest<Vec<Note>>,
    /// Where the reader goes when the text of the open document comes.
    pub(crate) place: Option<Place>,
    current: Option<PathBuf>,
    /// The document that opens, with the ticket of its open: the current one stays until the
    /// answer comes (DOC-9, DOC-12).
    opening: Option<(u64, PathBuf)>,
    opens: u64,
    /// Files opened from the tree outside the notes folder.
    extra: Vec<PathBuf>,
    tree: Tree,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    pub(super) find: Find,
    /// `delete`, `f2` or `m` on a file: the question in the status bar.
    prompt: Option<FilePrompt>,
    /// The folders that the path of the question can go on with, as the runtime listed them.
    folders: ops::Folders,
    /// The worktree views: the popup before a file action, the recap timer.
    pub(super) worktree: WorktreeUi,
    /// Why `project-structure.toml` does not parse, if it does not.
    structure_error: Option<String>,
    structure_seen: Option<SystemTime>,
    /// The root is a git repository, as the last look at the disk found it.
    repo: bool,
    /// The agent sessions whose worktree is there (SESSIONS-23).
    worktrees: std::collections::BTreeSet<usize>,
    /// The branch of the checkout of each path that a look named; none: no branch, or not told
    /// yet (FILES-65).
    branches: std::collections::HashMap<PathBuf, Option<String>>,
    /// The open document, while its file is not there (FILES-40).
    missing: Option<PathBuf>,
    /// The paths that the screen names and that the last look did not find.
    absent: std::collections::BTreeSet<PathBuf>,
    /// The answer of the look with this number, or of a later one, makes the screen follow the
    /// active agent session.
    follow: Option<u64>,
    /// The number of the last look that the model asked for, and of the newest answer that it
    /// has.
    looks: u64,
    looked: u64,
    /// The text of the prompt file of the repository, as the last look found it.
    first_words: Option<String>,
    /// The paths that a look was asked about.
    asked: std::collections::BTreeSet<PathBuf>,
    /// Notes folder fingerprint (count and newest change), checked every second.
    disk: (usize, Option<SystemTime>),
    /// The day of the message that `update` handles: the Notes view groups the notes by their
    /// age (FILES-69).
    pub(crate) today: chrono::NaiveDate,
    /// When the head of git moved last, as the last look found it.
    git: Option<SystemTime>,
    /// No documents came yet: the newest note of the first ones is the open document.
    first: bool,
    /// `m` or `u` held in read mode: the version of `main` or of the disk (FILES-45, FILES-47).
    pub(super) peek: Peek,
    /// The git branch of the repository at the start.
    branch: Option<String>,
    /// What the sync of the notes repository wants the user to know, as the runtime told last.
    sync: Option<String>,
    /// The open document that the tree showed last (FILES-58); none: the tree shows it again.
    followed: Option<PathBuf>,
    /// The note of a spec task: it shows as the user wrote it in each agent session, not in the
    /// version of the session, until another document opens (SPEC-11).
    as_is: Option<PathBuf>,
}

impl Files {
    /// The files of the store at the time `at`, before a document came: the runtime loads
    /// them, and the newest note is the open document then.
    pub fn blank(store: Store, at: At) -> Self {
        Self { store, today: at.today(), first: true, ..Self::default() }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn notes(&self) -> &[Note] {
        self.notes.value()
    }

    /// The open document.
    pub fn current(&self) -> Option<&PathBuf> {
        self.current.as_ref()
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.current.as_deref()
    }

    pub fn find(&self) -> &Find {
        &self.find
    }

    pub fn find_mut(&mut self) -> &mut Find {
        &mut self.find
    }

    pub fn prompt(&self) -> Option<&FilePrompt> {
        self.prompt.as_ref()
    }

    /// The text field of the open question, for the keys of the field.
    pub(crate) fn prompt_field(&mut self) -> Option<&mut crate::text::field::Field> {
        self.prompt.as_mut()?.field_mut()
    }

    /// Open a question about a file.
    pub fn ask(&mut self, prompt: FilePrompt) {
        self.prompt = Some(prompt);
    }

    pub fn worktree(&self) -> &WorktreeUi {
        &self.worktree
    }

    pub fn worktree_mut(&mut self) -> &mut WorktreeUi {
        &mut self.worktree
    }

    pub fn peek(&self) -> &Peek {
        &self.peek
    }

    pub fn peek_mut(&mut self) -> &mut Peek {
        &mut self.peek
    }

    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    pub fn set_branch(&mut self, branch: Option<String>) {
        self.branch = branch;
    }

    /// The runtime told what the notes sync wants the user to know, if anything.
    pub fn set_sync(&mut self, label: Option<String>) {
        self.sync = label;
    }

    /// What the notes sync wants the user to know, if anything.
    pub fn sync_label(&self) -> Option<String> {
        self.sync.clone()
    }

    pub fn structure_error(&self) -> Option<&str> {
        self.structure_error.as_deref()
    }

    /// The path of a file from the root of the store, as text.
    pub fn rel(&self, p: &Path) -> String {
        self.store.rel(p).display().to_string()
    }

    /// The document on the screen: the version that a held key shows, else the open one.
    pub fn note(&self) -> Option<&Note> {
        if self.peek.on.is_some() {
            return self.peek.note.value().as_ref();
        }
        let p = self.current.as_ref()?;
        self.notes().iter().find(|n| &n.path == p)
    }

    pub fn note_index(&self) -> Option<usize> {
        let p = self.current.as_ref()?;
        self.notes().iter().position(|n| &n.path == p)
    }

    /// Read the notes again, and the files opened outside the notes folder that still exist.
    /// Ask the runtime for the documents as they are on the disk: the notes of the notes folder,
    /// and the files opened from outside it. An answer to an older request is discarded
    /// (TICKET-1). The load goes to the parent.
    #[must_use]
    pub fn reload(&mut self) -> Effect {
        let (ticket, _) = self.notes.start();
        Effect::Load { ticket, dir: self.store.dir.clone(), extra: self.extra.clone() }
    }

    /// The answer to `reload`: `loaded` is sorted, the newest first, and `gone` are the files
    /// from outside the notes folder that are there no more. A document whose write waits keeps
    /// the text of the model: the disk has it later. False for an answer that is old.
    pub fn loaded(&mut self, ticket: Ticket, mut loaded: Vec<Note>, gone: &[PathBuf], waits: impl Fn(&Path) -> bool) -> bool {
        let mine: Vec<Note> = self.notes().iter().filter(|n| waits(&n.path)).cloned().collect();
        loaded.retain(|n| !mine.iter().any(|m| m.path == n.path));
        loaded.extend(mine);
        loaded.sort_by_key(|n| std::cmp::Reverse(n.modified));
        if !self.notes.resolve(ticket, loaded) {
            return false;
        }
        // The open document stays, also while it has no version in the session (FILES-40).
        let open = self.current.clone();
        self.extra.retain(|p| !gone.contains(p) || open.as_ref() == Some(p));
        self.fill_notes_view(self.today);
        let first = std::mem::take(&mut self.first) && self.current.is_none();
        let known = |p: &PathBuf| self.extra.contains(p) || self.notes().iter().any(|n| &n.path == p);
        if first || self.current.as_ref().is_some_and(|p| !known(p)) {
            self.current = self.notes().first().map(|n| n.path.clone());
        }
        true
    }

    pub fn show_note(&mut self, i: usize) {
        self.as_is = self.as_is.take().filter(|p| *p == self.notes()[i].path);
        self.current = Some(self.notes()[i].path.clone());
    }

    /// `path` shows as it is in each agent session, until another document opens (SPEC-11).
    pub fn keep_as_is(&mut self, path: PathBuf) {
        self.as_is = Some(path);
    }

    /// `p` is the document that shows as it is.
    pub fn as_is(&self, p: &Path) -> bool {
        self.as_is.as_deref() == Some(p)
    }

    /// The open of `path`: one command reads, parses and wraps it, and the current document
    /// stays until its answer (DOC-9, DOC-12); the current document again asks for nothing.
    pub fn open(&mut self, path: PathBuf) -> Option<Effect> {
        self.as_is = self.as_is.take().filter(|p| *p == path);
        if self.current.as_ref() == Some(&path) {
            self.opening = None;
            return None;
        }
        self.opens += 1;
        self.opening = Some((self.opens, path.clone()));
        Some(Effect::Open { ticket: self.opens, text: self.text_of(&path), path })
    }

    /// The answer of the open `ticket`: `path` is the current document, with `text` in the library
    /// when it had none. False for an answer that is not of the open of now.
    pub fn opened(&mut self, ticket: u64, path: PathBuf, text: Option<String>, at: chrono::DateTime<chrono::Local>) -> bool {
        if self.opening.as_ref().is_none_or(|(t, p)| *t != ticket || *p != path) {
            return false;
        }
        self.opening = None;
        if let Some(text) = text.filter(|_| self.text_of(&path).is_none()) {
            self.has_text(path.clone(), &text, at);
        }
        // A file that the library does not know, also one that is not there: the loads look at
        // it from now on (FILES-40, FILES-44).
        if !self.notes().iter().any(|n| n.path == path) && !self.extra.contains(&path) {
            self.extra.push(path.clone());
        }
        self.current = Some(path);
        true
    }

    /// The document that opens, while its answer has not come.
    pub fn opening(&self) -> Option<&PathBuf> {
        self.opening.as_ref().map(|(_, path)| path)
    }
}

#[path = "files_tree.rs"]
mod tree;
#[path = "files_text.rs"]
mod text;
#[path = "files_disk.rs"]
pub(crate) mod disk;
#[path = "files_new.rs"]
pub(crate) mod new;
#[path = "files_ops.rs"]
pub(crate) mod ops;
#[path = "tree_keys.rs"]
pub(crate) mod tree_keys;

#[cfg(test)]
#[path = "files_state_tests.rs"]
mod tests;
