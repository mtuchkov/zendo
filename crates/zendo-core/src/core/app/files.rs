//! Files: open, reload, write mode, save, and changes on disk.
use super::{App, Commands, Focus, Mode, PathBuf, Place, SESSIONS, fit};
use crate::core::app::chip_keys::tools;
use crate::core::app::note_tabs::colors;
use crate::core::app::shown;
use crate::core::app::{
    branch, conflict, cursor_map, events, files_apply, files_open, float, info,
    library as app_library, modes, note_tabs, steps, undo, version, work, write_large,
};
use crate::core::screen::look;
#[cfg(test)]
use crate::core::shared::Ticket;
use crate::core::shared::disk::Look;
use crate::core::shared::editor_io;
#[cfg(test)]
use crate::core::shared::note::Note;
use crate::core::shared::note_title::body_of as title_body;
use crate::core::{agent, docs, ui};
use crate::text::note_names;

/// Read the documents again: also after the agent may have written a note. The file of the
/// last save is no change: the editor keeps the empty lines at the end and the cursor (NOTE-3).
pub(in crate::core) fn reload(app: &mut App, cmds: &mut Commands) {
    app_library::reload(app, cmds);
}

/// The documents came from the disk, as the root gives them to the docs group: the unit tests
/// load them. In write mode the editor takes a change of its file
/// from outside as one external operation of the loglet, merged with the text that is not
/// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
/// the text of the open document goes on. A file that a second zendo writes now keeps the text
/// that the library has, as a file whose write waits (S71-23).
#[cfg(test)]
pub(in crate::core) fn notes_loaded(
    app: &mut App,
    cmds: &mut Commands,
    ticket: Ticket,
    notes: Vec<Note>,
    gone: &[PathBuf],
    busy: Vec<PathBuf>,
) {
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::library_loaded(ticket, notes, gone.to_vec(), busy.clone(), busy, None),
    );
}

/// Put the reader where `place` says, now or when the text of the open document comes: a
/// file from outside the notes is read first (DOC-9).
pub(in crate::core) fn when_open(app: &mut App, cmds: &mut Commands, place: Place) {
    files_open::when_open(app, cmds, place);
    files_open::place_when_open(app, cmds);
}

/// Write mode starts on the document that opened: a new file takes the keys (FILES-19); a tab that
/// comes back in write mode leaves them where they are, as the user can write in the chat by now
/// (TABS-25).
pub(in crate::core) fn write_opened(app: &mut App, cmds: &mut Commands) {
    let comes_back = note_tabs::active_tab(app).is_some_and(|tab| tab.write);
    let focus = app.focus;
    start_write(app, cmds, false);
    if comes_back {
        app.focus = focus;
    }
}

pub(in crate::core) fn start_write(app: &mut App, cmds: &mut Commands, new: bool) {
    if !new && write_large::start(app, cmds) {
        return;
    } // edits over windows (DOC-32)
    // A file that zendo could not read is no new note: its bytes stay (S71-21, FAIL-5).
    if let Some(why) = (!new).then(|| app_library::unwritable(app, cmds)).flatten() {
        return info::flash(app, why);
    }
    // Write mode is on the document that shows: a file that opens does not come (DOC-12).
    app_library::drop_open(app, cmds);
    steps::drop_step_read(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::view_unpin());
    if !new {
        // The rows put the read cursor on the place in the text of the tab that comes back, before
        // the editor takes it (TABS-25, DOC-4).
        fit::read_placed(app, cmds);
    }
    if new {
        files_apply::docs_msg(app, cmds, docs::Msg::editor_start_new());
    } else if let Some(n) = info::note_facts(app) {
        // Write mode goes on from the text that read mode shows (DOC-1): the text that the note
        // pane holds stays in its editor, with no copy (BUDGET-1).
        let held = !app.docs.float_open() && ui::held_lines(app, &n).is_some();
        let text = || {
            ui::doc_lines(app, &n)
                .join("\n")
                .trim_end_matches('\n')
                .to_string()
        };
        let start = if held {
            docs::Msg::editor_start_held()
        } else {
            docs::Msg::editor_start_on(text(), n.path.to_path_buf())
        };
        files_apply::docs_msg(app, cmds, start);
        undo::resume_log(app, cmds);
        cursor_map::cursor_to_editor(app, cmds);
        files_apply::docs_msg(app, cmds, docs::Msg::read_keep_screen_row());
    } else {
        return start_write(app, cmds, true);
    }
    files_apply::docs_msg(app, cmds, docs::Msg::editor_not_saved());
    files_apply::docs_msg(app, cmds, docs::Msg::editor_mode(Mode::Write));
    app.focus = Focus::Note;
}

/// Save the editor. The runtime does not write over a change of the file from outside: it
/// answers with that change, and the docs group merges it (UNDO-6, WRITE-10).
pub(in crate::core) fn save(app: &mut App, cmds: &mut Commands) {
    write_note(app, cmds);
}

/// Write the text of the editor to its file. A new note gets its file name from the title.
pub(in crate::core) fn write_note(app: &mut App, cmds: &mut Commands) {
    // PROFILE-16: the float with the notes off writes no note.
    if float::notes_off(app) {
        return;
    }
    // The text is made once, and each part that keeps it shares it (BUDGET-1).
    let outs = shown::docs(app, docs::Msg::editor_save_text());
    let Some((body, whole)) = outs.into_iter().find_map(|out| {
        if let docs::Out::Editor(editor_io::Out::SaveText(saved)) = out {
            Some(saved)
        } else {
            None
        }
    }) else {
        return;
    };
    let text = body.start(body.len() - 1);
    let empty = text.trim().is_empty() || text.trim() == "#";
    let new = app.docs.edit_path().is_none();
    let path = match app.docs.edit_path() {
        Some(p) => p.clone(),
        None if empty => return,
        None => {
            // Without a title: the first line of the body (FLOAT-17).
            let first = title_body(&text)
                .lines()
                .next()
                .unwrap_or("note")
                .to_string();
            let title = note_names::title_of(&body).unwrap_or(first);
            version::new_note_path(app, &title)
        }
    };
    // The model takes the text as saved now: the loglet of the document has it as the text
    // on disk (UNDO-16), and a write that fails comes back as a message.
    files_apply::docs_msg(app, cmds, docs::Msg::editor_flush(text, whole));
    undo::keep_log(app, cmds, &path);
    files_apply::docs_msg(app, cmds, docs::Msg::editor_saved(path.clone()));
    // A new note does not take a file that is there (NOTE-35).
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Write {
            path: path.clone(),
            body: body.clone(),
            new,
        },
    );
    // The editor's document is the open one, and a new note keeps its chat tool (TOOLS-5); a float's is not.
    if !app.docs.float_open() {
        tools::first_save(app, cmds, new, &path);
        app_library::saved(app, cmds, path, body);
    }
    work::mark_edited(app, cmds);
}

/// Ask for the write of `body` to the document `path`. The list of the documents has the
/// text at once; the command holds what the file had before (WRITE-13).
pub(in crate::core) fn write_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Write {
            path,
            body: body.into(),
            new: false,
        },
    );
}

/// A job of zendo gave the document `path` the text `body`: the model has it at once, and
/// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
pub(in crate::core) fn change_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::editor_external(path.clone(), body.trim_end_matches('\n').to_string()),
    );
    write_doc(app, cmds, path, body);
}

/// A place opens, or the tab changes: the editor in front ends its write mode as `done` ends it
/// (`finish_write`, NAV-2, TABS-11).
pub(in crate::core) fn finish_writing(app: &mut App, cmds: &mut Commands) {
    files_apply::docs_msg(app, cmds, docs::Msg::editor_finish());
}

pub(in crate::core) fn finish_write(app: &mut App, cmds: &mut Commands) {
    save(app, cmds);
    work::ask_for_meta(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::editor_mode(Mode::Read));
    // The read cursor on the char of the write cursor, at the same height on the screen.
    cursor_map::cursor_to_read(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::read_keep_screen_row());
}

/// Ask for a look at the disk now: an event of the user needs the facts of this moment. The
/// changes made outside zendo (Claude Code, git pull, another editor) come by themselves: the
/// disk is a subscription (`sub::subscriptions`).
pub(in crate::core) fn look_now(app: &mut App, cmds: &mut Commands) {
    // The look asks about each path that the screen names now.
    let named = branch::named_paths(app);
    app_library::watch(app, cmds, named);
    // The library gives the look the number of the next look.
    let branches = branch::branch_paths(app);
    app_library::look(app, cmds, branches);
}

/// A look at the disk beside the documents, with the notes folder, the open document and the
/// number of the last look: the source of the disk looks with it (SUB-3).
pub(in crate::core) fn look(app: &App, branches: Vec<PathBuf>) -> Look {
    let files = app.docs.library_view();
    let (notes, open) = (files.notes_dir.to_path_buf(), files.current.cloned());
    Look {
        root: app.cfg.root.clone(),
        notes,
        open,
        branches,
        sessions: SESSIONS,
        exist: branch::named_paths(app),
        stamp: colors::rule_files(app),
        number: app.docs.last_look(),
    }
}

/// A path came on the screen that the looks do not ask about yet, or whose branch the library
/// neither knows nor waits for: ask for it. The look has a number of its own, which the source of
/// the disk takes too: the next look of the source is new to it, so a change after this look still
/// comes (SUB-3). The look asks each branch that the source asks under that number, not only the
/// unknown ones, so the two ask one question under one number (TICKET-1).
pub(in crate::core) fn look_for_new_paths(app: &mut App, cmds: &mut Commands) {
    let wanted = branch::branch_paths(app);
    let unknown = app_library::branches(app, cmds, wanted.clone());
    let named = branch::named_paths(app);
    let new = app_library::watch(app, cmds, named);
    if new || !unknown.is_empty() {
        app_library::look(app, cmds, wanted);
    }
}

/// What the root does with a look before the library takes it: the library gets the active agent
/// session, whose checkout the look follows (FILES-38, FILES-42).
fn before_look(app: &mut App, cmds: &mut Commands) {
    app_library::session(app, cmds, app.state.session);
}

/// A file opens: the text of write mode is saved, and write mode ends (DOC-12).
pub(in crate::core) fn leave_write(app: &mut App, cmds: &mut Commands) {
    save(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::editor_mode(Mode::Read));
}

/// Open any file of the repo, in the version of the active agent session (FILES-42).
pub(in crate::core) fn open_file(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    steps::drop_step_read(app, cmds);
    // Before write mode ends.
    note_tabs::left_by_open(app, cmds);
    // The editor in front ends its write mode, after a save (`leave_write`).
    files_apply::docs_msg(app, cmds, docs::Msg::editor_leave());
    // A file that opens closes the theme picker; the theme that shows stays, not saved. It closes
    // first: the open asks for the wrap of the screen without it (DOC-14).
    modes::look_msg(app, cmds, look::Msg::close());
    let path = version::session_path(app, &path);
    conflict::show(app, cmds, path.clone());
    // The current document again shows at its top now (`Out::Again`); another one when its open
    // answers (DOC-9).
    app_library::open(app, cmds, path);
    note_tabs::show_tab_of_open(app, cmds);
}

#[path = "files_news.rs"]
mod news;
pub(in crate::core) use news::{library_news, seen_changed, settle, writes_news};
