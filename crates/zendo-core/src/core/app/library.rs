//! The root side of the library of documents (COMP-3, COMP-7; ADR 0008): only this module and
//! `library_said` name the messages of the library. Each function gives one message to the library
//! through the docs group; the ones whose answer the caller reads give it back.
use super::{App, Commands, FileOp, KeyEvent, PathBuf, Place, Refusal, Ticket, Visible, Wrap};
use crate::core::app::{docs_calls, files, files_apply};
use crate::core::shared::disk::Source;
use crate::core::shared::field_msg::FieldMsg;
use crate::core::shared::library_io::Out;
use crate::core::{docs, shared as core_shared};
use crate::keys::QuestionAct;
use crate::text::shared as text_shared;

/// A message of the library, through the docs group; what it tells goes to the root.
fn send(app: &mut App, cmds: &mut Commands, msg: docs::Msg) {
    files_apply::docs_msg(app, cmds, msg);
}

/// A message of the library whose answer the caller reads; what the rest of the group tells goes
/// to the root.
pub(in crate::core) fn ask(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> Vec<Out> {
    let outs = docs_calls::docs_update(app, cmds, msg);
    let mut told = Vec::new();
    for out in outs {
        match out {
            docs::Out::Library(out) => told.push(out),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    told
}

/// `tree.undo`: the question about the newest action of the tree (FILES-135).
pub(in crate::core) fn undo(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_undo(app.state.session));
}

/// zendo starts: the runtime cleans the trash (FILES-144).
pub(in crate::core) fn clean_trash(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_clean_trash());
}

/// zendo starts: the folders of deletes that did not finish come back (FILES-151).
pub(in crate::core) fn find_left(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_find_left());
}

/// Read the documents again.
pub(in crate::core) fn reload(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_reload());
}

/// Open the file `path` (DOC-9).
pub(in crate::core) fn open(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, docs::Msg::library_open(path));
}

/// The user chose the document that shows: the open that waits is dropped (DOC-12).
pub(in crate::core) fn drop_open(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_drop_open());
}

/// Write mode starts on the document that opens, when it shows (FILES-19).
pub(in crate::core) fn write_when_open(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_write_when_open());
}

/// The open `ticket` of `path` with the text `text` that the library has asks for its command at
/// the wrap `wrap`, with the part of the screen `visible` (DOC-9).
pub(in crate::core) fn ask_open(
    app: &mut App,
    cmds: &mut Commands,
    (ticket, path, text): (u64, PathBuf, Option<String>),
    (wrap, visible): (Wrap, Visible),
) {
    let ask = docs::Msg::library_ask(ticket, path, text, wrap, visible);
    send(app, cmds, ask);
}

/// Why write mode does not start on the document that shows: its file could not be read (S71-21).
pub(in crate::core) fn unwritable(app: &mut App, cmds: &mut Commands) -> Option<String> {
    let said = ask(app, cmds, docs::Msg::library_may_write());
    said.into_iter().find_map(|out| {
        if let Out::Unwritable(why) = out {
            Some(why)
        } else {
            None
        }
    })
}

/// The read view has the wrap `wrap` while a document opens (DOC-14).
pub(in crate::core) fn wrap_open(app: &mut App, cmds: &mut Commands, wrap: Wrap) {
    send(app, cmds, docs::Msg::library_wrap_open(wrap));
}

/// The reader goes to `place` when the text of the open document comes.
pub(in crate::core) fn when_open(app: &mut App, cmds: &mut Commands, place: Place) {
    send(app, cmds, docs::Msg::library_when_open(place));
}

/// The place of the open, which the caller applies now.
pub(in crate::core) fn take_place(app: &mut App, cmds: &mut Commands) -> Option<Place> {
    let said = ask(app, cmds, docs::Msg::Wish(docs::Wish::TakePlace));
    said.into_iter().find_map(|out| {
        if let Out::Place(place) = out {
            Some(place)
        } else {
            None
        }
    })
}

/// The user moves the view of the document that shows (A6W-140).
pub(in crate::core) fn by_hand(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_by_hand());
}

/// The document `path` that opened could not be read, for the reason `why` (S71-21).
pub(in crate::core) fn refused(app: &mut App, cmds: &mut Commands, path: PathBuf, why: String) {
    send(app, cmds, docs::Msg::library_refused(path, why));
}

/// The note `d` places after the open one shows: true when one does.
pub(in crate::core) fn step_note(app: &mut App, cmds: &mut Commands, d: isize) -> bool {
    ask(app, cmds, docs::Msg::library_step_note(d)).contains(&Out::Stepped)
}

/// The document `path` is on disk with `body` (NOTE-3).
pub(in crate::core) fn saved(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    body: text_shared::Shared,
) {
    send(app, cmds, docs::Msg::library_saved(path, body));
}

/// The document `path` stays as it is: it went to spec (SPEC-7).
pub(in crate::core) fn keep_as_is(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, docs::Msg::library_keep_as_is(path));
}

/// The day of the step is today, for the Notes view (FILES-69).
pub(in crate::core) fn today(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_today());
}

/// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1).
pub(in crate::core) fn ask_hashes(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_ask_hashes());
}

/// Ask for the files of `known` that changed, for the marks of the tree.
pub(in crate::core) fn mark(
    app: &mut App,
    cmds: &mut Commands,
    root: PathBuf,
    known: Vec<(String, String)>,
) {
    send(app, cmds, docs::Msg::library_mark(root, known));
}

/// The looks ask about `named`: true when a path is new.
pub(in crate::core) fn watch(app: &mut App, cmds: &mut Commands, named: Vec<PathBuf>) -> bool {
    ask(app, cmds, docs::Msg::library_watch(named)).contains(&Out::Watched)
}

/// The paths of `wanted` whose branch the library neither knows nor waits for: no look told it,
/// and no earlier call of this function asked about it. The library counts them as asked from now
/// on.
pub(in crate::core) fn branches(
    app: &mut App,
    cmds: &mut Commands,
    wanted: Vec<PathBuf>,
) -> Vec<PathBuf> {
    let said = ask(app, cmds, docs::Msg::library_branches(wanted));
    said.into_iter()
        .find_map(|out| {
            if let Out::Unknown(paths) = out {
                Some(paths)
            } else {
                None
            }
        })
        .unwrap_or_default()
}

/// A look at the disk asks about the branches of `branches` now; the library gives it the notes
/// folder, the open document and the number of the next look.
pub(in crate::core) fn look(app: &mut App, cmds: &mut Commands, branches: Vec<PathBuf>) {
    let look = files::look(app, branches);
    send(app, cmds, docs::Msg::library_look(Box::new(look)));
}

/// The answer of the next look makes the screen follow the active agent session (FILES-38).
pub(in crate::core) fn follow_at_look(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_follow_at_look());
}

/// The active agent session is `n`, for what a look found: the look follows its checkout
/// (FILES-38, FILES-42).
pub(in crate::core) fn session(app: &mut App, cmds: &mut Commands, n: usize) {
    send(app, cmds, docs::Msg::library_session(n));
    // The undo lists of the workspace `n` are at hand now (UNDO-4, FILES-136).
    send(app, cmds, docs::Msg::Logs(docs::LogsMsg::Workspace(n)));
}

/// The folders of the typed path of the open question go to the runtime when they are not known.
pub(in crate::core) fn want_folders(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_want_folders());
}

/// A key `key` with its action `act` of `[question]` while a question about a file is open.
pub(in crate::core) fn prompt_key(
    app: &mut App,
    cmds: &mut Commands,
    key: KeyEvent,
    act: Option<QuestionAct>,
) {
    let root = app.cfg.root.clone();
    send(
        app,
        cmds,
        docs::Msg::library_prompt(FieldMsg::Key { act: None, key }, act, root),
    );
}

/// The operation of the last question waits for the move of `path` (B4B-245, B4B-261).
pub(in crate::core) fn ask_again(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, docs::Msg::library_ask_again(path));
}

/// The tree moved `old` to `new`: the paths of the open question follow (B4B-281).
pub(in crate::core) fn prompt_moved(
    app: &mut App,
    cmds: &mut Commands,
    old: PathBuf,
    new: PathBuf,
) {
    send(app, cmds, docs::Msg::library_prompt_moved(old, new));
}

/// The delete of the folder `path` went to the runtime (FILES-129).
pub(in crate::core) fn deleting(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, docs::Msg::library_deleting(path));
}

/// Another overlay took a key while a question about a file was open (FILES-133).
pub(in crate::core) fn covered(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_covered());
}

/// The runtime did the file operation `op`, or refused it.
pub(in crate::core) fn done(
    app: &mut App,
    cmds: &mut Commands,
    op: FileOp,
    result: Result<Option<String>, Refusal>,
) {
    send(app, cmds, docs::Msg::library_done(op, result));
}

/// A new file or folder from the tree, in the folder `at` of the selection (FILES-17).
pub(in crate::core) fn new_file(
    app: &mut App,
    cmds: &mut Commands,
    folder: bool,
    (works, at): (bool, String),
) {
    send(app, cmds, docs::Msg::library_new_file(folder, works, at));
}

/// `d`, `r` or `m` on the file `rel` of the tree (FILES-37).
pub(in crate::core) fn file_act(
    app: &mut App,
    cmds: &mut Commands,
    (rel, what): (Option<PathBuf>, char),
    (works, at): (bool, String),
) {
    send(app, cmds, docs::Msg::library_file_act(rel, what, works, at));
}

/// The worktree `wt` of the worktree view, with its base: the runtime reads its changes for the
/// recap at most every `RECAP_EVERY` (FILES-29).
pub(in crate::core) fn recap(
    app: &mut App,
    cmds: &mut Commands,
    (wt, base, name): (PathBuf, Option<String>, String),
) {
    send(app, cmds, docs::Msg::library_recap(wt, base, name));
}

/// The recap of the worktree is made again at the next check (FILES-100).
pub(in crate::core) fn recap_again(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, docs::Msg::library_recap_again());
}

/// A key of another version of the open document came (FILES-45): the library tells the read
/// that it starts, its ticket and its source, while a document of the repository is open.
pub(in crate::core) fn peek_hold(
    app: &mut App,
    cmds: &mut Commands,
    other: core_shared::Other,
) -> Option<(Ticket, Source)> {
    let said = ask(app, cmds, docs::Msg::library_peek_hold(other));
    said.into_iter().find_map(|out| {
        if let Out::Peek { ticket, source, .. } = out {
            Some((ticket, source))
        } else {
            None
        }
    })
}

/// The text `text` of the other version `other` of the open document came for `ticket`; none:
/// there is none.
pub(in crate::core) fn peek_read(
    app: &mut App,
    cmds: &mut Commands,
    (ticket, other): (Ticket, core_shared::Other),
    text: Option<String>,
) {
    let read = docs::Msg::library_peek_read(ticket, other, text);
    send(app, cmds, read);
}

/// A key event while a key may be held: `up` its release, `held` a key of another version. True
/// when the hold ended.
pub(in crate::core) fn peek_key(app: &mut App, cmds: &mut Commands, up: bool, held: bool) -> bool {
    ask(app, cmds, docs::Msg::library_peek_key(up, held)).contains(&Out::PeekEnded)
}

/// The time goes on: the held key is up when no repeat came for a while (FILES-46). A hold that
/// ends here needs no fit of its own, as before: no key moves in the rows before the step goes on
/// to its own fit (`step::step`).
pub(in crate::core) fn peek_tick(app: &mut App, cmds: &mut Commands) {
    let said = ask(app, cmds, docs::Msg::library_peek_tick());
    debug_assert!(said.iter().all(|out| *out == Out::PeekEnded), "{said:?}");
}
