//! Files: open, reload, write mode, save, and changes on disk.
use super::{App, Commands, Focus, Mode, Overlay, Pass, PathBuf, Place, SESSIONS, notes};
#[cfg(test)]
use crate::core::shared::Ticket;
#[cfg(test)]
use crate::docs::notes::Note;

/// Read the documents again: also after the agent may have written a note. The file of the
/// last save is no change: the editor keeps the empty lines at the end and the cursor (NOTE-3).
pub fn reload(app: &mut App, cmds: &mut Commands) {
    crate::core::app::library::reload(app, cmds);
}

/// The documents came from the disk, as the root gives them to the docs group: the unit tests
/// load them. In write mode the editor takes a change of its file
/// from outside as one external operation of the loglet, merged with the text that is not
/// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
/// the text of the open document goes on. A file that a second zendo writes now keeps the text
/// that the library has, as a file whose write waits (S71-23).
#[cfg(test)]
pub(crate) fn notes_loaded(app: &mut App, cmds: &mut Commands, ticket: Ticket, notes: Vec<Note>, gone: &[PathBuf], busy: Vec<PathBuf>) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Library(crate::core::library::Msg::Loaded { ticket, notes, gone: gone.to_vec(), waiting: busy.clone(), busy }));
}

/// Put the reader where `place` says, now or when the text of the open document comes: a
/// file from outside the notes is read first (DOC-9).
pub(crate) fn when_open(app: &mut App, cmds: &mut Commands, place: Place) {
    crate::core::app::files_open::when_open(app, cmds, place);
    crate::core::app::files_open::place_when_open(app, cmds);
}

pub fn start_write(app: &mut App, cmds: &mut Commands, new: bool) {
    if !new && crate::core::app::write_large::start(app, cmds) { return } // edits over windows (DOC-32)
    // A file that zendo could not read is no new note: its bytes stay (S71-21, FAIL-5).
    if let Some(why) = (!new).then(|| crate::core::app::library::unwritable(app, cmds)).flatten() {
        return crate::core::app::info::flash(app, why);
    }
    // Write mode is on the document that shows: a file that opens does not come (DOC-12).
    crate::core::app::library::drop_open(app, cmds);
    crate::core::app::steps::drop_step_read(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
    if new {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::StartNew));
    } else if let Some(n) = crate::core::app::info::note(app) {
        // Write mode goes on from the text that read mode shows (DOC-1): the text that the note
        // pane holds stays in its editor, with no copy (BUDGET-1).
        let held = app.docs.writer().float().is_none() && crate::core::ui::held_editor(app, Pass::Front, n).is_some();
        let text = || crate::core::ui::doc_lines(app, Pass::Front, n).join("\n").trim_end_matches('\n').to_string();
        let start = if held { crate::core::editor::Msg::StartHeld } else { crate::core::editor::Msg::StartOn { text: text(), path: n.path.clone() } };
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(start));
        crate::core::app::undo::resume_log(app, cmds);
        crate::core::app::cursor_map::cursor_to_editor(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::KeepScreenRow));
    } else {
        return start_write(app, cmds, true);
    }
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::NotSaved));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Write)));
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
    if crate::core::app::float::notes_off(app) {
        return;
    }
    // The text is made once, and each part that keeps it shares it (BUDGET-1).
    let outs = app.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::SaveText), app.now);
    let Some((body, whole)) = outs.into_iter().find_map(|out| if let crate::core::docs::Out::Editor(crate::core::editor::Out::SaveText(saved)) = out { Some(saved) } else { None }) else { return };
    let text = body.start(body.len() - 1);
    let empty = text.trim().is_empty() || text.trim() == "#";
    let new = app.docs.writer().path().is_none();
    let path = match app.docs.writer().path() {
        Some(p) => p.clone(),
        None if empty => return,
        None => {
            // Without a title: the first line of the body (FLOAT-17).
            let first = crate::core::titles::body_of(&text).lines().next().unwrap_or("note").to_string();
            let title = notes::title_of(&body).unwrap_or(first);
            crate::core::app::version::new_note_path(app, &title)
        }
    };
    // The model takes the text as saved now: the loglet of the document has it as the text
    // on disk (UNDO-16), and a write that fails comes back as a message.
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Flush { text, whole }));
    crate::core::app::undo::keep_log(app, cmds, &path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Saved { path: path.clone(), at: app.now.local }));
    // A new note does not take a file that is there (NOTE-35).
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Write { path: path.clone(), body: body.clone(), new });
    // The editor's document is the open one, and a new note keeps its chat tool (TOOLS-5); a float's is not.
    if app.docs.writer().float().is_none() {
        crate::core::app::chip_keys::tools::first_save(app, cmds, new, &path);
        crate::core::app::library::saved(app, cmds, path, body);
    }
    crate::core::app::work::mark_edited(app, cmds);
}

/// Ask for the write of `body` to the document `path`. The list of the documents has the
/// text at once; the command holds what the file had before (WRITE-13).
pub(crate) fn write_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Write { path, body: body.into(), new: false });
}

/// A job of zendo gave the document `path` the text `body`: the model has it at once, and
/// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
pub(crate) fn change_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::External { path: path.clone(), text: body.trim_end_matches('\n').to_string() }));
    write_doc(app, cmds, path, body);
}

/// What the runtime tells the writes goes to the docs group (COMP-6). A write that the runtime
/// did lets the steps that waited for it go on; a failed one is told once, and keeps its text in
/// the editor, marked as not saved (WRITE-3, FAIL-1).
pub(crate) fn writes_news(app: &mut App, cmds: &mut Commands, news: crate::core::docs::News) {
    for out in app.docs.update(crate::core::docs::Msg::News(news), app.now) {
        match out {
            crate::core::docs::Out::Writes(crate::core::writes::Out::Go(steps)) => written(app, cmds, steps),
            crate::core::docs::Out::Writes(crate::core::writes::Out::Failed { path, error, stopped }) => not_written(app, cmds, path, error, stopped),
            out => crate::core::app::files_apply::docs_said(app, cmds, out),
        }
    }
}

/// The runtime wrote a document: the steps that waited for its writes go on.
fn written(app: &mut App, cmds: &mut Commands, steps: Vec<crate::core::shared::AfterWrite>) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
    steps.into_iter().for_each(|step| crate::core::app::undo::after_write(app, cmds, step));
}

/// The runtime could not write the document `path`: the user sees why once. `stopped`: an exit
/// stopped for its text already.
fn not_written(app: &mut App, cmds: &mut Commands, path: PathBuf, error: String, stopped: bool) {
    // WRITE-7, FAIL-1: a write that fails during the exit keeps zendo open, once for its text
    // (S76-3).
    let stop = app.quit && !stopped;
    if stop {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Writes(crate::core::writes::Msg::ExitStopped(path)));
    }
    crate::core::app::info::flash(app, format!("not saved: {error}"));
    if stop {
        app.quit = false;
        crate::core::app::info::flash(app, format!("not saved: {error} · zendo stays open: copy the text, or quit again to leave without it"));
    }
}

pub fn finish_write(app: &mut App, cmds: &mut Commands) {
    save(app, cmds);
    crate::core::app::work::ask_for_meta(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    // The read cursor on the char of the write cursor, at the same height on the screen.
    crate::core::app::cursor_map::cursor_to_read(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::KeepScreenRow));
}

/// Ask for a look at the disk now: an event of the user needs the facts of this moment. The
/// changes made outside zendo (Claude Code, git pull, another editor) come by themselves: the
/// disk is a subscription (`sub::subscriptions`).
pub(crate) fn look_now(app: &mut App, cmds: &mut Commands) {
    // The look asks about each path that the screen names now.
    let named = crate::core::app::branch::named_paths(app);
    crate::core::app::library::watch(app, cmds, named);
    // The library gives the look the number of the next look.
    let branches = crate::core::app::branch::branch_paths(app);
    crate::core::app::library::look(app, cmds, branches);
}


/// A look at the disk beside the documents, with the notes folder, the open document and the
/// number of the last look: the source of the disk looks with it (SUB-3).
pub(crate) fn look(app: &App, branches: Vec<PathBuf>) -> crate::docs::disk::Look {
    let files = app.docs.library_view();
    let (notes, open) = (files.notes_dir.to_path_buf(), files.current.cloned());
    crate::docs::disk::Look { root: app.cfg.root.clone(), notes, open, branches, sessions: SESSIONS, exist: crate::core::app::branch::named_paths(app), stamp: crate::core::app::note_tabs::colors::rule_files(app), number: app.docs.last_look() }
}

/// A path came on the screen that no look has told about, or whose branch none has told:
/// ask for it. The look has a number of its own, which the source of the disk takes too: the
/// next look of the source is new to it, so a change after this look still comes (SUB-3).
pub(crate) fn look_for_new_paths(app: &mut App, cmds: &mut Commands) {
    let wanted = crate::core::app::branch::branch_paths(app);
    let unknown = crate::core::app::library::branches(app, cmds, wanted);
    let named = crate::core::app::branch::named_paths(app);
    let new = crate::core::app::library::watch(app, cmds, named);
    if new || !unknown.is_empty() {
        crate::core::app::library::look(app, cmds, unknown);
    }
}

/// What the runtime tells the library goes to it through the docs group (COMP-6). A look goes with
/// what the root does first: the backups that it found go to their question, and the library gets
/// the active agent session; then the library tells what changed (`seen_changed`).
pub(crate) fn library_news(app: &mut App, cmds: &mut Commands, news: crate::core::library::News) {
    if let crate::core::library::News::Seen(seen) = &news {
        before_look(app, cmds, seen);
    }
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::News(crate::core::docs::News::Library(news)));
}

/// What the root does with a look before the library takes it: the backups that it found go to
/// their question (WRITE-23), and the library gets the active agent session (SESSIONS-23).
fn before_look(app: &mut App, cmds: &mut Commands, seen: &crate::docs::disk::Seen) {
    crate::core::app::conflict::backups_seen(app, cmds, seen.backups.clone());
    crate::core::app::library::session(app, cmds, app.state.session);
}

/// What follows from what a look changed.
pub(crate) fn seen_changed(app: &mut App, cmds: &mut Commands, mut changed: crate::core::shared::Changed) {
    // The facts of this look can name paths that no look was asked about, such as the last
    // document of the session in a worktree that the model did not know: the screen follows
    // the session at the answer of one more look, which asks about them (FILES-51).
    // The same holds when the worktree of the session came with this look (FILES-38).
    let watched = |app: &mut App, cmds: &mut Commands| {
        let named = crate::core::app::branch::named_paths(app);
        crate::core::app::library::watch(app, cmds, named)
    };
    if (changed.follow || changed.worktree) && watched(app, cmds) {
        changed.follow = false;
        crate::core::app::library::follow_at_look(app, cmds);
        look_now(app, cmds);
        if std::mem::take(&mut changed.worktree) && app.state.tree {
            crate::core::app::info::scan_tree(app, cmds);
        }
    }
    // The file of the delta pane in git HEAD can be different now.
    if changed.git || changed.notes {
        crate::core::app::work::head_again(app, cmds);
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
    }
    if changed.worktree || changed.follow {
        // The checkout of the active agent session came or went, or the session is a
        // different one: its version of the open document shows, and the tree lists the
        // checkout and shows the open document (FILES-38, FILES-32, FILES-58).
        crate::core::app::version::follow_session(app, cmds);
        if changed.worktree && app.state.tree {
            crate::core::app::info::scan_tree(app, cmds);
        }
        crate::core::app::tree::follow_open_file(app, cmds);
    }
    if changed.follow {
        crate::core::app::new::start_has_disk(app, cmds);
    }
    if changed.absent && app.overlays.has(Overlay::Find) {
        // A recent file that is gone does not show (FIND-7).
        crate::core::app::find::run_again(app, cmds);
    }
    if changed.structure {
        crate::core::app::tree::load_structure(app, cmds);
    }
    if changed.notes {
        crate::core::app::read::large::touched(app, cmds);
        crate::core::app::library::reload_soon(app, cmds);
        crate::core::app::work::mark_tree(app, cmds);
    }
}

/// The steps that follow the state and the time, after a message (`wake::after`).
pub(crate) fn settle(app: &mut App, cmds: &mut Commands) {
    crate::core::app::tips::tips_msg(app, cmds, crate::core::tips::Msg::MusicWaits(super::tips::music_waits(app)));
    crate::core::app::version::peek_tick(app, cmds);
    if crate::core::app::tree::tree_stale(app, cmds) {
        crate::core::app::info::scan_tree(app, cmds);
        crate::core::app::work::mark_tree(app, cmds);
    }
    crate::core::app::work::sync_visit(app, cmds);
    crate::core::app::find::track_recent(app, cmds);
    crate::core::app::worktree::worktree_recap_tick(app, cmds);
    crate::core::app::work::names::api_tick(app, cmds);
    crate::core::app::work::recap_tick(app, cmds);
    crate::core::app::board::board_tick(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Tick(app.now.instant)));
    crate::core::app::attention::attention_tick(app, cmds);
    crate::core::app::chip_keys::tools::doc_msg(app, cmds, false);
    crate::core::app::wake::settle_times(app, cmds);
}

/// Open any file of the repo, in the version of the active agent session (FILES-42).
pub fn open_file(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    crate::core::app::steps::drop_step_read(app, cmds);
    if app.docs.writer().mode() == Mode::Write {
        save(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    }
    // A file that opens closes the theme picker; the theme that shows stays, not saved. It closes
    // first: the open asks for the wrap of the screen without it (DOC-14).
    crate::core::app::modes::picker_msg(app, cmds, crate::core::picker::Msg::Close);
    let path = crate::core::app::version::session_path(app, &path);
    crate::core::app::conflict::show(app, cmds, path.clone());
    // The current document again shows at its top now (`Out::Again`); another one when its open
    // answers (DOC-9).
    crate::core::app::library::open(app, cmds, path);
    crate::core::app::note_tabs::show_tab_of_open(app, cmds);
}
