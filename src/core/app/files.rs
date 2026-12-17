//! Files: open, reload, write mode, save, and changes on disk.
use crate::core::shared::disk::{Look, Seen};
use crate::text::note_names;
use super::{App, Commands, Focus, Mode, Overlay, Pass, PathBuf, Place, SESSIONS};
#[cfg(test)]
use crate::core::shared::Ticket;
#[cfg(test)]
use crate::core::shared::note::Note;
use crate::core::{agent, docs, editor, hold, jobs, library as core_library, picker, recaps, shared, tips as core_tips, titles, ui, writes};
use crate::core::app::{ViewMsg, attention, board, branch, conflict, cursor_map, events, files_apply, files_open, find, float, info, library as app_library, modes, new, note_tabs, steps, tips as app_tips, tree, undo, version, wake, work, worktree, write_large};
use crate::core::app::chip_keys::tools;
use crate::core::app::note_tabs::colors;
use crate::core::app::read::large;
use crate::core::app::work::names;
use crate::core::editor::read;
use crate::core::shared::AfterWrite;
use std::mem;

/// Read the documents again: also after the agent may have written a note. The file of the
/// last save is no change: the editor keeps the empty lines at the end and the cursor (NOTE-3).
pub fn reload(app: &mut App, cmds: &mut Commands) {
    app_library::reload(app, cmds);
}

/// The documents came from the disk, as the root gives them to the docs group: the unit tests
/// load them. In write mode the editor takes a change of its file
/// from outside as one external operation of the loglet, merged with the text that is not
/// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
/// the text of the open document goes on. A file that a second zendo writes now keeps the text
/// that the library has, as a file whose write waits (S71-23).
#[cfg(test)]
pub(crate) fn notes_loaded(app: &mut App, cmds: &mut Commands, ticket: Ticket, notes: Vec<Note>, gone: &[PathBuf], busy: Vec<PathBuf>) {
    files_apply::docs_msg(app, cmds, docs::Msg::Library(core_library::Msg::Loaded { ticket, notes, gone: gone.to_vec(), waiting: busy.clone(), busy }));
}

/// Put the reader where `place` says, now or when the text of the open document comes: a
/// file from outside the notes is read first (DOC-9).
pub(crate) fn when_open(app: &mut App, cmds: &mut Commands, place: Place) {
    files_open::when_open(app, cmds, place);
    files_open::place_when_open(app, cmds);
}

pub fn start_write(app: &mut App, cmds: &mut Commands, new: bool) {
    if !new && write_large::start(app, cmds) { return } // edits over windows (DOC-32)
    // A file that zendo could not read is no new note: its bytes stay (S71-21, FAIL-5).
    if let Some(why) = (!new).then(|| app_library::unwritable(app, cmds)).flatten() {
        return info::flash(app, why);
    }
    // Write mode is on the document that shows: a file that opens does not come (DOC-12).
    app_library::drop_open(app, cmds);
    steps::drop_step_read(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unpin));
    if new {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::StartNew));
    } else if let Some(n) = info::note(app) {
        // Write mode goes on from the text that read mode shows (DOC-1): the text that the note
        // pane holds stays in its editor, with no copy (BUDGET-1).
        let held = app.docs.writer().float().is_none() && ui::held_editor(app, Pass::Front, n).is_some();
        let text = || ui::doc_lines(app, Pass::Front, n).join("\n").trim_end_matches('\n').to_string();
        let start = if held { editor::Msg::StartHeld } else { editor::Msg::StartOn { text: text(), path: n.path.clone() } };
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(start));
        undo::resume_log(app, cmds);
        cursor_map::cursor_to_editor(app, cmds);
        files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::KeepScreenRow));
    } else {
        return start_write(app, cmds, true);
    }
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::NotSaved));
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Write)));
    app.focus = Focus::Note;
}

/// Save the editor. The runtime does not write over a change of the file from outside: it
/// answers with that change, and the docs group merges it (UNDO-6, WRITE-10).
pub fn save(app: &mut App, cmds: &mut Commands) {
    write_note(app, cmds);
}

/// Write the text of the editor to its file. A new note gets its file name from the title.
pub(crate) fn write_note(app: &mut App, cmds: &mut Commands) {
    // PROFILE-16: the float with the notes off writes no note.
    if float::notes_off(app) {
        return;
    }
    // The text is made once, and each part that keeps it shares it (BUDGET-1).
    let outs = app.docs.update(docs::Msg::Editor(editor::Msg::SaveText), app.now);
    let Some((body, whole)) = outs.into_iter().find_map(|out| if let docs::Out::Editor(editor::Out::SaveText(saved)) = out { Some(saved) } else { None }) else { return };
    let text = body.start(body.len() - 1);
    let empty = text.trim().is_empty() || text.trim() == "#";
    let new = app.docs.writer().path().is_none();
    let path = match app.docs.writer().path() {
        Some(p) => p.clone(),
        None if empty => return,
        None => {
            // Without a title: the first line of the body (FLOAT-17).
            let first = titles::body_of(&text).lines().next().unwrap_or("note").to_string();
            let title = note_names::title_of(&body).unwrap_or(first);
            version::new_note_path(app, &title)
        }
    };
    // The model takes the text as saved now: the loglet of the document has it as the text
    // on disk (UNDO-16), and a write that fails comes back as a message.
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Flush { text, whole }));
    undo::keep_log(app, cmds, &path);
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Saved { path: path.clone() }));
    // A new note does not take a file that is there (NOTE-35).
    files_apply::docs_msg(app, cmds, docs::Msg::Write { path: path.clone(), body: body.clone(), new });
    // The editor's document is the open one, and a new note keeps its chat tool (TOOLS-5); a float's is not.
    if app.docs.writer().float().is_none() {
        tools::first_save(app, cmds, new, &path);
        app_library::saved(app, cmds, path, body);
    }
    work::mark_edited(app, cmds);
}

/// Ask for the write of `body` to the document `path`. The list of the documents has the
/// text at once; the command holds what the file had before (WRITE-13).
pub(crate) fn write_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    files_apply::docs_msg(app, cmds, docs::Msg::Write { path, body: body.into(), new: false });
}

/// A job of zendo gave the document `path` the text `body`: the model has it at once, and
/// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
pub(crate) fn change_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::External { path: path.clone(), text: body.trim_end_matches('\n').to_string() }));
    write_doc(app, cmds, path, body);
}

/// What the runtime tells the writes goes to the docs group (COMP-6). A write that the runtime
/// did lets the steps that waited for it go on; a failed one is told once, and keeps its text in
/// the editor, marked as not saved (WRITE-3, FAIL-1).
pub(crate) fn writes_news(app: &mut App, cmds: &mut Commands, news: docs::News) {
    for out in app.docs.update(docs::Msg::News(news), app.now) {
        match out {
            docs::Out::Writes(writes::Out::Go(steps)) => written(app, cmds, steps),
            docs::Out::Writes(writes::Out::Failed { path, error, stopped }) => not_written(app, cmds, path, error, stopped),
            docs::Out::Writes(writes::Out::Placed { asked, at }) => files_apply::note_placed(app, cmds, &asked, &at),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
}

/// The runtime wrote a document: the steps that waited for its writes go on.
fn written(app: &mut App, cmds: &mut Commands, steps: Vec<AfterWrite>) {
    events::agent_msg(app, cmds, agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir)));
    steps.into_iter().for_each(|step| undo::after_write(app, cmds, step));
}

/// The runtime could not write the document `path`: the user sees why once. `stopped`: an exit
/// stopped for its text already.
fn not_written(app: &mut App, cmds: &mut Commands, path: PathBuf, error: String, stopped: bool) {
    // WRITE-7, FAIL-1: a write that fails during the exit keeps zendo open, once for its text
    // (S76-3).
    let stop = app.quit && !stopped;
    if stop {
        files_apply::docs_msg(app, cmds, docs::Msg::Writes(writes::Msg::ExitStopped(path)));
    }
    info::flash(app, format!("not saved: {error}"));
    if stop {
        app.quit = false;
        info::flash(app, format!("not saved: {error} · zendo stays open: copy the text, or quit again to leave without it"));
    }
}

pub fn finish_write(app: &mut App, cmds: &mut Commands) {
    save(app, cmds);
    work::ask_for_meta(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read)));
    // The read cursor on the char of the write cursor, at the same height on the screen.
    cursor_map::cursor_to_read(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::KeepScreenRow));
}

/// Ask for a look at the disk now: an event of the user needs the facts of this moment. The
/// changes made outside zendo (Claude Code, git pull, another editor) come by themselves: the
/// disk is a subscription (`sub::subscriptions`).
pub(crate) fn look_now(app: &mut App, cmds: &mut Commands) {
    // The look asks about each path that the screen names now.
    let named = branch::named_paths(app);
    app_library::watch(app, cmds, named);
    // The library gives the look the number of the next look.
    let branches = branch::branch_paths(app);
    app_library::look(app, cmds, branches);
}


/// A look at the disk beside the documents, with the notes folder, the open document and the
/// number of the last look: the source of the disk looks with it (SUB-3).
pub(crate) fn look(app: &App, branches: Vec<PathBuf>) -> Look {
    let files = app.docs.library_view();
    let (notes, open) = (files.notes_dir.to_path_buf(), files.current.cloned());
    Look { root: app.cfg.root.clone(), notes, open, branches, sessions: SESSIONS, exist: branch::named_paths(app), stamp: colors::rule_files(app), number: app.docs.last_look() }
}

/// A path came on the screen that the looks do not ask about yet, or whose branch the library
/// neither knows nor waits for: ask for it. The look has a number of its own, which the source of
/// the disk takes too: the next look of the source is new to it, so a change after this look still
/// comes (SUB-3).
pub(crate) fn look_for_new_paths(app: &mut App, cmds: &mut Commands) {
    let wanted = branch::branch_paths(app);
    let unknown = app_library::branches(app, cmds, wanted);
    let named = branch::named_paths(app);
    let new = app_library::watch(app, cmds, named);
    if new || !unknown.is_empty() {
        app_library::look(app, cmds, unknown);
    }
}

/// What the runtime tells the library goes to it through the docs group (COMP-6). A look goes with
/// what the root does first: the backups that it found go to their question, and the library gets
/// the active agent session; then the library tells what changed (`seen_changed`).
pub(crate) fn library_news(app: &mut App, cmds: &mut Commands, news: core_library::News) {
    if let core_library::News::Seen(seen) = &news {
        before_look(app, cmds, seen);
    }
    files_apply::docs_msg(app, cmds, docs::Msg::News(docs::News::Library(news)));
}

/// What the root does with a look before the library takes it: the backups that it found go to
/// their question (WRITE-23), and the library gets the active agent session (SESSIONS-23).
fn before_look(app: &mut App, cmds: &mut Commands, seen: &Seen) {
    conflict::backups_seen(app, cmds, seen.backups.clone());
    app_library::session(app, cmds, app.state.session);
}

/// What follows from what a look changed.
pub(crate) fn seen_changed(app: &mut App, cmds: &mut Commands, mut changed: shared::Changed) {
    // The facts of this look can name paths that no look was asked about, such as the last
    // document of the session in a worktree that the model did not know: the screen follows
    // the session at the answer of one more look, which asks about them (FILES-51).
    // The same holds when the worktree of the session came with this look (FILES-38).
    let watched = |app: &mut App, cmds: &mut Commands| {
        let named = branch::named_paths(app);
        app_library::watch(app, cmds, named)
    };
    if (changed.follow || changed.worktree) && watched(app, cmds) {
        changed.follow = false;
        app_library::follow_at_look(app, cmds);
        look_now(app, cmds);
        if mem::take(&mut changed.worktree) && app.state.tree {
            info::scan_tree(app, cmds);
        }
    }
    // The file of the delta pane in git HEAD can be different now.
    if changed.git || changed.notes {
        work::head_again(app, cmds);
        events::agent_msg(app, cmds, agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir)));
    }
    if changed.worktree || changed.follow {
        // The checkout of the active agent session came or went, or the session is a
        // different one: its version of the open document shows, and the tree lists the
        // checkout and shows the open document (FILES-38, FILES-32, FILES-58).
        version::follow_session(app, cmds);
        if changed.worktree && app.state.tree {
            info::scan_tree(app, cmds);
        }
        tree::follow_open_file(app, cmds);
    }
    if changed.follow {
        new::start_has_disk(app, cmds);
    }
    if changed.absent && app.overlays.has(Overlay::Find) {
        // A recent file that is gone does not show (FIND-7).
        find::run_again(app, cmds);
    }
    if changed.structure {
        tree::load_structure(app, cmds);
    }
    if changed.notes {
        large::touched(app, cmds);
        app_library::reload_soon(app, cmds);
        work::mark_tree(app, cmds);
    }
}

/// The steps that follow the state and the time, after a message (`wake::after`).
pub(crate) fn settle(app: &mut App, cmds: &mut Commands) {
    app_tips::tips_msg(app, cmds, core_tips::Msg::MusicWaits(super::tips::music_waits(app)));
    version::peek_tick(app, cmds);
    if tree::tree_stale(app, cmds) {
        info::scan_tree(app, cmds);
        work::mark_tree(app, cmds);
    }
    work::sync_visit(app, cmds);
    find::track_recent(app, cmds);
    worktree::worktree_recap_tick(app, cmds);
    names::api_tick(app, cmds);
    work::recap_tick(app, cmds);
    board::board_tick(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Hold(hold::Msg::Tick(app.now.instant)));
    attention::attention_tick(app, cmds);
    tools::doc_msg(app, cmds, false);
    wake::settle_times(app, cmds);
}

/// Open any file of the repo, in the version of the active agent session (FILES-42).
pub fn open_file(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    steps::drop_step_read(app, cmds);
    if app.docs.writer().mode() == Mode::Write {
        save(app, cmds);
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Mode(Mode::Read)));
    }
    // A file that opens closes the theme picker; the theme that shows stays, not saved. It closes
    // first: the open asks for the wrap of the screen without it (DOC-14).
    modes::picker_msg(app, cmds, picker::Msg::Close);
    let path = version::session_path(app, &path);
    conflict::show(app, cmds, path.clone());
    // The current document again shows at its top now (`Out::Again`); another one when its open
    // answers (DOC-9).
    app_library::open(app, cmds, path);
    note_tabs::show_tab_of_open(app, cmds);
}
