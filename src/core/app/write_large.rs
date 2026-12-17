//! Write mode of a large document (A6b stage 5b, DOC-32): `i` or enter starts it over the windows
//! of the document; the keys edit the lines of the view and the edits go into its draft (DOC-27).
//! The save, the autosave, esc, the quit and the open of another document send the draft off the
//! loop (DOC-31). A save that wrote the file scans it again; a save that met a change of the file
//! keeps the edits, not saved, and tells the user: the old file is gone, and zendo cannot make the
//! text of the edits over the file on the disk, so it asks no question with a choice of the two
//! texts. Esc twice drops such edits; the quit leaves without them the second time (A6W-102,
//! WRITE-7). A backup that waits shows its question with the bytes and the hashes of the two files
//! (WRITE-26, A6W-110).
use super::{App, Cmd, Commands, Duration, Focus, Instant, KeyEvent, SafeCmd, Task};
use crate::core::app::read::large as read_large;
use crate::core::app::{chat, files_apply, files_open, info, modes, work};
use crate::core::docs::large::{self, Edit, Move, News, Step};
use crate::core::{docs, status};
use crate::keys;
use crate::keys::WriteAct;

fn send(app: &mut App, cmds: &mut Commands, step: Step) {
    let height = read_large::height(app);
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Large(large::Msg::Write { step, height }),
    );
}

/// Write mode is on in the large document of the note pane.
pub(crate) fn writes(app: &App) -> bool {
    app.docs.large_writes()
}

/// `i` or enter: write mode on the large document of the note pane, if it shows one; true then.
pub(crate) fn start(app: &mut App, cmds: &mut Commands) -> bool {
    if !app.docs.large_shows() || app.docs.library_view().peek.is_some() {
        return false;
    }
    send(app, cmds, Step::Start);
    app.focus = Focus::Note;
    true
}

/// A key of write mode on a large document: true when it took the key.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent, act: Option<WriteAct>) -> bool {
    if !writes(app) {
        return false;
    }
    let page = read_large::height(app).saturating_sub(2).max(1) as isize;
    let edit = match act {
        Some(WriteAct::Done) => {
            send(app, cmds, Step::Done);
            return true;
        }
        Some(WriteAct::Up) => return moved(app, cmds, -1),
        Some(WriteAct::Down) => return moved(app, cmds, 1),
        Some(WriteAct::PageUp) => return moved(app, cmds, -page),
        Some(WriteAct::PageDown) => return moved(app, cmds, page),
        Some(WriteAct::ToggleTree) => {
            modes::toggle_tree(app, cmds);
            return true;
        }
        Some(WriteAct::Chat) => {
            send(app, cmds, Step::Save);
            chat::toggle_chat(app, cmds);
            return true;
        }
        Some(act) => match edit_of(act) {
            Some(edit) => edit,
            None => return refuse(app, act),
        },
        None => match keys::typed(k) {
            Some(c) => Edit::Type(c),
            None => return true,
        },
    };
    read_large::by_hand(app, cmds);
    send(app, cmds, Step::Edit(edit));
    if !matches!(edit, Edit::Left | Edit::Right | Edit::Home | Edit::End) {
        app.wakes.large_edited = Some(app.now.instant);
    }
    work::interact(app, cmds, 1);
    true
}

/// The edit of an action of the keymap; none for an action that write mode of a large document
/// does not have.
fn edit_of(act: WriteAct) -> Option<Edit> {
    Some(match act {
        WriteAct::Left => Edit::Left,
        WriteAct::Right => Edit::Right,
        WriteAct::Home => Edit::Home,
        WriteAct::End => Edit::End,
        WriteAct::Newline => Edit::Newline,
        WriteAct::Backspace => Edit::Backspace,
        WriteAct::Delete => Edit::Delete,
        WriteAct::Undo => Edit::Undo,
        WriteAct::Redo => Edit::Redo,
        _ => return None,
    })
}

/// An action that needs the whole text, a selection or the editor of notes says why it does not
/// run.
fn refuse(app: &mut App, act: WriteAct) -> bool {
    let why = app
        .docs
        .library_view()
        .refused
        .unwrap_or_default()
        .to_string();
    info::flash(
        app,
        format!("{} does not work here: {why}", act.name().replace('_', " ")),
    );
    true
}

/// The cursor `by` lines down, up when negative.
fn moved(app: &mut App, cmds: &mut Commands, by: isize) -> bool {
    read_large::by_hand(app, cmds);
    let height = read_large::height(app);
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Large(large::Msg::Move {
            by: Move::Lines(by),
            height,
        }),
    );
    work::interact(app, cmds, 1);
    true
}

/// The quit: the edits of a large document go to the save, and the exit waits for it (WRITE-7).
/// False when zendo stays open: edits in no file keep it open once, and the status line names
/// the file and why; the second quit leaves without them (WRITE-34, A6W-180, A6W-191).
pub(crate) fn quit(app: &mut App, cmds: &mut Commands) -> bool {
    !docs_stays(app, cmds, large::Msg::Quit)
}

/// A message of the large documents; true when they tell that zendo stays open (`Out::Stays`).
fn docs_stays(app: &mut App, cmds: &mut Commands, msg: large::Msg) -> bool {
    let mut stays = false;
    for out in app.docs.update(docs::Msg::Large(msg), app.now) {
        stays |= matches!(out, docs::Out::Large(large::Out::Stays));
        files_apply::docs_said(app, cmds, out);
    }
    stays
}

/// The time of the autosave of the edits of a large document, `after` the last edit: none while
/// no change waits for it (WRITE-9).
pub(crate) fn autosave_at(app: &App, after: Duration) -> Option<Instant> {
    app.wakes
        .large_edited
        .filter(|_| app.docs.large_autosave_waits())
        .map(|at| at + after)
}

/// The autosave once the edits paused for `after`.
pub(crate) fn autosave(app: &mut App, cmds: &mut Commands, after: Duration) {
    if autosave_at(app, after).is_some_and(|at| at <= app.now.instant) {
        send(app, cmds, Step::Save);
    }
}

/// What the large documents tell through the docs group: a command and a cancel go to the runtime
/// after the commands of the root, words to the status line (COMP-3, TICKET-7).
pub(crate) fn told(app: &mut App, cmds: &mut Commands, out: large::Out) {
    match out {
        large::Out::Do(cmd) => cmds.files.push(Cmd::Large(cmd)),
        large::Out::Cancel { doc, part, ticket } => cmds
            .files
            .push(Cmd::Safe(SafeCmd::Cancel(Task::Large(doc, part), ticket))),
        large::Out::Flash(words) => info::flash(app, words),
        // The place of an open that a scan counted: the words that the file has no such line go.
        large::Out::Reached(line) => files_open::unsay_no_line(app, line),
        // The docs group gives it to the question of the backups (`docs::backups::large_said`);
        // `Stays` is read by the sender of the message (`quit`, `answer`).
        large::Out::Backup(_) | large::Out::Stays => {}
    }
}

/// An answer of the runtime for a large document. A save that a quit waits for and that did not
/// write keeps zendo open once (WRITE-7).
pub(crate) fn answer(app: &mut App, cmds: &mut Commands, msg: News) {
    let stays = docs_stays_news(app, cmds, msg);
    // A quit that waited for the answer stays once; the second quit leaves (WRITE-7, WRITE-34).
    if app.quit && stays {
        app.quit = false;
        send(app, cmds, Step::Warn);
        app.status.update(
            status::Msg::Append("zendo stays open: quit again to leave without the edits".into()),
            app.now.instant,
        );
    }
}

/// The answer goes to the large documents; true when they tell that zendo stays open.
fn docs_stays_news(app: &mut App, cmds: &mut Commands, msg: News) -> bool {
    let mut stays = false;
    for out in app
        .docs
        .update(docs::Msg::News(docs::News::Large(msg)), app.now)
    {
        stays |= matches!(out, docs::Out::Large(large::Out::Stays));
        files_apply::docs_said(app, cmds, out);
    }
    stays
}

#[cfg(test)]
#[path = "write_large_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "write_large_props_tests.rs"]
mod props;
