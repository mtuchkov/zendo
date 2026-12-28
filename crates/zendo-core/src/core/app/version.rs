//! The document of the session (docs/zendo/files/files-worktree-note.md): the note pane shows, and a
//! question names, the version of the open document in the checkout of the active agent session;
//! `m` and `u` held in read mode show the version of `main` and of the main checkout on disk.
use super::{App, Cmd, Commands, Instant, KeyEvent, Path, PathBuf, Ticket, Why};
use crate::core::shared::state::LastDoc;
use crate::text::worktree;

use crate::core::app::{files, fit, info, library, note_tabs};
pub use crate::core::shared::Other;
use crate::keys::KeyEventKind;
use crate::keys::ReadAct;
use crate::text::paths::lexical;

/// The path of a file of the repo without its worktree: `.worktrees/1/docs/a.md` → `docs/a.md`.
/// None outside the repo, also for a path that goes out of it through `..`.
pub fn doc_rel(app: &App, p: &Path) -> Option<String> {
    worktree::doc_rel(&app.cfg.root, p)
}

/// The version of a file in the checkout of the active agent session: its worktree, or the main
/// checkout while it has none (FILES-38, FILES-42). A file outside the repo stays as it is, and
/// so does the note of a spec task while it is the open document (SPEC-11).
pub fn session_path(app: &App, p: &Path) -> PathBuf {
    let Some(doc) = doc_rel(app, p).filter(|_| !app.docs.as_is(p)) else {
        return p.to_path_buf();
    };
    match app.docs.worktree_of(app.state.session) {
        Some(wt) => app.cfg.root.join(wt).join(doc),
        None => app.cfg.root.join(doc),
    }
}

/// The checkout of agent session `session` holds the file `p`: its worktree, or the main checkout
/// while it has none; a file outside the repo is in each of them.
pub(in crate::core) fn holds(app: &App, session: usize, p: &Path) -> bool {
    let Some(doc) = doc_rel(app, p) else {
        return true;
    };
    let checkout = app
        .docs
        .worktree_of(session)
        .map_or_else(|| app.cfg.root.clone(), |wt| app.cfg.root.join(wt));
    checkout.join(doc) == lexical(p)
}

/// The file of a new note: in the notes folder of the checkout of the session; the notes of a
/// notes repo outside the repo stay there (FILES-49).
pub fn new_note_path(app: &App, title: &str) -> PathBuf {
    app.docs.free_path(
        &session_path(app, app.docs.library_view().notes_dir),
        title,
        app.now.today(),
        |path| name_known(app, path),
    )
}

/// zendo has a history for the file `path`: it is the name of a note, also when the lists
/// of the model do not have it. Its undo history, its place in the recent files and its
/// thread stay with that note: a new note gets a different name (NOTE-35). The old name of a
/// note whose move waits for its answer is taken too: the runtime still sends its writes to the
/// moved note (S76-30).
pub(in crate::core) fn name_known(app: &App, path: &Path) -> bool {
    let (rel, state) = (info::rel(app, path), &app.state);
    app.docs.moves_from(path)
        || app.docs.has_log(&rel)
        || state.files.contains_key(&rel)
        || state.recent.iter().any(|r| r.path == rel)
        || state.session(&app.cfg.threads_key(), &rel).is_some()
}

/// The open document has no version in the checkout of the session (FILES-40).
pub fn doc_missing(app: &App) -> bool {
    app.docs.library_view().peek.is_none() && app.docs.library_view().open_missing
}

/// The open document is not there in the checkout of an agent session with no worktree of its
/// own: its file was renamed, moved or deleted outside zendo, and its tab says so (TABS-26).
pub fn doc_gone(app: &App) -> bool {
    doc_missing(app) && app.docs.worktree_of(app.state.session).is_none()
}

/// After a change of the agent session: the last document of that session, else the open
/// document, in the version of that session (FILES-39, FILES-41, FILES-50, FILES-51).
pub(in crate::core) fn follow_session(app: &mut App, cmds: &mut Commands) {
    if open_session_doc(app, cmds) {
        return;
    }
    // The file that the user chose: the one that opens, else the open one (DOC-12).
    let chosen = app.docs.chosen_document();
    if let Some(p) = chosen
        .map(|p| session_path(app, p))
        .filter(|p| !app.docs.shows(p))
    {
        files::open_file(app, cmds, p);
    }
}

/// The last document of the active session, where the user left it (FILES-50, FILES-54,
/// FILES-55). False when the session has none in its checkout.
fn open_session_doc(app: &mut App, cmds: &mut Commands) -> bool {
    let Some((p, last)) = session_doc(app) else {
        return false;
    };
    // The document of the active tab opens already, at the place of its opener (TABS-1, TABS-2).
    if app.docs.library_view().opening == Some(&p) {
        return true;
    }
    // The open that waits is dropped too: the session shows its own document (DOC-12).
    if !app.docs.shows(&p) {
        files::open_file(app, cmds, p);
    }
    if !app.docs.writing() {
        note_tabs::show_state(app, cmds, &last);
    }
    true
}

/// A rename or a move in zendo: the tabs of the file follow it in each session whose checkout holds
/// it, also in a renamed folder (TABS-14, B4B-223). The file of the same name in another checkout
/// did not move (B4A-1).
pub(in crate::core) fn rename_session_docs(app: &mut App, old: &Path, new: &Path) {
    let moved = app.cfg.root.join(old);
    let known: Vec<usize> = app.docs.tab_sessions().collect();
    let sessions = known.into_iter();
    let sessions: Vec<usize> = sessions.filter(|n| holds(app, *n, &moved)).collect();
    let (old, new) = (doc_key(app, old), doc_key(app, new));
    note_tabs::rename_tabs(app, old, new, sessions);
}

/// `m` or `u` in read mode: show the other version, or note one more auto-repeat of the key. The
/// library decides the read of the note of the open document in the last commit of `main`, or in
/// the main checkout on disk (FILES-48); the runtime reads it.
pub(in crate::core) fn peek_at(app: &mut App, cmds: &mut Commands, other: Other) {
    if let Some((ticket, source)) = library::peek_hold(app, cmds, other) {
        cmds.push(Cmd::Read {
            why: Why::Peek(other, ticket),
            source,
        });
    }
}

/// The other version came, for the key that is still held: the library keeps the text while the
/// key of `other` is held, for the document that is open (FILES-45, FILES-48).
pub(in crate::core) fn peeked(
    app: &mut App,
    cmds: &mut Commands,
    other: Other,
    ticket: Ticket,
    text: Option<String>,
) {
    library::peek_read(app, cmds, (ticket, other), text);
}

/// `peek_key`; a key that ended a peek has the rows of the version that shows again in the model
/// before it moves in them (DOC-2, FILES-45).
pub(in crate::core) fn peek_key_fit(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    let (up, ended) = peek_key(app, cmds, k);
    if up {
        return true;
    }
    if ended {
        fit::fit(app, cmds);
    }
    false
}

/// A key event while `m` or `u` is held: its release or another key ends the hold. True when
/// the event is done with, and true when the hold ended (`Out::PeekEnded`).
fn peek_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> (bool, bool) {
    let up = k.kind == KeyEventKind::Release;
    let held = matches!(
        app.keys.get::<ReadAct>(k),
        Some(ReadAct::PeekMain | ReadAct::PeekDisk)
    );
    let ended = library::peek_key(app, cmds, up, held);
    (up, ended)
}

/// The time at which the held key counts as up, when no auto-repeat comes before.
pub(in crate::core) fn peek_ends_at(app: &App) -> Option<Instant> {
    app.docs.library_view().peek_ends
}

/// No auto-repeat of the held key came for a while: it is up (FILES-46).
pub(in crate::core) fn peek_tick(app: &mut App, cmds: &mut Commands) {
    library::peek_tick(app, cmds);
}

/// The document of the active tab of the active session in its checkout: the last document of the
/// session, also when its file is not there, which its tab then says (FILES-50, TABS-19, TABS-26).
fn session_doc(app: &App) -> Option<(PathBuf, LastDoc)> {
    let last = note_tabs::active_tab(app)?;
    let p = session_path(app, &app.cfg.root.join(&last.path));
    Some((p, last.clone()))
}

/// The key of a document in the state: its path in the repo without the worktree, else its
/// whole path.
pub(in crate::core) fn doc_key(app: &App, p: &Path) -> String {
    let p = in_repo(app, p);
    doc_rel(app, &p).unwrap_or_else(|| p.display().to_string())
}

/// The path `p` in the repository, with no `.` and no `name/..` (TABS-6, TABS-21).
pub(in crate::core) fn in_repo(app: &App, p: &Path) -> PathBuf {
    lexical(&app.cfg.root.join(p))
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
