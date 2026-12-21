//! The app side of the file actions: what an out-message of the library changes in the chat, the
//! sessions, the tree and the focus (ADR 0008).
use super::{App, Cmd, Commands, FileOp, Focus, KeyEvent, Own, Path, PathBuf, Refusal, SafeCmd};
use crate::core::{agent, docs, editor, logs, titles, transcript, writes};
use crate::core::app::{Task, cmd, events, field_keys, files, files_open, find, info, library, library_said, new, version, work};
use crate::core::app::chip_keys::tools;
use crate::core::app::cmd::own_text::OwnText;
use crate::core::docs::FieldAt;
use crate::keys::QuestionAct;

/// A message of the docs group: the root does what the group cannot do alone (COMP-3).
pub fn docs_msg(app: &mut App, cmds: &mut Commands, msg: docs::Msg) {
    for out in app.docs.update(msg, app.now) {
        docs_said(app, cmds, out);
    }
}

/// What the docs group tells the root: the root does what the group cannot do alone (COMP-3).
pub(crate) fn docs_said(app: &mut App, cmds: &mut Commands, out: docs::Out) {
    match out {
        docs::Out::Library(out) => library_said::library_said(app, cmds, out),
        docs::Out::Editor(editor::Out::Copy(text)) => cmds.copy(text),
        docs::Out::Editor(editor::Out::Save) => files::save(app, cmds),
        docs::Out::Editor(editor::Out::WriteNew) => files::start_write(app, cmds, true),
        // The keys of write mode see the edits themselves, and do an action that no shared edit
        // took (`write.rs`, `undo.rs`, `date_keys.rs`).
        docs::Out::Editor(editor::Out::Edited | editor::Out::Unused) => {}
        // The docs group keeps the history itself (`Docs::keep_log`), and the save reads its text
        // where it asks for it (`files::save`).
        docs::Out::Editor(editor::Out::History { .. } | editor::Out::ResumeLog { .. } | editor::Out::SaveText(_)) => {}
        // A move by words counts as work where the read keys move (`read::move_word`), and a click
        // keeps the cursor out of an annotation where the click is (`read::click_annotation`). The
        // message of the annotation has no taker yet: no source of annotations runs (DOC-23, #319).
        docs::Out::Editor(editor::Out::Steps(_) | editor::Out::OnAnnotation { .. }) => {}
        docs::Out::Find(out) => super::find::find_said(app, cmds, out),
        docs::Out::Tree(out) => super::tree::told(app, cmds, out),
        docs::Out::Work(out) => work::work_said(app, cmds, out),
        docs::Out::Logs => cmds.push(Cmd::Write { file: Own::Logs, text: OwnText::Logs(Box::new(app.docs.logs().view())) }),
        // The answers of the runtime to the writes go to `files::writes_news`, which reads what
        // the writes tell; a step that waits for a write reads it in `undo::when_written`; the
        // callers of the fields read what a key did (`field_key`).
        docs::Out::Writes(_) | docs::Out::Typed(_) => {}
        // The sender of a message of the tabs that opens, closes or shows a tab reads what they
        // tell (`note_tabs::tabs_msg`); a question of the colors that is not new and an answer
        // of the colors change no tab, and the tabs tell `Same` (`colors::whose_said`).
        docs::Out::Tabs(_) => {}
        docs::Out::BackupFailed(path) => super::conflict::backup_failed(app, &path),
        docs::Out::TabsCancel { session, ticket } => cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::TabsWhose(session), ticket))),
        docs::Out::Write(write) => cmds.push(Cmd::Docs(write)),
        docs::Out::Cmd(cmd) => cmds.files.push(cmd),
        docs::Out::Cancel { task, ticket } => cmds.files.push(Cmd::Safe(SafeCmd::Cancel(task, ticket))),
        // What the large documents tell through the group: words for the status line, and the
        // place of an open that a scan counted, whose words that the file has no such line go
        // (A6W-120); `Stays` is read by the sender of the message (`write_large::quit`, `answer`).
        docs::Out::Flash(words) => info::flash(app, words),
        docs::Out::Reached(line) => files_open::unsay_no_line(app, line),
        docs::Out::Stays => {}
        // The commands of the editor go with the commands of the root, in the order of the step,
        // as the root sent them before the docs group (BUDGET-1, DOC-23); the group lifts each
        // (`docs::editor_said`), and one that comes unlifted goes the same way.
        docs::Out::Do(docs::Cmd::Editor(cmd)) | docs::Out::Editor(editor::Out::Do(cmd)) => cmds.push(Cmd::docs(cmd)),
        // The commands of the find panel go with the commands of the root, in the order of the
        // step, as the root sent them before the docs group (ADR 0017, FIND-3).
        docs::Out::Do(cmd @ docs::Cmd::Find(_)) => cmds.push(Cmd::Docs(cmd)),
        // The read of the structure and the commands of the library that the root sent before the
        // docs group go with the commands of the root, in the order of the step; a scan, a load, an
        // open and a hash of a note go after them (ADR 0008, ADR 0009).
        docs::Out::Do(cmd) if cmd.with_root() => cmds.push(Cmd::Docs(cmd)),
        docs::Out::Do(cmd) => cmds.files.push(Cmd::Docs(cmd)),
    }
}

/// The keys while a question about a file is open.
pub(crate) fn key_file_prompt(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // The name or the folder takes the keys of `[textbox]`; the files do the typing (TEXT-1).
    if field_keys::field_action(app, cmds, &k, FieldAt::Prompt).is_some() {
        return;
    }
    let act = app.keys.get::<QuestionAct>(&k);
    library::prompt_key(app, cmds, k, act);
}

/// The best folder for the last part of a typed path: `docs/zen` → `docs/zendo/`.
pub fn complete_folder(app: &App, text: &str) -> Option<String> {
    app.docs.complete_folder(text)
}

/// The runtime gave a new note the file `at`: a file with the name `asked` was there, of a
/// worktree or of another program. The document, its writes that wait, its undo history and
/// its keys follow the file (NOTE-35).
pub(crate) fn note_placed(app: &mut App, cmds: &mut Commands, asked: &Path, at: &Path) {
    docs_msg(app, cmds, docs::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf(), follow: docs::Follow::Now });
    keys_moved(app, cmds, asked, at);
    events::agent_msg(app, cmds, agent::Msg::Titles(titles::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf() }));
    cmds.push(Cmd::Safe(SafeCmd::NoteFollowed { asked: asked.to_path_buf() }));
    info::flash(app, format!("saved as {}: a file with the first name is there", info::rel(app, at)));
}

/// Move a file, and its thread and session with it. The model has the new path at once; the
/// runtime moves the file after the writes of the old path that wait.
pub(crate) fn move_file(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    if super::conflict::holds_op(app, cmds, &FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }) {
        return;
    }
    // The editors and the writes follow when the move is done (`Out::Followed`, S76-26). A
    // write asked before the move runs on the old file, and its answer comes under the old name.
    // A write asked after `move_file` runs on the new file after the move: its answer comes under
    // the new name, when the writes moved, and the end of its request under the name that it was
    // asked under. A save meanwhile takes its base under the new name (S76-27).
    // A move from a name that a waiting move goes to waits for that answer (S76-35).
    let waits = app.docs.moves_into(old);
    docs_msg(app, cmds, docs::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf(), follow: docs::Follow::Asked });
    keys_moved(app, cmds, old, target);
    if !waits {
        cmds.push(Cmd::File(FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }));
    }
    // A load of the notes that runs now has the file under its old name: one more load,
    // after the move, makes its answer old (TICKET-1).
    library::reload(app, cmds);
}

/// The runtime did a file operation, or refused it.
pub(crate) fn file_done(app: &mut App, cmds: &mut Commands, op: FileOp, result: Result<Option<String>, Refusal>) {
    // A move of a folder answered before this move took its names there (B4B-190).
    let op = app.docs.as_now(op);
    // A move of the tree ends at its answer, done or refused (B4B-222).
    if let FileOp::Move { old, target, done: Some(_) } = &op {
        docs_msg(app, cmds, docs::Msg::TreeMove { old: old.clone(), target: target.clone(), asked: false });
    }
    let moved = matches!(op, FileOp::Move { .. }) && result.is_ok();
    library::done(app, cmds, op, result);
    // FILES-87: the state keeps the moves of zendo for the next run.
    if moved {
        let text = |p: &PathBuf| p.display().to_string();
        app.state.moves = super::tree::moves(app, cmds).iter().map(|(old, new)| (text(old), text(new))).collect();
        cmd::save_state(app, cmds);
    }
}

/// The documents of the newest load came. Each editor that writes a document takes its change:
/// the float, and the note pane behind it (WRITE-12). What waited for the text of the open
/// document goes on.
pub(crate) fn notes_came(app: &mut App, cmds: &mut Commands) {
    // The editors took the changes in the docs group (`Docs::loaded`).
    files_open::place_when_open(app, cmds);
    new::start_has_notes(app, cmds);
}

/// The thread, the session and the history of a deleted file go with it: its name is free
/// for a new note (NOTE-35).
pub(crate) fn file_deleted(app: &mut App, cmds: &mut Commands, key: String) {
    // A text whose write failed goes with its document (S76-16).
    let path = app.cfg.root.join(&key);
    docs_msg(app, cmds, docs::Msg::Writes(writes::Msg::Deleted(path)));
    app.state.forget_note(&key);
    app.state.files.remove(&key);
    app.state.recent.retain(|opened| opened.path != key);
    docs_msg(app, cmds, docs::Msg::Logs(logs::Msg::Remove(key.clone())));
    cmd::save_state(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::Transcript(transcript::Msg::Remove(key.clone())));
    info::scan_tree(app, cmds);
    info::flash(app, format!("deleted {key}"));
}

/// A new file opens to write.
pub(crate) fn file_made(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    info::scan_tree(app, cmds);
    let rel = path.strip_prefix(&app.cfg.root).unwrap_or(&path).to_path_buf();
    super::tree::reveal(app, cmds, rel.clone());
    files::open_file(app, cmds, path);
    app.focus = Focus::Note;
    // The new file shows when its open answers; write mode starts on it then, or now when it shows
    // already (`Out::WriteNow`, DOC-12).
    library::write_when_open(app, cmds);
}

/// A renamed or moved file shows in the tree and the notes list under its new name.
pub(crate) fn file_moved(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path, done: &str) {
    keys_moved(app, cmds, old, target);
    // The editors, the writes and the visit followed the file in the docs group (`Docs::update`).
    events::agent_msg(app, cmds, agent::Msg::Titles(titles::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf() }));
    cmds.push(Cmd::Safe(SafeCmd::NoteFollowed { asked: old.to_path_buf() }));
    info::scan_tree(app, cmds);
    // Show the file under its new name, also when a name filter found it.
    super::tree::close_filter(app, cmds);
    let new_rel = target.strip_prefix(&app.cfg.root).unwrap_or(target).to_path_buf();
    super::tree::reveal(app, cmds, new_rel.clone());
    // A question about a path in it follows it (B4B-281).
    let old_rel = old.strip_prefix(&app.cfg.root).unwrap_or(old).to_path_buf();
    library::prompt_moved(app, cmds, old_rel, new_rel.clone());
    info::flash(app, format!("{done} to {}", info::rel(app, target)));
}

/// The session, the place in the recent files, the last document of the agent sessions and the
/// thread of a file follow its new path.
fn keys_moved(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    let (ok, nk) = (info::rel(app, old), info::rel(app, target));
    if app.state.move_note(&ok, &nk) {
        cmd::save_state(app, cmds);
    }
    version::rename_session_docs(app, old, target);
    tools::moved(app, cmds, old, target);
    find::rename_recent(app, cmds, &ok, &nk);
    // The undo history and the facts of the file follow it: the old name is free.
    if let Some(facts) = app.state.files.remove(&ok) {
        app.state.files.insert(nk.clone(), facts);
        cmd::save_state(app, cmds);
    }
    docs_msg(app, cmds, docs::Msg::Logs(logs::Msg::Rename { old: ok.clone(), new: nk.clone() }));
    events::agent_msg(app, cmds, agent::Msg::Transcript(transcript::Msg::Rename { old: ok, new: nk }));
}

/// A file operation that the runtime did not do shows why (FAIL-1). A move that the model
/// made by itself goes back to the old path.
pub(crate) fn file_refused(app: &mut App, cmds: &mut Commands, op: FileOp, refusal: Refusal) {
    // A backup of the file that waits refused it: its question comes back (S73-8).
    if let FileOp::Delete { path } | FileOp::Move { old: path, .. } | FileOp::Make { path, .. } = &op {
        super::conflict::show(app, cmds, path.clone());
    }
    // The name that a move takes can have a backup with no file too (S73-12).
    if let FileOp::Move { target, .. } = &op {
        super::conflict::show(app, cmds, target.clone());
    }
    let why = match refusal {
        Refusal::Exists => return undo_move(app, cmds, &op, "a file with that name exists".to_string()),
        Refusal::Failed(error) => error,
        // The core asks the backups to look at the two files, so that the question shows
        // (WRITE-26, WRITE-23).
        Refusal::Waits { path, why } => {
            super::conflict::look(app, cmds, path);
            why
        }
    };
    let text = match &op {
        FileOp::Delete { .. } => format!("delete failed: {why}"),
        FileOp::Move { done, .. } => format!("{} failed: {why}", done.unwrap_or("rename")),
        FileOp::Make { .. } => format!("could not make the file: {why}"),
        FileOp::MakeFolder { .. } => format!("could not make the folder: {why}"),
    };
    undo_move(app, cmds, &op, text);
}

fn undo_move(app: &mut App, cmds: &mut Commands, op: &FileOp, text: String) {
    // During a quit no screen shows the flash: the words after the exit name the refusal (FAIL-6,
    // B4B-90, B4B-95).
    if let (FileOp::Move { old, target, .. }, true) = (op, app.quit) {
        docs_msg(app, cmds, docs::Msg::MoveRefused(format!("the move of {} to {} was refused: {text}", old.display(), target.display())));
    }
    if let FileOp::Move { old, target, done: None } = op {
        // The moves that waited for this one go back with it, the last first, so the model ends
        // at the name of the file (S76-34).
        let held = app.docs.held_after(target);
        held.iter().rev().chain([(old.clone(), target.clone())].iter()).for_each(|(from, to)| take_back(app, cmds, from, to));
    }
    info::flash(app, text);
}

/// The model takes back the move of `old` to `target` that the core asked for. `move_file` moved
/// neither the editors nor the writes: they keep the old name already.
fn take_back(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    docs_msg(app, cmds, docs::Msg::Moved { old: target.to_path_buf(), new: old.to_path_buf(), follow: docs::Follow::Back });
    keys_moved(app, cmds, target, old);
    events::agent_msg(app, cmds, agent::Msg::Titles(titles::Msg::Moved { old: target.to_path_buf(), new: old.to_path_buf() }));
}

/// Why the operation of the open question waits, while the move that it waits for still waits
/// (B4B-261, B4B-281).
pub(crate) fn prompt_waits(app: &App) -> Option<String> {
    let path = app.docs.prompt_waits()?;
    let waits = app.docs.moves_under(path) || app.docs.tree_moves_under(path).is_some();
    waits.then(|| format!("waits for {}", path.strip_prefix(&app.cfg.root).unwrap_or(path).display()))
}

/// A file operation that the library asks for goes to the runtime, unless a waiting move or a
/// conflict holds it.
pub(crate) fn file_op(app: &mut App, cmds: &mut Commands, op: FileOp) {
    if let Some(path) = waits_for_a_move(app, &op) {
        info::flash(app, format!("the move of {} waits: try again in a moment", info::rel(app, &path)));
        // The question opens again with the typed name, and its line says why (B4B-245, B4B-261).
        library::ask_again(app, cmds, path);
    } else if !super::conflict::holds_op(app, cmds, &op) {
        // The core follows a move of the tree at its answer: until then a file operation of the
        // tree on its names waits (B4B-221, B4B-222).
        if let FileOp::Move { old, target, done: Some(_) } = &op {
            docs_msg(app, cmds, docs::Msg::TreeMove { old: old.clone(), target: target.clone(), asked: true });
        }
        cmds.push(Cmd::File(op));
    }
}

/// The name of a waiting move, or the folder of one, that `op` would reach before the move: the
/// file of that name is not there yet (S76-36), and a file or a folder that took the name first,
/// or a folder that moved or went, would make the move fail (S76-37, S76-40). Else the old name
/// of a waiting move of the tree that `op` would reach: the core has the names from before it
/// (B4B-221, B4B-222).
fn waits_for_a_move(app: &App, op: &FileOp) -> Option<PathBuf> {
    let names = match op {
        FileOp::Delete { path } | FileOp::Make { path, .. } | FileOp::MakeFolder { path } => vec![path],
        FileOp::Move { old, target, .. } => vec![old, target],
    };
    let core = names.iter().find(|path| app.docs.moves_under(path)).map(|path| (*path).clone());
    core.or_else(|| names.into_iter().find_map(|path| app.docs.tree_moves_under(path)))
}

#[cfg(test)]
#[path = "files_apply_tests.rs"]
mod tests;
