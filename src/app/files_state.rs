//! The files: which documents there are and which one is open, the file tree, the find panel, and
//! the questions about a file (ADR 0008). The files do not see the app: a change in the chat, the
//! sessions or the focus goes back as an `Effect`. The file actions are in `files_ops.rs` and
//! `files_new.rs`, the tree in `files_tree.rs`, its keys in `tree_keys.rs`.
use super::version::Peek;
use super::{At, Cmd, Effect, FilePrompt, Find, Latest, Ticket, WorktreeUi};
use crate::docs::notes::{Note, Store};
use crate::docs::tree::Tree;
use crate::setup::sync::Syncer;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// A place in the open document for the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A row of the screen text.
    Row(usize),
    /// A line of the source.
    Line(usize),
    At { scroll: usize, row: usize, col: usize },
}

#[derive(smart_default::SmartDefault)]
pub struct Files {
    store: Store,
    /// The documents as the last load from the disk gave them, with the texts that zendo wrote
    /// since then (TICKET-2, TICKET-12).
    notes: Latest<Vec<Note>>,
    /// The commands that the files ask for; the app gives them to the runtime with its own.
    pub(crate) asks: Vec<Cmd>,
    /// Where the reader goes when the text of the open document comes.
    pub(crate) place: Option<Place>,
    current: Option<PathBuf>,
    /// Files opened from the tree outside the notes folder.
    extra: Vec<PathBuf>,
    tree: Tree,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    pub(super) find: Find,
    /// `delete`, `f2` or `m` on a file: the question in the status bar.
    prompt: Option<FilePrompt>,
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
    /// Notes folder fingerprint (count and newest change), checked every second.
    disk: (usize, Option<SystemTime>),
    /// The day of the message that `update` handles: the Notes view groups the notes by their
    /// age (FILES-69).
    #[default(At::default().today())]
    pub(crate) today: chrono::NaiveDate,
    /// When the disk was checked last; none: the next tick checks it.
    #[default(Some(At::default().instant))]
    disk_checked: Option<Instant>,
    /// `m` or `u` held in read mode: the version of `main` or of the disk (FILES-45, FILES-47).
    pub(super) peek: Peek,
    /// The git branch of the repository at the start.
    branch: Option<String>,
    /// Commits and pushes the notes repo in the background.
    syncer: Option<Syncer>,
    /// The open document that the tree showed last (FILES-58); none: the tree shows it again.
    followed: Option<PathBuf>,
    /// The note of a spec task: it shows as the user wrote it in each agent session, not in the
    /// version of the session, until another document opens (SPEC-11).
    as_is: Option<PathBuf>,
}

impl Files {
    /// The notes of the store; the newest one is the open document.
    pub fn start(store: Store) -> anyhow::Result<Self> {
        let notes = store.load_all()?;
        let current = notes.first().map(|n| n.path.clone());
        Ok(Self { store, notes: Latest::new(notes), current, ..Self::default() })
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

    pub fn set_syncer(&mut self, syncer: Option<Syncer>) {
        self.syncer = syncer;
    }

    /// The syncer, for its last run at the quit.
    pub fn take_syncer(&mut self) -> Option<Syncer> {
        self.syncer.take()
    }

    /// What the notes sync wants the user to know, if anything.
    pub fn sync_label(&self) -> Option<String> {
        self.syncer.as_ref().and_then(|s| s.state().label())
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
    /// (TICKET-1).
    pub fn reload(&mut self) {
        let (ticket, _) = self.notes.start();
        self.asks.push(Cmd::LoadNotes { ticket, dir: self.store.dir.clone(), extra: self.extra.clone() });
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
        let known = |p: &PathBuf| self.extra.contains(p) || self.notes().iter().any(|n| &n.path == p);
        if self.current.as_ref().is_some_and(|p| !known(p)) {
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

    /// The file is the open document; a file outside the notes is read.
    pub fn open(&mut self, path: PathBuf) {
        self.as_is = self.as_is.take().filter(|p| *p == path);
        self.current = Some(path.clone());
        if !self.notes().iter().any(|n| n.path == path) && !self.extra.contains(&path) {
            self.extra.push(path);
            self.reload();
        }
    }

    /// The document `path` has the text `body` since `at`: zendo asked for its write. The open
    /// document stays. A note in a worktree is not in the notes of the store (FILES-49).
    pub fn has_text(&mut self, path: PathBuf, body: &str, at: chrono::DateTime<chrono::Local>) {
        if !path.starts_with(&self.store.dir) && !self.extra.contains(&path) {
            self.extra.push(path.clone());
        }
        let note = Note::of(&path, body.to_string(), at);
        let notes = self.notes.edit();
        match notes.iter_mut().find(|n| n.path == path) {
            Some(known) => *known = note,
            None => notes.push(note),
        }
        notes.sort_by_key(|n| std::cmp::Reverse(n.modified));
        self.fill_notes_view(self.today);
    }

    /// The editor saved the document `path` with the text `body`: it is the open document.
    pub fn saved(&mut self, path: PathBuf, body: &str, at: chrono::DateTime<chrono::Local>) {
        self.has_text(path.clone(), body, at);
        self.as_is = self.as_is.take().filter(|p| *p == path);
        self.current = Some(path);
    }

    /// The text of the document `path` as the model knows its file, without the new lines at
    /// its end; none: the model knows no file.
    pub fn text_of(&self, path: &Path) -> Option<String> {
        self.body_of(path).map(|body| body.trim_end_matches('\n').to_string())
    }

    /// The whole text of the document `path` as the model knows its file: a note, or a file that
    /// was open in this run.
    pub fn body_of(&self, path: &Path) -> Option<&str> {
        self.notes().iter().find(|n| n.path == path).map(|n| n.body.as_str())
    }

    /// The float and the screen behind it each have an open document, or none, and its mark
    /// that it shows as it is (SPEC-11).
    pub(crate) fn swap_current(&mut self, other: &mut Option<PathBuf>, as_is: &mut Option<PathBuf>) {
        std::mem::swap(&mut self.current, other);
        std::mem::swap(&mut self.as_is, as_is);
    }

}

#[path = "files_tree.rs"]
mod tree;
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
