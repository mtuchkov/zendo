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

/// The path of a file of the repo without its worktree: `.worktrees/1/docs/a.md` → `docs/a.md`.
/// None outside the repo.
pub fn doc_rel(app: &App, p: &Path) -> Option<String> {
    let rel = p.strip_prefix(&app.cfg.root).ok()?.to_string_lossy().into_owned();
    Some(worktree::split(&rel).map_or(rel.clone(), |(_, rest)| rest.to_string()))
}

/// The version of a file in the checkout of the active agent session: its worktree, or the main
/// checkout while it has none (FILES-38, FILES-42). A file outside the repo stays as it is, and
/// so does the note of a spec task while it is the open document (SPEC-11).
pub fn session_path(app: &App, p: &Path) -> PathBuf {
    let Some(doc) = doc_rel(app, p).filter(|_| !app.docs.files.as_is(p)) else { return p.to_path_buf() };
    match app.docs.files.worktree_of(app.state.session) {
        Some(wt) => app.cfg.root.join(wt).join(doc),
        None => app.cfg.root.join(doc),
    }
}

/// The file of a new note: in the notes folder of the checkout of the session; the notes of a
/// notes repo outside the repo stay there (FILES-49).
pub fn new_note_path(app: &App, title: &str) -> PathBuf {
    app.docs.files.free_path(&session_path(app, &app.docs.files.store().dir), title, app.now.today(), |path| name_known(app, path))
}

/// zendo has a history for the file `path`: it is the name of a note, also when the lists
/// of the model do not have it. Its undo history, its place in the recent files and its
/// thread stay with that note: a new note gets a different name (NOTE-35).
pub(crate) fn name_known(app: &App, path: &Path) -> bool {
    let (rel, state) = (crate::core::app::info::rel(app, path), &app.state);
    app.docs.logs.get(&rel).is_some() || state.files.contains_key(&rel) || state.recent.iter().any(|r| r.path == rel) || state.session(&app.cfg.threads_key(), &rel).is_some()
}

/// The open document has no version in the checkout of the session (FILES-40).
pub fn doc_missing(app: &App) -> bool {
    app.docs.files.peek.on.is_none() && app.docs.files.open_missing()
}

/// After a change of the agent session: the last document of that session, else the open
/// document, in the version of that session (FILES-39, FILES-41, FILES-50, FILES-51).
pub(crate) fn follow_session(app: &mut App, cmds: &mut Commands) {
    if open_session_doc(app, cmds) {
        return;
    }
    // The file that the user chose: the one that opens, else the open one (DOC-12).
    let chosen = app.docs.files.opening().or(app.docs.files.current());
    if let Some(p) = chosen.map(|p| session_path(app, p)).filter(|p| app.docs.files.current() != Some(p) || app.docs.files.opening().is_some()) {
        crate::core::app::files::open_file(app, cmds, p);
    }
}

/// The last document of the active session, where the user left it (FILES-50, FILES-54,
/// FILES-55). False when the session has none in its checkout.
fn open_session_doc(app: &mut App, cmds: &mut Commands) -> bool {
    let Some((p, last)) = session_doc(app) else { return false };
    // The open that waits is dropped too: the session shows its own document (DOC-12).
    if app.docs.files.current() != Some(&p) || app.docs.files.opening().is_some() {
        crate::core::app::files::open_file(app, cmds, p);
    }
    if app.docs.writer.mode() == Mode::Read {
        crate::core::app::files::when_open(app, cmds, Place::At { scroll: last.scroll, row: last.row, col: last.col, text: last.text });
    }
    true
}

/// A file on the screen is the last document of the active session, and in read mode the place
/// in it too. The state file changes with a new document; the place goes to it with the next
/// save (FILES-50, FILES-52, FILES-54).
pub(crate) fn track_session_doc(app: &mut App, cmds: &mut Commands, p: &Path) {
    // A document without a file is the last document of no session.
    if app.docs.files.body_of(p).is_none() {
        return;
    }
    let (doc, read) = (doc_key(app, p), app.docs.writer.mode() == Mode::Read);
    let (scroll, row, col) = (app.docs.writer.view().scroll(), app.docs.writer.view().row(), app.docs.writer.view().col());
    // The place in the text, when the last rows made it for this document and the cursor is in
    // the text, not in the head (DOC-4).
    let text = app.docs.writer.view().at().filter(|at| at.doc == p && !at.in_head.0).map(|at| at.cursor);
    let last = app.state.session_docs.entry(app.state.session).or_default();
    let new = last.path != doc;
    if new {
        *last = LastDoc { path: doc, ..LastDoc::default() };
    }
    if read {
        (last.scroll, last.row, last.col, last.text) = (scroll, row, col, text);
    }
    if new {
        crate::core::app::cmd::save_state(app, cmds);
    }
}

/// A rename or a move in zendo: the sessions whose last document it was keep it (FILES-53).
pub(crate) fn rename_session_docs(app: &mut App, old: &Path, new: &Path) {
    let (old, new) = (doc_key(app, old), doc_key(app, new));
    app.state.session_docs.values_mut().filter(|d| d.path == old).for_each(|d| d.path = new.clone());
}

/// `m` or `u` in read mode: show the other version, or note one more auto-repeat of the key.
pub(crate) fn peek_at(app: &mut App, cmds: &mut Commands, other: Other) {
    app.docs.files.peek.last = Some(app.now.instant);
    if app.docs.files.peek.on == Some(other) {
        app.docs.files.peek.repeated = true;
        return;
    }
    *app.docs.files.peek.note.edit() = None;
    app.docs.files.peek.on = Some(other);
    app.docs.files.peek.repeated = false;
    // The note of the document in the last commit of `main`, or in the main checkout on disk
    // (FILES-48): the runtime reads it.
    let Some(doc) = app.docs.files.current().and_then(|p| doc_rel(app, p)) else { return };
    let (ticket, _) = app.docs.files.peek.note.start();
    let source = match other {
        Other::Disk => crate::docs::disk::Source::File(app.cfg.root.join(&doc)),
        Other::Main => crate::docs::disk::Source::Main { root: app.cfg.root.clone(), doc },
    };
    cmds.push(Cmd::Read { why: Why::Peek(other, ticket), source });
}

/// The other version came, for the key that is still held.
pub(crate) fn peeked(app: &mut App, other: Other, ticket: Ticket, text: Option<String>) {
    let doc = app.docs.files.current().and_then(|p| doc_rel(app, p)).filter(|_| app.docs.files.peek.on == Some(other));
    let note = doc.zip(text).map(|(doc, body)| {
        let title = notes::title_of(&body).unwrap_or_else(|| doc.clone());
        Note { path: app.cfg.root.join(&doc), title, created: None, modified: app.now.local, body, hash: Default::default() }
    });
    app.docs.files.peek.note.resolve(ticket, note);
}

/// The held key went up, or another key came: the version of the session again.
fn peek_end(app: &mut App) {
    app.docs.files.peek.on = None;
    *app.docs.files.peek.note.edit() = None;
}

/// `peek_key`; a key that ended a peek has the rows of the version that shows again in the model
/// before it moves in them (DOC-2, FILES-45).
pub(crate) fn peek_key_fit(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    let peeking = app.docs.files.peek().on.is_some();
    if peek_key(app, k) {
        return true;
    }
    if peeking && app.docs.files.peek().on.is_none() {
        crate::core::app::fit::fit(app, cmds);
    }
    false
}

/// A key event while `m` or `u` is held: its release or another key ends the hold. True when
/// the event is done with.
pub(crate) fn peek_key(app: &mut App, k: &KeyEvent) -> bool {
    let up = k.kind == ratatui::crossterm::event::KeyEventKind::Release;
    let held = matches!(app.keys.get::<crate::keys::ReadAct>(k), Some(crate::keys::ReadAct::PeekMain | crate::keys::ReadAct::PeekDisk));
    if app.docs.files.peek.on.is_some() && (up || !held) {
        peek_end(app);
    }
    up
}

/// The time at which the held key counts as up, when no auto-repeat comes before.
pub(crate) fn peek_ends_at(app: &App) -> Option<Instant> {
    let wait = if app.docs.files.peek.repeated { NEXT_REPEAT } else { FIRST_REPEAT };
    app.docs.files.peek.on.map(|_| app.docs.files.peek.last.map_or(app.now.instant, |last| last + wait + Duration::from_millis(1)))
}

/// No auto-repeat of the held key came for a while: it is up (FILES-46).
pub(crate) fn peek_tick(app: &mut App) {
    let wait = if app.docs.files.peek.repeated { NEXT_REPEAT } else { FIRST_REPEAT };
    if app.docs.files.peek.on.is_some() && app.docs.files.peek.last.is_none_or(|last| app.now.since(last) > wait) {
        peek_end(app);
    }
}

/// The last document of the active session in its checkout, while it exists there (FILES-51).
fn session_doc(app: &App) -> Option<(PathBuf, LastDoc)> {
    let last = app.state.session_docs.get(&app.state.session)?;
    let p = session_path(app, &app.cfg.root.join(&last.path));
    app.docs.files.is_there(&p).then(|| (p, last.clone()))
}

/// The key of a document in the state: its path in the repo without the worktree, else its
/// whole path.
fn doc_key(app: &App, p: &Path) -> String {
    let p = app.cfg.root.join(p);
    doc_rel(app, &p).unwrap_or_else(|| p.display().to_string())
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
