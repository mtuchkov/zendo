//! Write mode of a large document (A6b stage 5b, DOC-32): `i` or enter starts it over the windows
//! of the document; the keys edit the lines of the view and the edits go into its draft (DOC-27).
//! The save, the autosave, esc, the quit and the open of another document send the draft off the
//! loop (DOC-31). A save that wrote the file scans it again; a save that met a change of the file
//! keeps the edits, not saved, and tells the user: the old file is gone, and zendo cannot make the
//! text of the edits over the file on the disk, so it asks no question with a choice of the two
//! texts. Esc twice drops such edits; the quit leaves without them the second time (A6W-102,
//! WRITE-7). A backup that waits shows its question with the bytes and the hashes of the two files
//! (WRITE-26, A6W-110).
use super::{App, Commands, Duration, Focus, Instant, KeyEvent};
use crate::core::app::leaving_group::Again;
use crate::core::app::read::large as read_large;
use crate::core::app::shown;
use crate::core::app::{chat, files_apply, info, modes, quit_wait, work};
use crate::core::docs;
use crate::core::shared::large_doc::{Edit, Move, Step};
use crate::core::shared::large_draft::Saved;
use crate::core::shared::large_read;
use crate::keys;
use crate::keys::WriteAct;
use std::path::PathBuf;

fn send(app: &mut App, cmds: &mut Commands, step: Step) {
    let height = read_large::height(app);
    files_apply::docs_msg(app, cmds, docs::Msg::large_write(step, height));
}

/// Write mode is on in the large document of the note pane.
pub(in crate::core) fn writes(app: &App) -> bool {
    app.docs.large_writes()
}

/// `i` or enter: write mode on the large document of the note pane, if it shows one; true then.
pub(in crate::core) fn start(app: &mut App, cmds: &mut Commands) -> bool {
    let height = read_large::height(app);
    let start = docs::Msg::Wish(docs::Wish::LargeStart { height });
    let mut started = false;
    for out in shown::docs(app, start) {
        match out {
            docs::Out::LargeWrites => started = true,
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    if started {
        app.focus = Focus::Note;
    }
    started
}

/// A key of write mode on a large document: true when it took the key.
pub(in crate::core) fn key(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    act: Option<WriteAct>,
) -> bool {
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
    files_apply::docs_msg(app, cmds, docs::Msg::large_move(Move::Lines(by), height));
    work::interact(app, cmds, 1);
    true
}

/// The quit: the edits of a large document go to the save, and the exit waits for it (WRITE-7).
/// False when zendo stays open: edits in no file keep it open once, and the status line names
/// the file and why; the second quit leaves without them (WRITE-34, A6W-180, A6W-191).
pub(in crate::core) fn quit(app: &mut App, cmds: &mut Commands) -> bool {
    !docs_stays(app, cmds, docs::Msg::large_quit())
}

/// A message of the docs group; true when it tells `Out::Stays`: the quit stays open once.
pub(in crate::core) fn docs_stays(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> bool {
    let mut stays = false;
    for out in shown::docs(app, msg) {
        stays |= matches!(out, docs::Out::Stays);
        files_apply::docs_said(app, cmds, out);
    }
    stays
}

/// The time of the autosave of the edits of a large document, `after` the last edit: none while
/// no change waits for it (WRITE-9).
pub(in crate::core) fn autosave_at(app: &App, after: Duration) -> Option<Instant> {
    app.wakes
        .large_edited
        .filter(|_| app.docs.large_autosave_waits())
        .map(|at| at + after)
}

/// The autosave once the edits paused for `after`.
pub(in crate::core) fn autosave(app: &mut App, cmds: &mut Commands, after: Duration) {
    if autosave_at(app, after).is_some_and(|at| at <= app.now.instant) {
        send(app, cmds, Step::Save);
    }
}

/// An answer of the runtime for a large document. While the quit waits, the window of the quit
/// shows the edits that are in no file, and a save that did not write, also of a document that
/// closed and dropped its edits; zendo stays open. Try again saves the edits that are kept again;
/// edits that were dropped cannot go again (WRITE-43, WRITE-45, WRITE-34, DOC-36).
pub(in crate::core) fn answer(app: &mut App, cmds: &mut Commands, news: docs::News) {
    let refused = refused_save(&news);
    let (dropped, before) = (app.docs.large_dropped().len(), app.status.view().said);
    let stays = docs_stays(app, cmds, docs::Msg::News(news));
    if !app.quit {
        return;
    }
    let kept = if stays {
        app.docs.large_in_no_file()
    } else {
        Vec::new()
    };
    for (path, why) in &kept {
        quit_wait::failed(app, cmds, path.clone(), || why.to_string(), Again::Text);
    }
    // A document that closed while the quit waits and dropped edits, or whose save did not write
    // and that the status bar just named: the edits cannot go again.
    let said = app
        .status
        .view()
        .said
        .filter(|said| Some(said) != before.as_ref());
    let mut gone: Vec<(PathBuf, String)> = app.docs.large_dropped()[dropped..]
        .iter()
        .map(|path| {
            (
                path.clone(),
                "the edits are dropped: they could not be saved over the file".into(),
            )
        })
        .collect();
    gone.extend(refused.zip(said).filter(|(path, said)| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        said.contains(name.as_ref()) && !kept.iter().any(|(row, _)| row == path)
    }));
    for (path, why) in gone {
        quit_wait::failed(app, cmds, path, || why, Again::Cannot);
    }
}

/// The file of a save of a large document whose answer says that it did not write.
fn refused_save(news: &docs::News) -> Option<PathBuf> {
    match news {
        docs::News::Large(large_read::News::Saved { path, answer, .. }) => {
            (!matches!(answer, Ok(Saved::Written(_)))).then(|| path.clone())
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "write_large_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "write_large_props_tests.rs"]
mod props;
