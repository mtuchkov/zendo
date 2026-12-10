//! The files: which documents there are and which one is open, the file tree, the find panel, and
//! the questions about a file (ADR 0008). The files do not see the app: a change in the chat, the
//! sessions or the focus goes back as an `Effect`. The file actions are in `files_ops.rs` and
//! `files_new.rs`, the tree in `files_tree.rs`, its keys in `tree_keys.rs`.
use super::peek::Peek;
use super::{At, Effect, FilePrompt, Find, Latest, Ticket, WorktreeUi};
use crate::docs::notes::{Note, Store};
use crate::docs::tree::Tree;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A place in the open document for the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A row of the screen text.
    Row(usize),
    /// A line of the source.
    Line(usize),
    /// The line of a step, with the output that the step kept: past the end of the file, the
    /// chip window shows it (INTER-15).
    Step { line: usize, output: Option<StepOutput> },
    /// A line of the source that a link names (LINK-10).
    LinkLine(usize),
    /// A place of the screen, and the place of the cursor in the text (DOC-4): the first rows of
    /// a known width put the cursor on it.
    At { scroll: usize, row: usize, col: usize, text: Option<(usize, usize)> },
}

/// The output that a step kept, with the title of the step (ACT-16, INTER-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepOutput {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(smart_default::SmartDefault)]
pub struct Files {
    store: Store,
    /// The documents as the last load from the disk gave them, with the texts that zendo wrote
    /// since then (TICKET-2, TICKET-12).
    notes: Latest<Vec<Note>>,
    /// Where the reader goes when the text of the open document comes.
    place: Option<Place>,
    current: Option<PathBuf>,
    /// The document that shows could not be read, and why (S71-21).
    refused: Option<(PathBuf, String)>,
    /// The document that opens, with the ticket of its open: the current one stays until the
    /// answer comes (DOC-9, DOC-12).
    opening: Option<opening::Opening>,
    opens: u64,
    /// Files opened from the tree outside the notes folder.
    extra: Vec<PathBuf>,
    tree: Tree,
    /// The files that changed since the last visit that counted: the marks of the tree (Δ).
    marks: Latest<std::collections::BTreeSet<PathBuf>>,
    /// The selected row when the wheel scrolled the tree last: the fit leaves the selection off the
    /// screen until the selection changes, or a key or a reveal of the tree comes (FILES-90).
    wheeled: Option<usize>,
    /// The rows of the tree on the screen at the last fit.
    tree_h: usize,
    /// The open document that last showed the selection of the tree again (FILES-90).
    shown_for: Option<PathBuf>,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    find: Find,
    /// `delete`, `f2` or `m` on a file: the question in the status bar; the last question that got
    /// a key, which opens again when its operation waits, with why it waits (B4B-245, B4B-261).
    prompt: Option<FilePrompt>,
    prompt_asked: Option<FilePrompt>,
    prompt_why: Option<(FilePrompt, PathBuf)>,
    /// The folders that the path of the question can go on with, as the runtime listed them.
    folders: ops::Folders,
    /// The worktree views: the popup before a file action, the recap timer.
    worktree: WorktreeUi,
    /// Why `project-structure.toml` does not parse, if it does not.
    structure_error: Option<String>,
    /// The last load of the documents failed, and the user saw it (FAIL-1).
    load_failed: bool,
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
    /// What the looks told of the notes folder, and the files whose read was busy (WRITE-24).
    disk: disk::Watch,
    /// The day of the message that `update` handles: the Notes view groups the notes by their
    /// age (FILES-69).
    today: chrono::NaiveDate,
    /// When the head of git moved last, as the last look found it.
    git: Option<SystemTime>,
    /// No documents came yet: the newest note of the first ones is the open document.
    first: bool,
    /// `m` or `u` held in read mode: the version of `main` or of the disk (FILES-45, FILES-47).
    peek: Peek,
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

    pub fn prompt(&self) -> Option<&FilePrompt> {
        self.prompt.as_ref()
    }

    /// Open a question about a file.
    #[cfg(test)]
    fn ask(&mut self, prompt: FilePrompt) {
        self.prompt = Some(prompt);
    }

    /// Where the reader goes when the text of the open document comes.
    pub fn place(&self) -> Option<&Place> {
        self.place.as_ref()
    }

    /// The date of today, as the last message told it.
    pub fn today(&self) -> chrono::NaiveDate {
        self.today
    }

    pub fn worktree(&self) -> &WorktreeUi {
        &self.worktree
    }

    pub fn peek(&self) -> &Peek {
        &self.peek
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
        if self.peek.on().is_some() {
            return self.peek.note();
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
    fn reload(&mut self) -> Effect {
        // A look that asked for a load after the one that waits: this load reads its change
        // (S75-9).
        self.disk.take_again();
        let (ticket, replaces) = self.notes.start();
        Effect::Load { ticket, replaces, dir: self.store.dir.clone(), extra: self.extra.clone() }
    }

    /// The answer to `reload`: `loaded` is sorted, the newest first, and `gone` are the files
    /// from outside the notes folder that are there no more. A document whose write waits keeps
    /// the text of the model: the disk has it later. False for an answer that is old.
    fn loaded(&mut self, ticket: Ticket, mut loaded: Vec<Note>, gone: &[PathBuf], waits: impl Fn(&Path) -> bool) -> bool {
        let mine: Vec<Note> = self.notes().iter().filter(|n| waits(&n.path)).cloned().collect();
        loaded.retain(|n| !mine.iter().any(|m| m.path == n.path));
        loaded.extend(mine);
        loaded.sort_by_key(|n| std::cmp::Reverse(n.modified));
        if !self.notes.resolve(ticket, loaded) {
            return false;
        }
        self.load_failed = false;
        // The open document stays, also while it has no version in the session (FILES-40).
        let open = self.current.clone();
        self.extra.retain(|p| !gone.contains(p) || open.as_ref() == Some(p));
        self.fill_notes_view(self.today);
        // An open that waits gives the first document itself.
        let first = std::mem::take(&mut self.first) && self.current.is_none() && self.opening.is_none();
        let known = |p: &PathBuf| self.extra.contains(p) || self.notes().iter().any(|n| &n.path == p);
        if first || self.current.as_ref().is_some_and(|p| !known(p)) {
            self.current = self.notes().first().map(|n| n.path.clone());
        }
        true
    }

    /// The answer to `reload` when the notes folder cannot be read: the documents stay as they
    /// are, and the failure shows once, until a load passes (FAIL-1, FAIL-4).
    fn load_failed(&mut self, ticket: Ticket, error: &str) -> Vec<Effect> {
        let kept = self.notes().to_vec();
        if !self.notes.resolve(ticket, kept) {
            return Vec::new();
        }
        let news = !std::mem::replace(&mut self.load_failed, true);
        let said = news.then(|| Effect::flash(format!("the notes stay as they were: {error}"))).flatten();
        [Some(Effect::Loaded), said, self.disk.take_again().then(|| self.reload())].into_iter().flatten().collect()
    }

    fn show_note(&mut self, i: usize) {
        self.as_is = self.as_is.take().filter(|p| *p == self.notes()[i].path);
        self.current = Some(self.notes()[i].path.clone());
        self.drop_open();
    }

    /// `path` shows as it is in each agent session, until another document opens (SPEC-11).
    fn keep_as_is(&mut self, path: PathBuf) {
        self.as_is = Some(path);
    }

    /// `p` is the document that shows as it is.
    pub fn as_is(&self, p: &Path) -> bool {
        self.as_is.as_deref() == Some(p)
    }
}

#[path = "files_tree.rs"]
mod tree;
#[path = "files_text.rs"]
mod text;
#[path = "files_opening.rs"]
mod opening;
#[path = "files_disk.rs"]
pub(crate) mod disk;
#[path = "files_new.rs"]
pub(crate) mod new;
#[path = "files_ops.rs"]
pub(crate) mod ops;
#[path = "tree_keys.rs"]
pub(crate) mod tree_keys;
#[path = "files_msg.rs"]
pub(crate) mod files_msg;
#[path = "tree_msg.rs"]
pub(crate) mod tree_msg;
#[path = "files_field.rs"]
pub(crate) mod field;
#[path = "files_find.rs"]
pub(crate) mod find_part;
#[path = "file_prompt.rs"]
pub(crate) mod file_prompt;

#[cfg(test)]
#[path = "files_state_tests.rs"]
mod tests;
