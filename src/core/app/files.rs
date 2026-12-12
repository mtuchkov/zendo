//! Files: open, reload, write mode, save, and changes on disk.
use super::*;
use super::docs_calls::{files, look_number, writes};

/// Read the documents again: also after the agent may have written a note. The file of the
/// last save is no change: the editor keeps the empty lines at the end and the cursor (NOTE-3).
pub fn reload(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Reload));
}

/// The documents came from the disk. In write mode the editor takes a change of its file
/// from outside as one external operation of the loglet, merged with the text that is not
/// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
/// the text of the open document goes on. A file that a second zendo writes now keeps the text
/// that the library has, as a file whose write waits (S71-23).
pub(crate) fn notes_loaded(app: &mut App, cmds: &mut Commands, ticket: Ticket, notes: Vec<Note>, gone: &[PathBuf], busy: Vec<PathBuf>) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Loaded { ticket, notes, gone: gone.to_vec(), waiting: busy.clone(), busy }));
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
    if let Some(why) = app.docs.files().refused().filter(|_| !new) {
        let why = why.to_string();
        return crate::core::app::info::flash(app, why);
    }
    // Write mode is on the document that shows: a file that opens does not come (DOC-12).
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::DropOpen));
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
/// answers with that change, and `note_outside` merges it (UNDO-6, WRITE-10).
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
    let outs = app.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::SaveText));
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
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Write { path: path.clone(), body: body.clone(), at: app.now.local, new });
    // The editor's document is the open one, and a new note keeps its chat tool (TOOLS-5); a float's is not.
    if app.docs.writer().float().is_none() {
        crate::core::app::chip_keys::tools::first_save(app, cmds, new, &path);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Saved { path, body, at: app.now.local }));
    }
    crate::core::work::mark_edited(app, cmds);
}

/// Ask for the write of `body` to the document `path`. The list of the documents has the
/// text at once; the command holds what the file had before (WRITE-13).
pub(crate) fn write_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Write { path, body: body.into(), at: app.now.local, new: false });
}

/// A job of zendo gave the document `path` the text `body`: the model has it at once, and
/// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
pub(crate) fn change_doc(app: &mut App, cmds: &mut Commands, path: PathBuf, body: String) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::External { path: path.clone(), text: body.trim_end_matches('\n').to_string() }));
    write_doc(app, cmds, path, body);
}

/// The runtime wrote the document, or could not.
pub(crate) fn note_written(app: &mut App, cmds: &mut Commands, path: PathBuf, result: Result<crate::text::shared::Shared, String>) {
    match result {
        Ok(disk) => {
            // WRITE-31: a load that waited when the write was asked may have read the file before
            // it: it is old, and the documents are read again. A load asked later reads after the
            // write in the ordered lane (S75-4).
            if app.docs.load_from_before(&path, &disk) {
                reload(app, cmds);
            }
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
            let steps = writes(app, cmds, crate::core::app::WritesMsg::Written { path, disk });
            for out in steps {
                if let crate::core::app::WritesOut::Go(steps) = out {
                    steps.into_iter().for_each(|step| crate::core::app::undo::after_write(app, cmds, step));
                }
            }
        }
        Err(error) => {
            // WRITE-7, FAIL-1: a write that fails during the exit keeps zendo open, once for its
            // text (S76-3).
            let stop = app.quit && !app.docs.writes().stopped_for(&path);
            if stop {
                writes(app, cmds, crate::core::app::WritesMsg::ExitStopped(path.clone()));
            }
            writes(app, cmds, crate::core::app::WritesMsg::Failed(path.clone()));
            crate::core::app::info::flash(app, format!("not saved: {error}"));
            // WRITE-3: the text stays in the editor, marked as not saved.
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::NotWritten(path)));
            if stop {
                app.quit = false;
                crate::core::app::info::flash(app, format!("not saved: {error} · zendo stays open: copy the text, or quit again to leave without it"));
            }
        }
    }
}

/// The file changed outside zendo since the model knew it: the change is merged into the
/// last text that the model asked to write, and that text is written over the file as it is
/// now. In write mode the editor takes the change as one external operation of its loglet,
/// with the text that is not saved yet moved over it (UNDO-6, UNDO-13, WRITE-12).
pub(crate) fn note_outside(app: &mut App, cmds: &mut Commands, path: PathBuf, disk: String) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Outside { path, disk, at: app.now.local });
}

pub fn finish_write(app: &mut App, cmds: &mut Commands) {
    save(app, cmds);
    crate::core::work::ask_for_meta(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
    // The read cursor on the char of the write cursor, at the same height on the screen.
    crate::core::app::cursor_map::cursor_to_read(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::KeepScreenRow));
}

/// Ask for a look at the disk now: an event of the user needs the facts of this moment. The
/// changes made outside zendo (Claude Code, git pull, another editor) come by themselves: the
/// disk is a subscription (`sub::subscriptions`).
pub(crate) fn look_now(app: &mut App, cmds: &mut Commands) {
    let number = look_number(app, cmds);
    // The look asks about each path that the screen names now.
    let named = crate::core::app::branch::named_paths(app);
    files(app, cmds, crate::core::app::FilesMsg::Watch(named));
    let look = crate::docs::disk::Look { number, ..look(app, crate::core::app::branch::branch_paths(app)) };
    cmds.push(Cmd::LookAtDisk(look));
}

pub(crate) fn look(app: &App, branches: Vec<PathBuf>) -> crate::docs::disk::Look {
    let (notes, open) = app.docs.files().look_at();
    crate::docs::disk::Look { root: app.cfg.root.clone(), notes, open, branches, sessions: SESSIONS, exist: crate::core::app::branch::named_paths(app), stamp: crate::core::app::note_tabs::colors::rule_files(app), number: app.docs.files().last_look() }
}

/// A path came on the screen that no look has told about, or whose branch none has told:
/// ask for it. The look has a number of its own, which the source of the disk takes too: the
/// next look of the source is new to it, so a change after this look still comes (SUB-3).
pub(crate) fn look_for_new_paths(app: &mut App, cmds: &mut Commands) {
    let wanted = crate::core::app::branch::branch_paths(app);
    let unknown = files(app, cmds, crate::core::app::FilesMsg::Branches(wanted)).into_iter().find_map(|e| if let Effect::Unknown(paths) = e { Some(paths) } else { None }).unwrap_or_default();
    let named = crate::core::app::branch::named_paths(app);
    let new = files(app, cmds, crate::core::app::FilesMsg::Watch(named)).iter().any(|e| matches!(e, Effect::Watched));
    if new || !unknown.is_empty() {
        let number = look_number(app, cmds);
        let look = crate::docs::disk::Look { number, ..look(app, unknown) };
        cmds.push(Cmd::LookAtDisk(look));
    }
}

/// What a look at the disk found, and what follows from a change.
pub(crate) fn disk_seen(app: &mut App, cmds: &mut Commands, seen: crate::docs::disk::Seen) {
    let session = app.state.session;
    crate::core::app::conflict::backups_seen(app, cmds, seen.backups.clone());
    let seen = files(app, cmds, crate::core::app::FilesMsg::Seen { seen: Box::new(seen), session }).into_iter().find_map(|e| if let Effect::Seen(c) = e { Some(c) } else { None });
    let mut changed = seen.expect("the library tells what each look changed");
    // The facts of this look can name paths that no look was asked about, such as the last
    // document of the session in a worktree that the model did not know: the screen follows
    // the session at the answer of one more look, which asks about them (FILES-51).
    // The same holds when the worktree of the session came with this look (FILES-38).
    let watched = |app: &mut App, cmds: &mut Commands| {
        let named = crate::core::app::branch::named_paths(app);
        files(app, cmds, crate::core::app::FilesMsg::Watch(named)).iter().any(|e| matches!(e, Effect::Watched))
    };
    if (changed.follow || changed.worktree) && watched(app, cmds) {
        changed.follow = false;
        super::tree::tree(app, cmds, crate::core::app::TreeMsg::FollowAtLook);
        look_now(app, cmds);
        if std::mem::take(&mut changed.worktree) && app.state.tree {
            crate::core::app::info::scan_tree(app, cmds);
        }
    }
    // The file of the delta pane in git HEAD can be different now.
    if changed.git || changed.notes {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::HeadAgain));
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
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(crate::core::app::FindMsg::Run));
    }
    if changed.structure {
        crate::core::app::tree::load_structure(app, cmds);
    }
    if changed.notes {
        crate::core::app::read::large::touched(app, cmds);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::ReloadSoon));
        crate::core::work::mark_tree(app, cmds);
    }
}

/// `project-structure.toml` as the runtime read it: the tree view follows it, and the next
/// tick fills the tree again.
pub(crate) fn structure_loaded(app: &mut App, cmds: &mut Commands, now: crate::docs::disk::StructureNow) {
    let (saved, all) = (app.state.tree_view.clone(), app.state.tree_all);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Structure { now: Box::new(now), saved, all }));
    super::tree::tree(app, cmds, crate::core::app::TreeMsg::ScanAgain);
}

/// The steps that follow the state and the time, after a message (`wake::after`).
pub(crate) fn settle(app: &mut App, cmds: &mut Commands) {
    crate::core::app::tips::tips_msg(app, cmds, crate::core::tips::Msg::MusicWaits(super::tips::music_waits(app)));
    crate::core::app::version::peek_tick(app, cmds);
    if app.state.tree && app.docs.files().tree_stale() {
        crate::core::app::info::scan_tree(app, cmds);
        crate::core::work::mark_tree(app, cmds);
    }
    crate::core::work::sync_visit(app, cmds);
    crate::core::app::find::track_recent(app, cmds);
    crate::core::app::worktree::worktree_recap_tick(app, cmds);
    crate::core::work::names::api_tick(app, cmds);
    crate::core::work::recap_tick(app, cmds);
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
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Open { path, at: app.now.instant }));
    // The current document again shows at its top now; another one when its open answers (DOC-9).
    if app.docs.files().opening().is_none() {
        crate::core::app::files_open::after_open(app, cmds);
    }
    crate::core::app::note_tabs::show_tab_of_open(app, cmds);
}
