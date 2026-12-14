//! The document of the session (docs/zendo/files/files-worktree-note.md): the note pane shows, and a
//! question names, the version of the open document in the checkout of the active agent session;
//! `m` and `u` held in read mode show the version of `main` and of the main checkout on disk.
use super::*;
use crate::docs::tree::worktree;
use crate::setup::state::LastDoc;

pub use super::peek::{Other, Peek};

/// The path of a file of the repo without its worktree: `.worktrees/1/docs/a.md` → `docs/a.md`.
/// None outside the repo, also for a path that goes out of it through `..`.
pub fn doc_rel(app: &App, p: &Path) -> Option<String> {
    let rel = lexical(p)
        .strip_prefix(&app.cfg.root)
        .ok()?
        .to_string_lossy()
        .into_owned();
    Some(worktree::split(&rel).map_or(rel.clone(), |(_, rest)| rest.to_string()))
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
pub(crate) fn holds(app: &App, session: usize, p: &Path) -> bool {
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
pub(crate) fn name_known(app: &App, path: &Path) -> bool {
    let (rel, state) = (crate::core::app::info::rel(app, path), &app.state);
    app.docs.moves_from(path)
        || app.docs.logs().get(&rel).is_some()
        || state.files.contains_key(&rel)
        || state.recent.iter().any(|r| r.path == rel)
        || state.session(&app.cfg.threads_key(), &rel).is_some()
}

/// The open document has no version in the checkout of the session (FILES-40).
pub fn doc_missing(app: &App) -> bool {
    app.docs.library_view().peek.is_none() && app.docs.library_view().open_missing
}

/// After a change of the agent session: the last document of that session, else the open
/// document, in the version of that session (FILES-39, FILES-41, FILES-50, FILES-51).
pub(crate) fn follow_session(app: &mut App, cmds: &mut Commands) {
    if open_session_doc(app, cmds) {
        return;
    }
    // The file that the user chose: the one that opens, else the open one (DOC-12).
    let chosen = app
        .docs
        .library_view()
        .opening
        .or(app.docs.library_view().current);
    if let Some(p) = chosen.map(|p| session_path(app, p)).filter(|p| {
        app.docs.library_view().current != Some(p) || app.docs.library_view().opening.is_some()
    }) {
        crate::core::app::files::open_file(app, cmds, p);
    }
}

/// The last document of the active session, where the user left it (FILES-50, FILES-54,
/// FILES-55). False when the session has none in its checkout.
fn open_session_doc(app: &mut App, cmds: &mut Commands) -> bool {
    let Some((p, last)) = session_doc(app) else {
        return false;
    };
    // The open that waits is dropped too: the session shows its own document (DOC-12).
    if app.docs.library_view().current != Some(&p) || app.docs.library_view().opening.is_some() {
        crate::core::app::files::open_file(app, cmds, p);
    }
    if app.docs.writer().mode() == Mode::Read {
        crate::core::app::files::when_open(
            app,
            cmds,
            Place::At {
                scroll: last.scroll,
                row: last.row,
                col: last.col,
                text: last.text,
            },
        );
    }
    true
}

/// A file on the screen is the last document of the active session, and in read mode the place
/// in it too. The state file changes with a new document; the place goes to it with the next
/// save (FILES-50, FILES-52, FILES-54).
pub(crate) fn track_session_doc(app: &mut App, cmds: &mut Commands, p: &Path) {
    // A document without a file is the last document of no session; the document of the session
    // that the user left is not the one of this session before the screen follows (TABS-3).
    if app.docs.body_of(p).is_none() || app.docs.library_view().follows {
        return;
    }
    let (doc, read) = (doc_key(app, p), app.docs.writer().mode() == Mode::Read);
    let (scroll, row, col) = (
        app.docs.writer().view().scroll(),
        app.docs.writer().view().row(),
        app.docs.writer().view().col(),
    );
    // The place in the text, when the last rows made it for this document and the cursor is in
    // the text, not in the head (DOC-4).
    let text = app
        .docs
        .writer()
        .view()
        .at()
        .filter(|at| at.doc == p && !at.in_head.0)
        .map(|at| at.cursor);
    let last = app.state.session_docs.entry(app.state.session).or_default();
    let new = last.path != doc;
    if new {
        *last = LastDoc {
            path: doc,
            ..LastDoc::default()
        };
    }
    if read {
        (last.scroll, last.row, last.col, last.text) = (scroll, row, col, text);
    }
    if new {
        crate::core::app::cmd::save_state(app, cmds);
    }
}

/// A rename or a move in zendo: the sessions whose last document it was keep it (FILES-53), and
/// their tabs follow it (TABS-14). Only a session whose checkout holds the file had it: the file
/// of the same name in another checkout did not move (B4A-1).
pub(crate) fn rename_session_docs(app: &mut App, old: &Path, new: &Path) {
    let moved = app.cfg.root.join(old);
    let known = app
        .state
        .session_docs
        .keys()
        .copied()
        .chain(app.docs.all_tabs().map(|(session, _)| session));
    let sessions: Vec<usize> = known
        .filter(|session| holds(app, *session, &moved))
        .collect();
    let (old, new) = (doc_key(app, old), doc_key(app, new));
    // The last document in a renamed folder follows it too (B4B-223).
    let docs = app
        .state
        .session_docs
        .iter_mut()
        .filter(|(session, _)| sessions.contains(session));
    docs.for_each(|(_, d)| d.path = crate::core::shared::renamed(&d.path, &old, &new));
    crate::core::app::note_tabs::rename_tabs(app, old, new, sessions);
}

/// A message of the held key; the ticket of the read that it starts.
fn peek_msg(app: &mut App, cmds: &mut Commands, msg: super::peek::Msg) -> Option<Ticket> {
    crate::core::app::docs_calls::files(app, cmds, FilesMsg::Peek(msg))
        .into_iter()
        .find_map(|e| {
            if let Effect::Peek(ticket) = e {
                Some(ticket)
            } else {
                None
            }
        })
}

/// `m` or `u` in read mode: show the other version, or note one more auto-repeat of the key.
pub(crate) fn peek_at(app: &mut App, cmds: &mut Commands, other: Other) {
    // The note of the document in the last commit of `main`, or in the main checkout on disk
    // (FILES-48): the runtime reads it.
    let doc = app
        .docs
        .library_view()
        .current
        .and_then(|p| doc_rel(app, p));
    let Some(ticket) = peek_msg(
        app,
        cmds,
        super::peek::Msg::Hold {
            other,
            at: app.now.instant,
            doc: doc.is_some(),
        },
    ) else {
        return;
    };
    let Some(doc) = doc else { return };
    let source = match other {
        Other::Disk => crate::docs::disk::Source::File(app.cfg.root.join(&doc)),
        Other::Main => crate::docs::disk::Source::Main {
            root: app.cfg.root.clone(),
            doc,
        },
    };
    cmds.push(Cmd::Read {
        why: Why::Peek(other, ticket),
        source,
    });
}

/// The other version came, for the key that is still held.
pub(crate) fn peeked(
    app: &mut App,
    cmds: &mut Commands,
    other: Other,
    ticket: Ticket,
    text: Option<String>,
) {
    let doc = app
        .docs
        .library_view()
        .current
        .and_then(|p| doc_rel(app, p))
        .filter(|_| app.docs.library_view().peek == Some(other));
    let note = doc.zip(text).map(|(doc, body)| {
        let title = notes::title_of(&body).unwrap_or_else(|| doc.clone());
        Note::new(app.cfg.root.join(&doc), title, None, app.now.local, body)
    });
    peek_msg(
        app,
        cmds,
        super::peek::Msg::Read {
            ticket,
            note: note.map(Box::new),
        },
    );
}

/// `peek_key`; a key that ended a peek has the rows of the version that shows again in the model
/// before it moves in them (DOC-2, FILES-45).
pub(crate) fn peek_key_fit(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    let peeking = app.docs.library_view().peek.is_some();
    if peek_key(app, cmds, k) {
        return true;
    }
    if peeking && app.docs.library_view().peek.is_none() {
        crate::core::app::fit::fit(app, cmds);
    }
    false
}

/// A key event while `m` or `u` is held: its release or another key ends the hold. True when
/// the event is done with.
pub(crate) fn peek_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    let up = k.kind == ratatui::crossterm::event::KeyEventKind::Release;
    let held = matches!(
        app.keys.get::<crate::keys::ReadAct>(k),
        Some(crate::keys::ReadAct::PeekMain | crate::keys::ReadAct::PeekDisk)
    );
    peek_msg(app, cmds, super::peek::Msg::Key { up, held });
    up
}

/// The time at which the held key counts as up, when no auto-repeat comes before.
pub(crate) fn peek_ends_at(app: &App) -> Option<Instant> {
    app.docs.library_view().peek_ends
}

/// No auto-repeat of the held key came for a while: it is up (FILES-46).
pub(crate) fn peek_tick(app: &mut App, cmds: &mut Commands) {
    peek_msg(app, cmds, super::peek::Msg::Tick(app.now.instant));
}

/// The last document of the active session in its checkout, while it exists there (FILES-51).
fn session_doc(app: &App) -> Option<(PathBuf, LastDoc)> {
    // The active tab holds what the note pane showed last (TABS-3, TABS-4).
    let tab = crate::core::app::note_tabs::tabs(app).and_then(|t| t.active());
    let last = tab.or_else(|| app.state.session_docs.get(&app.state.session))?;
    let p = session_path(app, &app.cfg.root.join(&last.path));
    app.docs.is_there(&p).then(|| (p, last.clone()))
}

/// The key of a document in the state: its path in the repo without the worktree, else its
/// whole path.
pub(crate) fn doc_key(app: &App, p: &Path) -> String {
    let p = lexical(&app.cfg.root.join(p));
    doc_rel(app, &p).unwrap_or_else(|| p.display().to_string())
}

/// The path `p` without `.` and without `name/..`, with no look at the disk: a link can name a
/// file through `..`, and the key of its tab names the file (TABS-6, TABS-21). Through a linked
/// folder `link/..` is not the folder of the link, so it serves only paths with no link in them or
/// paths that the runtime resolved already, as the target of a link (LINK-2).
pub fn lexical(p: &Path) -> PathBuf {
    use std::path::Component;
    p.components().fold(PathBuf::new(), |mut out, part| {
        match part {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(out.components().next_back(), Some(Component::Normal(_))) =>
            {
                out.pop();
            }
            // `..` of the root is the root.
            Component::ParentDir if out.has_root() => {}
            part => out.push(part),
        }
        out
    })
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
