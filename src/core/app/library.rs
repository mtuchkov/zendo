//! The root side of the library of documents (COMP-3, COMP-7; ADR 0008): only this module and
//! `library_said` name the messages of the library. Each function gives one message to the library
//! through the docs group; the ones whose answer the caller reads give it back.
use super::*;
use crate::core::library::{Msg, Out};

/// A message of the library, through the docs group; what it tells goes to the root.
fn send(app: &mut App, cmds: &mut Commands, msg: Msg) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Library(msg));
}

/// A message of the library whose answer the caller reads; what the rest of the group tells goes
/// to the root.
pub(crate) fn ask(app: &mut App, cmds: &mut Commands, msg: Msg) -> Vec<Out> {
    let outs =
        crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Library(msg));
    let mut told = Vec::new();
    for out in outs {
        match out {
            crate::core::docs::Out::Library(out) => told.push(out),
            out => crate::core::app::files_apply::docs_said(app, cmds, out),
        }
    }
    told
}

/// Read the documents again.
pub(crate) fn reload(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::Reload);
}

/// Read the documents again after the load that waits, or now when none waits (S75-1).
pub(crate) fn reload_soon(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::ReloadSoon);
}

/// Open the file `path` (DOC-9).
pub(crate) fn open(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    let at = app.now.instant;
    send(app, cmds, Msg::Open { path, at });
}

/// The user chose the document that shows: the open that waits is dropped (DOC-12).
pub(crate) fn drop_open(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::DropOpen);
}

/// Write mode starts on the document that opens, when it shows (FILES-19).
pub(crate) fn write_when_open(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::WriteWhenOpen);
}

/// The open `ticket` of `path` with the text `text` that the library has asks for its command at
/// the wrap `wrap`, with the part of the screen `visible` (DOC-9).
pub(crate) fn ask_open(
    app: &mut App,
    cmds: &mut Commands,
    (ticket, path, text): (u64, PathBuf, Option<String>),
    (wrap, visible): (Wrap, Visible),
) {
    let ask = Msg::Ask {
        ticket,
        path,
        text,
        wrap,
        visible,
    };
    send(app, cmds, ask);
}

/// Why write mode does not start on the document that shows: its file could not be read (S71-21).
pub(crate) fn unwritable(app: &mut App, cmds: &mut Commands) -> Option<String> {
    let said = ask(app, cmds, Msg::MayWrite);
    said.into_iter().find_map(|out| {
        if let Out::Unwritable(why) = out {
            Some(why)
        } else {
            None
        }
    })
}

/// The read view has the wrap `wrap` while a document opens (DOC-14).
pub(crate) fn wrap_open(app: &mut App, cmds: &mut Commands, wrap: Wrap) {
    let at = app.now.instant;
    send(app, cmds, Msg::WrapOpen { wrap, at });
}

/// The reader goes to `place` when the text of the open document comes.
pub(crate) fn when_open(app: &mut App, cmds: &mut Commands, place: Place) {
    send(app, cmds, Msg::WhenOpen(place));
}

/// The place of the open, which the caller applies now.
pub(crate) fn take_place(app: &mut App, cmds: &mut Commands) -> Option<Place> {
    let said = ask(app, cmds, Msg::TakePlace);
    said.into_iter().find_map(|out| {
        if let Out::Place(place) = out {
            Some(place)
        } else {
            None
        }
    })
}

/// The user moves the view of the document that shows (A6W-140).
pub(crate) fn by_hand(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::ByHand);
}

/// The document `path` that opened could not be read, for the reason `why` (S71-21).
pub(crate) fn refused(app: &mut App, cmds: &mut Commands, path: PathBuf, why: String) {
    send(app, cmds, Msg::Refused { path, why });
}

/// The note `d` places after the open one shows: true when one does.
pub(crate) fn step_note(app: &mut App, cmds: &mut Commands, d: isize) -> bool {
    ask(app, cmds, Msg::StepNote(d)).contains(&Out::Stepped)
}

/// The document `path` is on disk with `body` (NOTE-3).
pub(crate) fn saved(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    body: crate::text::shared::Shared,
) {
    let at = app.now.local;
    send(app, cmds, Msg::Saved { path, body, at });
}

/// The document `path` stays as it is: it went to spec (SPEC-7).
pub(crate) fn keep_as_is(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, Msg::KeepAsIs(path));
}

/// The date of today, for the Notes view (FILES-69).
pub(crate) fn today(app: &mut App, cmds: &mut Commands, date: chrono::NaiveDate) {
    send(app, cmds, Msg::Today(date));
}

/// The rows of the Notes view are made again (FILES-69).
pub(crate) fn notes_view(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::NotesView);
}

/// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1).
pub(crate) fn ask_hashes(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::AskHashes);
}

/// Ask for the files of `known` that changed, for the marks of the tree.
pub(crate) fn mark(
    app: &mut App,
    cmds: &mut Commands,
    root: PathBuf,
    known: Vec<(String, String)>,
) {
    send(app, cmds, Msg::Mark { root, known });
}

/// The looks ask about `named`: true when a path is new.
pub(crate) fn watch(app: &mut App, cmds: &mut Commands, named: Vec<PathBuf>) -> bool {
    ask(app, cmds, Msg::Watch(named)).contains(&Out::Watched)
}

/// The paths of `wanted` whose branch no look told yet.
pub(crate) fn branches(app: &mut App, cmds: &mut Commands, wanted: Vec<PathBuf>) -> Vec<PathBuf> {
    let said = ask(app, cmds, Msg::Branches(wanted));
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
pub(crate) fn look(app: &mut App, cmds: &mut Commands, branches: Vec<PathBuf>) {
    let look = crate::core::app::files::look(app, branches);
    send(app, cmds, Msg::Look(Box::new(look)));
}

/// The answer of the next look makes the screen follow the active agent session (FILES-38).
pub(crate) fn follow_at_look(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::FollowAtLook);
}

/// The active agent session is `n`, for what a look found (SESSIONS-23).
pub(crate) fn session(app: &mut App, cmds: &mut Commands, n: usize) {
    send(app, cmds, Msg::Session(n));
}

/// The folders of the typed path of the open question go to the runtime when they are not known.
pub(crate) fn want_folders(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::WantFolders);
}

/// A key `key` with its action `act` of `[question]` while a question about a file is open.
pub(crate) fn prompt_key(
    app: &mut App,
    cmds: &mut Commands,
    key: KeyEvent,
    act: Option<crate::keys::QuestionAct>,
) {
    let root = app.cfg.root.clone();
    send(app, cmds, Msg::Prompt { key, act, root });
}

/// The operation of the last question waits for the move of `path` (B4B-245, B4B-261).
pub(crate) fn ask_again(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    send(app, cmds, Msg::AskAgain(path));
}

/// The tree moved `old` to `new`: the paths of the open question follow (B4B-281).
pub(crate) fn prompt_moved(app: &mut App, cmds: &mut Commands, old: PathBuf, new: PathBuf) {
    send(app, cmds, Msg::PromptMoved { old, new });
}

/// The runtime did the file operation `op`, or refused it.
pub(crate) fn done(
    app: &mut App,
    cmds: &mut Commands,
    op: FileOp,
    result: Result<Option<String>, Refusal>,
) {
    let at = app.now.local;
    send(app, cmds, Msg::Done { op, result, at });
}

/// A new file or folder from the tree, in the folder `at` of the selection (FILES-17).
pub(crate) fn new_file(
    app: &mut App,
    cmds: &mut Commands,
    folder: bool,
    (works, at): (bool, String),
) {
    send(app, cmds, Msg::NewFile { folder, works, at });
}

/// `d`, `r` or `m` on the file `rel` of the tree (FILES-37).
pub(crate) fn file_act(
    app: &mut App,
    cmds: &mut Commands,
    (rel, what): (Option<PathBuf>, char),
    (works, at): (bool, String),
) {
    send(
        app,
        cmds,
        Msg::FileAct {
            rel,
            what,
            works,
            at,
        },
    );
}

/// The answer of the popup before a file action (FILES-37).
pub(crate) fn confirm(app: &mut App, cmds: &mut Commands, yes: bool, at: String) {
    send(app, cmds, Msg::Confirm { yes, at });
}

/// The worktree `wt` of the worktree view, with its base: the runtime reads its changes for the
/// recap at most every `RECAP_EVERY` (FILES-29).
pub(crate) fn recap(
    app: &mut App,
    cmds: &mut Commands,
    (wt, base, name): (PathBuf, Option<String>, String),
) {
    let at = app.now.instant;
    send(app, cmds, Msg::Recap { wt, base, name, at });
}

/// The recap of the worktree is made again at the next check (FILES-100).
pub(crate) fn recap_again(app: &mut App, cmds: &mut Commands) {
    send(app, cmds, Msg::RecapAgain);
}

/// A key of another version of the open document came (FILES-45); `doc`: a document of the
/// repository is open. The ticket of the read that it starts.
pub(crate) fn peek_hold(
    app: &mut App,
    cmds: &mut Commands,
    other: crate::core::shared::Other,
    doc: bool,
) -> Option<Ticket> {
    let at = app.now.instant;
    let said = ask(app, cmds, Msg::PeekHold { other, at, doc });
    said.into_iter().find_map(|out| {
        if let Out::Peek(ticket) = out {
            Some(ticket)
        } else {
            None
        }
    })
}

/// The text `text` of the other version `other` of the document `doc` came for `ticket`; none:
/// there is none.
pub(crate) fn peek_read(
    app: &mut App,
    cmds: &mut Commands,
    (ticket, other): (Ticket, crate::core::shared::Other),
    (doc, text): (Option<String>, Option<String>),
) {
    let at = app.now.local;
    let read = Msg::PeekRead {
        ticket,
        other,
        doc,
        text,
        at,
    };
    send(app, cmds, read);
}

/// A key event while a key may be held: `up` its release, `held` a key of another version. True
/// when the hold ended.
pub(crate) fn peek_key(app: &mut App, cmds: &mut Commands, up: bool, held: bool) -> bool {
    ask(app, cmds, Msg::PeekKey { up, held }).contains(&Out::PeekEnded)
}

/// The time goes on: the held key is up when no repeat came for a while (FILES-46). A hold that
/// ends here needs no fit of its own, as before: no key moves in the rows before the step goes on
/// to its own fit (`step::step`).
pub(crate) fn peek_tick(app: &mut App, cmds: &mut Commands) {
    let at = app.now.instant;
    let said = ask(app, cmds, Msg::PeekTick(at));
    debug_assert!(said.iter().all(|out| *out == Out::PeekEnded), "{said:?}");
}
