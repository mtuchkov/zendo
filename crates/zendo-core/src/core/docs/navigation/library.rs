//! The library of documents, a component of the docs group (COMP-1, COMP-8; ADR 0008): which
//! documents there are and which one is open, the open of a document, the questions about a file,
//! the held key of another version and what the looks at the disk found. It reads no other
//! component: a change in the chat, the sessions or the focus goes to its parent as an `Out`, its
//! commands go up as `Out::Do`, and the runtime answers them with its news (COMP-3, COMP-6). The
//! file actions are in `ops.rs` and `new.rs`, what it gives the tree in `structure.rs`.
use crate::core::shared::note::{Facts, Note, Store};
use crate::core::shared::structure::Structure;
use crate::core::shared::{At, Latest, Place, Ticket};
use peek::Peek;
use prompt::FilePrompt;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};
use std::mem;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use worktree::WorktreeUi;

#[derive(smart_default::SmartDefault)]
pub struct Library {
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
    /// Library opened from the tree outside the notes folder.
    extra: Vec<PathBuf>,
    /// The files whose write waits, as the storage group told them last (WRITE-13).
    writes_wait: Vec<PathBuf>,
    /// The files that changed since the last visit that counted: the marks of the tree (Δ).
    marks: Latest<BTreeSet<PathBuf>>,
    /// The number of the changes of the notes and of the day, for the Notes view (FILES-69).
    notes_rev: u64,
    /// The number of the change of the notes that the tree has (FILES-69).
    notes_given: u64,
    /// `delete`, `f2` or `m` on a file: the question in the status bar; the last question that got
    /// a key, which opens again when its operation waits, with why it waits (B4B-245, B4B-261).
    prompt: Option<FilePrompt>,
    prompt_asked: Option<FilePrompt>,
    prompt_why: Option<(FilePrompt, PathBuf)>,
    /// The count of the folder of a delete that the question waits for (FILES-127, TICKET-1).
    counting: folder::Counting,
    /// The folders whose delete the runtime has not answered: write mode does not start on a file
    /// in them (FILES-129).
    deleting: Vec<PathBuf>,
    /// The folders of deletes that did not finish that go back now, and what the status bar says
    /// of them once all went (FILES-151).
    left: left::Report,
    /// The actions of the tree that `tree.undo` takes back (FILES-136).
    history: undo::History,
    /// The folders that the path of the question can go on with, as the runtime listed them.
    folders: ops::Folders,
    /// The worktree views: the popup before a file action, the recap timer.
    worktree: WorktreeUi,
    /// The project structure, and why `project-structure.toml` does not parse, if it does not.
    structure: Option<Structure>,
    structure_error: Option<String>,
    /// The last load of the documents failed, and the user saw it (FAIL-1).
    load_failed: bool,
    structure_seen: Option<SystemTime>,
    /// The root is a git repository, as the last look at the disk found it.
    repo: bool,
    /// The active agent session, as the root told it last: a look follows its checkout (FILES-38,
    /// FILES-42).
    session: usize,
    /// The agent sessions whose worktree is there (SESSIONS-23).
    worktrees: BTreeSet<usize>,
    /// The branch of the checkout of each path that a look named; none: no branch, or not told
    /// yet (FILES-65).
    branches: HashMap<PathBuf, Option<String>>,
    /// The open document, while its file is not there (FILES-40).
    missing: Option<PathBuf>,
    /// The paths that the screen names and that the last look did not find.
    absent: BTreeSet<PathBuf>,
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
    asked: BTreeSet<PathBuf>,
    /// What the looks told of the notes folder, and the files whose read was busy (WRITE-24).
    disk: disk::Watch,
    /// The day of the message that `update` handles: the Notes view groups the notes by their
    /// age (FILES-69).
    today: chrono::NaiveDate,
    /// When the head of git moved last, as the last look found it.
    git: Option<SystemTime>,
    /// The stamps of the files of the rules of git, as the last look found them (TABS-22).
    rule_stamps: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
    /// No documents came yet: the newest note of the first ones is the open document.
    first: bool,
    /// `m` or `u` held in read mode: the version of `main` or of the disk (FILES-45, FILES-47).
    peek: Peek,
    /// What the sync of the notes repository wants the user to know, as the runtime told last.
    sync: Option<String>,
    /// The note of a spec task: it shows as the user wrote it in each agent session, not in the
    /// version of the session, until another document opens (SPEC-11).
    as_is: Option<PathBuf>,
}

impl Library {
    /// The documents of the repository `root` and of the notes folder `dir` at the time `at`, before
    /// a document came: the runtime loads them, and the newest note is the open document then.
    pub fn blank(root: PathBuf, dir: PathBuf, at: At) -> Self {
        Self {
            store: Store::new(root, dir),
            today: at.today(),
            first: true,
            ..Self::default()
        }
    }

    pub fn notes(&self) -> &[Note] {
        self.notes.value()
    }

    /// The open document.
    pub fn current(&self) -> Option<&PathBuf> {
        self.current.as_ref()
    }

    /// The path of the open document: the unit tests read it.
    #[cfg(test)]
    pub fn current_path(&self) -> Option<&Path> {
        self.current.as_deref()
    }

    /// The question about a file: the unit tests read it.
    #[cfg(test)]
    pub fn prompt(&self) -> Option<&FilePrompt> {
        self.prompt.as_ref()
    }

    /// The ticket of the count of a folder that the question waits for: the unit tests answer it.
    #[cfg(test)]
    pub fn count_ticket(&self) -> u64 {
        self.counting.ticket
    }

    /// Open a question about a file.
    #[cfg(test)]
    fn ask(&mut self, prompt: FilePrompt) {
        self.prompt = Some(prompt);
    }

    /// Where the reader goes when the text of the open document comes: the unit tests read it.
    #[cfg(test)]
    pub fn place(&self) -> Option<&Place> {
        self.place.as_ref()
    }

    /// The date of today, as the last message told it: the unit tests read it; the tree takes it
    /// with the notes (`Out::Notes`).
    #[cfg(test)]
    pub fn today(&self) -> chrono::NaiveDate {
        self.today
    }

    /// The error of the last read of `project-structure.toml`: the unit tests read it.
    #[cfg(test)]
    pub fn structure_error(&self) -> Option<&str> {
        self.structure_error.as_deref()
    }

    /// The path of a file from the root of the store, as text.
    pub fn rel(&self, p: &Path) -> String {
        self.store.rel(p).display().to_string()
    }

    /// The document on the screen: the version that a held key shows, else the open one.
    fn note(&self) -> Option<&Note> {
        if self.peek.on().is_some() {
            return self.peek.note();
        }
        let p = self.current.as_ref()?;
        self.notes().iter().find(|n| &n.path == p)
    }

    /// The facts of the document on the screen (VIEW-1).
    pub fn note_facts(&self) -> Option<Facts<'_>> {
        self.note().map(Note::facts)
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
    fn reload(&mut self) -> Out {
        // A look that asked for a load after the one that waits: this load reads its change
        // (S75-9).
        self.disk.take_again();
        let (ticket, replaces) = self.notes.start();
        Out::Load {
            ticket,
            replaces,
            dir: self.store.dir.clone(),
            extra: self.extra.clone(),
            open: None,
        }
    }

    /// The answer to `reload`: `loaded` is sorted, the newest first, and `gone` are the files
    /// from outside the notes folder that are there no more. A document whose write waits keeps
    /// the text of the model: the disk has it later. `held`: the document that write mode holds,
    /// which stays open while its file is gone, and follows a new note with its text, a rename
    /// from outside (TOOLS-16). None for an answer that is old; else the move that it found.
    fn loaded(
        &mut self,
        ticket: Ticket,
        mut loaded: Vec<Note>,
        (gone, held): (&[PathBuf], Option<&Path>),
        waits: impl Fn(&Path) -> bool,
    ) -> Option<Option<Out>> {
        let renamed = self.renamed_held(held, &loaded);
        let mine: Vec<Note> = self
            .notes()
            .iter()
            .filter(|n| waits(&n.path))
            .cloned()
            .collect();
        loaded.retain(|n| !mine.iter().any(|m| m.path == n.path));
        loaded.extend(mine);
        loaded.sort_by_key(|n| Reverse(n.modified));
        if !self.notes.resolve(ticket, loaded) {
            return None;
        }
        self.load_failed = false;
        // The open document stays, also while it has no version in the session (FILES-40).
        let open = self.current.clone();
        self.extra
            .retain(|p| !gone.contains(p) || open.as_ref() == Some(p));
        self.notes_changed();
        // An open that waits gives the first document itself.
        let first = mem::take(&mut self.first) && self.current.is_none() && self.opening.is_none();
        let known =
            |p: &PathBuf| self.extra.contains(p) || self.notes().iter().any(|n| &n.path == p);
        let held = held.filter(|p| self.current.as_deref() == Some(*p));
        if first || self.current.as_ref().is_some_and(|p| !known(p)) && held.is_none() {
            self.current = self.notes().first().map(|n| n.path.clone());
        }
        Some(renamed.map(|(old, target)| {
            self.moved(&old, &target);
            Out::MovedOutside { old, target }
        }))
    }

    /// The note that the file of the open document `held` became: the load has no file of that
    /// name, and has one new note, which the library did not know, with the text of that
    /// document, which is not empty (TOOLS-16). The old name and the new one; none for two such
    /// notes, an empty text or a rename with an edit: the document stays as after a delete.
    fn renamed_held(&self, held: Option<&Path>, loaded: &[Note]) -> Option<(PathBuf, PathBuf)> {
        let old = held.filter(|p| self.current.as_deref() == Some(*p))?;
        let text = self.notes().iter().find(|n| n.path == old)?.body();
        let known = |p: &Path| self.notes().iter().any(|n| n.path == p);
        if text.trim().is_empty() || loaded.iter().any(|n| n.path == old) {
            return None;
        }
        let mut copies = loaded
            .iter()
            .filter(|n| !known(&n.path) && n.body() == text);
        match (copies.next(), copies.next()) {
            (Some(n), None) => Some((old.to_path_buf(), n.path.clone())),
            _ => None,
        }
    }

    /// The documents of the load `ticket` came: the paths that are `gone`, that keep the text of
    /// the model (`waiting`), whose read a second zendo held (`busy`), and the document that write
    /// mode holds (`held`). A move that the load found goes first: the editors follow it before
    /// they take the load (TOOLS-16).
    fn load_came(
        &mut self,
        ticket: Ticket,
        notes: Vec<Note>,
        (gone, waiting, busy): (Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>),
        held: Option<PathBuf>,
    ) -> Vec<Out> {
        let waits = |path: &Path| waiting.iter().any(|w| w == path);
        let Some(moved) = self.loaded(ticket, notes, (&gone, held.as_deref()), waits) else {
            return Vec::new();
        };
        self.disk.busy(busy);
        let again = self.disk.take_again().then(|| self.reload());
        [moved, Some(Out::Loaded), again]
            .into_iter()
            .flatten()
            .collect()
    }

    /// The answer to `reload` when the notes folder cannot be read: the documents stay as they
    /// are, and the failure shows once, until a load passes (FAIL-1, FAIL-4).
    fn load_failed(&mut self, ticket: Ticket, error: &str) -> Vec<Out> {
        let kept = self.notes().to_vec();
        if !self.notes.resolve(ticket, kept) {
            return Vec::new();
        }
        let news = !mem::replace(&mut self.load_failed, true);
        let said = news
            .then(|| out::flash(format!("the notes stay as they were: {error}")))
            .flatten();
        [
            Some(Out::Loaded),
            said,
            self.disk.take_again().then(|| self.reload()),
        ]
        .into_iter()
        .flatten()
        .collect()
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

mod disk;
mod field;
pub(in crate::core) mod folder;
mod left;
mod msg;
pub use msg::{Answer, Cmd, Msg, News};
mod new;
mod news;
mod opening;
mod ops;
mod out;
pub use out::Out;
pub(in crate::core::docs) mod peek;
pub(in crate::core::docs) mod prompt;
mod structure;
mod text;
mod undo;
mod update;
pub(in crate::core::docs) mod view;
pub use view::View;
pub(in crate::core::docs) mod worktree;
pub use worktree::{RECAP_EVERY, TreeAct};

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
