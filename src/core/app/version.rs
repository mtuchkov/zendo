//! The document of the session (docs/zendo/files/files-worktree-note.md): the note pane shows, and a
//! question names, the version of the open document in the checkout of the active agent session;
//! `m` and `u` held in read mode show the version of `main` and of the main checkout on disk.
use super::*;
use crate::docs::tree::worktree;
use crate::setup::state::LastDoc;

/// A held key is up when no auto-repeat came for this long: before the first repeat, and after it
/// (FILES-46).
const FIRST_REPEAT: Duration = Duration::from_millis(700);
const NEXT_REPEAT: Duration = Duration::from_millis(250);

/// The version that a held key shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Other {
    /// The last commit of `main` (FILES-45).
    Main,
    /// The main checkout on disk (FILES-47).
    Disk,
}

impl Other {
    /// The name of the version in the head of the note and in the message when it does not exist.
    pub fn name(self) -> &'static str {
        match self {
            Other::Main => "main",
            Other::Disk => "disk",
        }
    }
}

/// `m` or `u` held in read mode: the version it shows, and when its last auto-repeat came.
pub struct Peek {
    pub on: Option<Other>,
    pub last: Option<Instant>,
    repeated: bool,
    /// The other version, when the runtime read it; none while it comes, and when there is none.
    pub note: Latest<Option<Note>>,
}

impl Default for Peek {
    fn default() -> Self {
        Peek { on: None, last: None, repeated: false, note: Latest::new(None) }
    }
}

impl App {
    /// The path of a file of the repo without its worktree: `.worktrees/1/docs/a.md` → `docs/a.md`.
    /// None outside the repo.
    pub fn doc_rel(&self, p: &Path) -> Option<String> {
        let rel = p.strip_prefix(&self.cfg.root).ok()?.to_string_lossy().into_owned();
        Some(worktree::split(&rel).map_or(rel.clone(), |(_, rest)| rest.to_string()))
    }

    /// The version of a file in the checkout of the active agent session: its worktree, or the main
    /// checkout while it has none (FILES-38, FILES-42). A file outside the repo stays as it is, and
    /// so does the note of a spec task while it is the open document (SPEC-11).
    pub fn session_path(&self, p: &Path) -> PathBuf {
        let Some(doc) = self.doc_rel(p).filter(|_| !self.docs.files.as_is(p)) else { return p.to_path_buf() };
        match self.docs.files.worktree_of(self.state.session) {
            Some(wt) => self.cfg.root.join(wt).join(doc),
            None => self.cfg.root.join(doc),
        }
    }

    /// The file of a new note: in the notes folder of the checkout of the session; the notes of a
    /// notes repo outside the repo stay there (FILES-49).
    pub fn new_note_path(&self, title: &str) -> PathBuf {
        self.docs.files.free_path(&self.session_path(&self.docs.files.store().dir), title, self.now.today(), |path| self.name_known(path))
    }

    /// zendo has a history for the file `path`: it is the name of a note, also when the lists
    /// of the model do not have it. Its undo history, its place in the recent files and its
    /// thread stay with that note: a new note gets a different name (NOTE-35).
    pub(crate) fn name_known(&self, path: &Path) -> bool {
        let (rel, state) = (self.rel(path), &self.state);
        self.docs.logs.get(&rel).is_some() || state.files.contains_key(&rel) || state.recent.iter().any(|r| r.path == rel) || state.session(&self.cfg.threads_key(), &rel).is_some()
    }

    /// The open document has no version in the checkout of the session (FILES-40).
    pub fn doc_missing(&self) -> bool {
        self.docs.files.peek.on.is_none() && self.docs.files.open_missing()
    }

    /// After a change of the agent session: the last document of that session, else the open
    /// document, in the version of that session (FILES-39, FILES-41, FILES-50, FILES-51).
    pub(crate) fn follow_session(&mut self) {
        if self.open_session_doc() {
            return;
        }
        if let Some(p) = self.docs.files.current().map(|p| self.session_path(p)).filter(|p| self.docs.files.current() != Some(p)) {
            self.open_file(p);
        }
    }

    /// The last document of the active session, where the user left it (FILES-50, FILES-54,
    /// FILES-55). False when the session has none in its checkout.
    pub(crate) fn open_session_doc(&mut self) -> bool {
        let Some((p, last)) = session_doc(self) else { return false };
        if self.docs.files.current() != Some(&p) {
            self.open_file(p);
        }
        if self.docs.writer.mode() == Mode::Read {
            self.when_open(Place::At { scroll: last.scroll, row: last.row, col: last.col });
        }
        true
    }

    /// A file on the screen is the last document of the active session, and in read mode the place
    /// in it too. The state file changes with a new document; the place goes to it with the next
    /// save (FILES-50, FILES-52, FILES-54).
    pub(crate) fn track_session_doc(&mut self, p: &Path) {
        // A document without a file is the last document of no session.
        if self.docs.files.body_of(p).is_none() {
            return;
        }
        let (doc, read) = (doc_key(self, p), self.docs.writer.mode() == Mode::Read);
        let (scroll, row, col) = (self.docs.writer.view().scroll(), self.docs.writer.view().row(), self.docs.writer.view().col());
        let last = self.state.session_docs.entry(self.state.session).or_default();
        let new = last.path != doc;
        if new {
            *last = LastDoc { path: doc, ..LastDoc::default() };
        }
        if read {
            (last.scroll, last.row, last.col) = (scroll, row, col);
        }
        if new {
            crate::app::cmd::save_state(self);
        }
    }

    /// A rename or a move in zendo: the sessions whose last document it was keep it (FILES-53).
    pub(crate) fn rename_session_docs(&mut self, old: &Path, new: &Path) {
        let (old, new) = (doc_key(self, old), doc_key(self, new));
        self.state.session_docs.values_mut().filter(|d| d.path == old).for_each(|d| d.path = new.clone());
    }

    /// `m` or `u` in read mode: show the other version, or note one more auto-repeat of the key.
    pub(crate) fn peek_at(&mut self, other: Other) {
        self.docs.files.peek.last = Some(self.now.instant);
        if self.docs.files.peek.on == Some(other) {
            self.docs.files.peek.repeated = true;
            return;
        }
        *self.docs.files.peek.note.edit() = None;
        self.docs.files.peek.on = Some(other);
        self.docs.files.peek.repeated = false;
        // The note of the document in the last commit of `main`, or in the main checkout on disk
        // (FILES-48): the runtime reads it.
        let Some(doc) = self.docs.files.current().and_then(|p| self.doc_rel(p)) else { return };
        let (ticket, _) = self.docs.files.peek.note.start();
        let source = match other {
            Other::Disk => crate::docs::disk::Source::File(self.cfg.root.join(&doc)),
            Other::Main => crate::docs::disk::Source::Main { root: self.cfg.root.clone(), doc },
        };
        self.out.push(Cmd::Read { why: Why::Peek(other, ticket), source });
    }

    /// The other version came, for the key that is still held.
    pub(crate) fn peeked(&mut self, other: Other, ticket: Ticket, text: Option<String>) {
        let doc = self.docs.files.current().and_then(|p| self.doc_rel(p)).filter(|_| self.docs.files.peek.on == Some(other));
        let note = doc.zip(text).map(|(doc, body)| {
            let title = notes::title_of(&body).unwrap_or_else(|| doc.clone());
            Note { path: self.cfg.root.join(&doc), title, created: None, modified: self.now.local, body }
        });
        self.docs.files.peek.note.resolve(ticket, note);
    }

    /// The held key went up, or another key came: the version of the session again.
    pub(crate) fn peek_end(&mut self) {
        self.docs.files.peek.on = None;
        *self.docs.files.peek.note.edit() = None;
    }

    /// A key event while `m` or `u` is held: its release or another key ends the hold. True when
    /// the event is done with.
    pub(crate) fn peek_key(&mut self, k: &KeyEvent) -> bool {
        let up = k.kind == ratatui::crossterm::event::KeyEventKind::Release;
        let held = matches!(self.keys.get::<crate::keys::ReadAct>(k), Some(crate::keys::ReadAct::PeekMain | crate::keys::ReadAct::PeekDisk));
        if self.docs.files.peek.on.is_some() && (up || !held) {
            self.peek_end();
        }
        up
    }

    /// The time at which the held key counts as up, when no auto-repeat comes before.
    pub(crate) fn peek_ends_at(&self) -> Option<Instant> {
        let wait = if self.docs.files.peek.repeated { NEXT_REPEAT } else { FIRST_REPEAT };
        self.docs.files.peek.on.map(|_| self.docs.files.peek.last.map_or(self.now.instant, |last| last + wait + Duration::from_millis(1)))
    }

    /// No auto-repeat of the held key came for a while: it is up (FILES-46).
    pub(crate) fn peek_tick(&mut self) {
        let wait = if self.docs.files.peek.repeated { NEXT_REPEAT } else { FIRST_REPEAT };
        if self.docs.files.peek.on.is_some() && self.docs.files.peek.last.is_none_or(|last| self.now.since(last) > wait) {
            self.peek_end();
        }
    }
}

/// The last document of the active session in its checkout, while it exists there (FILES-51).
fn session_doc(app: &App) -> Option<(PathBuf, LastDoc)> {
    let last = app.state.session_docs.get(&app.state.session)?;
    let p = app.session_path(&app.cfg.root.join(&last.path));
    app.docs.files.is_there(&p).then(|| (p, last.clone()))
}

/// The key of a document in the state: its path in the repo without the worktree, else its
/// whole path.
fn doc_key(app: &App, p: &Path) -> String {
    let p = app.cfg.root.join(p);
    app.doc_rel(&p).unwrap_or_else(|| p.display().to_string())
}
