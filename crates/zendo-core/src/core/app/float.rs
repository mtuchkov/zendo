//! The new note in a float (FLOAT-1 to FLOAT-15): a second editor in write mode, with a draft and
//! a view of its own, that the writer makes active while the float is open, so every key of write
//! mode works as in the note pane (ACTIVE-2). The screen behind keeps its own state.
use super::{App, Commands, KeyEvent};
use crate::core::app::shown;
use crate::core::app::{
    count, date_keys, files, files_apply, files_open, find, input, selection, steps, work, write,
};
use crate::core::docs;
use crate::keys;
use crate::keys::Pane;

/// `alt-n`, `n`: a new note in a float over the screen; the open file in write mode is saved
/// first (FLOAT-1, FLOAT-4, FLOAT-5). Nothing while a float is open (FLOAT-11).
pub(in crate::core) fn open_float(app: &mut App, cmds: &mut Commands) {
    if app.docs.float_open() {
        return;
    }
    if app.docs.writing() {
        files::save(app, cmds);
    }
    // The new note is the latest wish of the user: a step file that waits opens no more (A5R-30).
    steps::drop_step_read(app, cmds);
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::editor_open_float(app.cfg.notes_off.clone()),
    );
}

/// `esc`: save the note, ask the name model for its title, and give back the screen as it was.
/// A note without text makes no file (FLOAT-3, FLOAT-12, FLOAT-13, FLOAT-19).
pub(in crate::core) fn close_float(app: &mut App, cmds: &mut Commands) {
    // PROFILE-16: with the notes off, the float saves no note, asks for no title and makes no
    // recent file.
    let off = notes_off(app);
    if !off {
        files::save(app, cmds);
    }
    // The docs group closes the float that is open and tells its facts (the event of the close).
    let mut closed = None;
    for out in shown::docs(app, docs::Msg::Wish(docs::Wish::CloseFloat)) {
        match out {
            docs::Out::FloatClosed { opened, path, text } => closed = Some((opened, path, text)),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    let Some((opened, made, text)) = closed else {
        return;
    };
    let made = made.filter(|_| !off);
    if let Some(p) = &made {
        work::title_on_close(app, cmds, (opened, p.clone(), text));
    }
    // A place to open that came while the float had the view (FLOAT-3).
    files_open::place_when_open(app, cmds);
    // The new note is a recent file (FIND-6).
    if let Some(p) = made {
        find::add_recent(app, cmds, &p);
    }
}

/// The float is open with the notes off: it shows their error and keeps no text (PROFILE-16).
pub(in crate::core) fn notes_off(app: &App) -> bool {
    app.docs.float_failed()
}

/// A key in the float: the keys of write mode; the keys that open a pane or move the focus do
/// nothing (FLOAT-10).
pub(in crate::core) fn key_float(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{GlobalAct, WriteAct};
    let global = app.keys.get::<keys::GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        count::did(app, cmds, Pane::Global, "help");
        return input::open_help(app, Pane::Write);
    }
    if date_keys::date_key(app, cmds, Pane::Write, &k)
        || selection::selection_key(app, cmds, Pane::Write, &k)
    {
        return;
    }
    let local = app.keys.get::<keys::WriteAct>(&k);
    // PROFILE-16: with the notes off, only the keys that close the float work.
    if notes_off(app) {
        return match (local, global) {
            (Some(WriteAct::Done), _) => close_float(app, cmds),
            (None, Some(GlobalAct::Quit)) => {
                close_float(app, cmds);
                input::global_key(app, cmds, GlobalAct::Quit, Pane::Write);
            }
            _ => {}
        };
    }
    // The keys that open a pane or move the focus do nothing in the float (FLOAT-10).
    let inert = |a: &WriteAct| {
        matches!(
            a,
            WriteAct::Chat | WriteAct::Delta | WriteAct::ToggleTree | WriteAct::AddToChat
        )
    };
    count::did_some(
        app,
        cmds,
        Pane::Write,
        local.filter(|a| !inert(a)).map(WriteAct::name),
    );
    match (local, global) {
        (Some(WriteAct::Done), _) => close_float(app, cmds),
        (Some(a), _) if inert(&a) => {}
        (Some(_), _) | (None, None) => write::key_write(app, cmds, k, local),
        // The quit saves the note of the float and keeps the float open until the exit ends: a
        // write that fails at the exit leaves its text in the float (WRITE-7, S76-1).
        (None, Some(GlobalAct::Quit)) => {
            input::global_key(app, cmds, GlobalAct::Quit, Pane::Write);
        }
        // The global keys that open no pane and move no focus work (KEYMAP-3, FLOAT-10).
        (None, Some(a @ (GlobalAct::Wider | GlobalAct::Narrower | GlobalAct::Music))) => {
            input::global_key(app, cmds, a, Pane::Write);
        }
        (None, Some(_)) => {}
    }
}

#[cfg(test)]
#[path = "float_tests.rs"]
mod tests;
