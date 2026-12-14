//! The app side of the file actions: what an `Effect` of the files changes in the chat, the
//! sessions, the tree and the focus (ADR 0008).
use super::*;

/// A message of the docs group: the root does what the group cannot do alone (COMP-3).
pub fn docs_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::docs::Msg) {
    for out in app.docs.update(msg, app.now) {
        docs_said(app, cmds, out);
    }
}

/// What the docs group tells the root: the root does what the group cannot do alone (COMP-3).
pub(crate) fn docs_said(app: &mut App, cmds: &mut Commands, out: crate::core::docs::Out) {
    match out {
        crate::core::docs::Out::Files(effect) => files_said(app, cmds, effect),
        crate::core::docs::Out::Editor(crate::core::editor::Out::Copy(text)) => cmds.copy(text),
        // The keys of write mode see the edits themselves, and do an action that no shared edit
        // took (`write.rs`, `undo.rs`, `date_keys.rs`).
        crate::core::docs::Out::Editor(crate::core::editor::Out::Edited | crate::core::editor::Out::Unused) => {}
        // The docs group keeps the history itself (`Docs::keep_log`), and the save reads its text
        // where it asks for it (`files::save`).
        crate::core::docs::Out::Editor(crate::core::editor::Out::History { .. } | crate::core::editor::Out::SaveText(_)) => {}
        // A move by words counts as work where the read keys move (`read::move_word`), and a click
        // keeps the cursor out of an annotation where the click is (`read::click_annotation`).
        crate::core::docs::Out::Editor(crate::core::editor::Out::Steps(_) | crate::core::editor::Out::OnAnnotation) => {}
        crate::core::docs::Out::Find(out) => super::find::find_said(app, cmds, out),
        crate::core::docs::Out::Tree(out) => super::tree::told(app, cmds, out),
        crate::core::docs::Out::Work(out) => crate::core::app::work::work_said(app, cmds, out),
        crate::core::docs::Out::Logs => cmds.push(Cmd::Write { file: Own::Logs, text: crate::core::app::cmd::own_text::OwnText::Logs(Box::new(app.docs.logs().view())) }),
        // The answers of the runtime to the writes go to `files::writes_news`, which reads what
        // the writes tell; a step that waits for a write reads it in `undo::when_written`; the
        // callers of the fields read what a key did (`field_key`).
        crate::core::docs::Out::Writes(_) | crate::core::docs::Out::Typed(_) => {}
        // The sender of a message of the tabs that opens, closes or shows a tab reads what they
        // tell (`note_tabs::tabs_msg`); a question of the colors that is not new and an answer
        // of the colors change no tab, and the tabs tell `Same` (`colors::whose_said`).
        crate::core::docs::Out::Tabs(_) => {}
        crate::core::docs::Out::TabsCancel { session, ticket } => cmds.push(Cmd::Cancel(crate::core::app::Task::TabsWhose(session), ticket)),
        crate::core::docs::Out::Write(write) => cmds.push(Cmd::Docs(write)),
        crate::core::docs::Out::Cmd(cmd) => cmds.files.push(cmd),
        crate::core::docs::Out::Large(out) => crate::core::app::write_large::told(app, cmds, out),
        // The commands of the editor go with the commands of the root, in the order of the step,
        // as the root sent them before the docs group (BUDGET-1, DOC-23); the group lifts each
        // (`docs::editor_said`), and one that comes unlifted goes the same way.
        crate::core::docs::Out::Do(crate::core::docs::Cmd::Editor(cmd)) | crate::core::docs::Out::Editor(crate::core::editor::Out::Do(cmd)) => cmds.push(Cmd::Docs(crate::core::docs::Cmd::Editor(cmd))),
        // The commands of the find panel go with the commands of the root, in the order of the
        // step, as the root sent them before the docs group (ADR 0017, FIND-3).
        crate::core::docs::Out::Do(cmd @ crate::core::docs::Cmd::Find(_)) => cmds.push(Cmd::Docs(cmd)),
        // The read of the structure goes with the commands of the root, in the order of the step,
        // as the root sent it before the docs group; a scan goes after them (ADR 0009).
        crate::core::docs::Out::Do(cmd) if cmd.structure_read() => cmds.push(Cmd::Docs(cmd)),
        crate::core::docs::Out::Do(cmd) => cmds.files.push(Cmd::Docs(cmd)),
        crate::core::docs::Out::Explain { ticket, prompt } => crate::core::app::conflict::ask_light(app, cmds, ticket, prompt),
    }
}

/// The keys while a question about a file is open.
pub(crate) fn key_file_prompt(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // The name or the folder takes the keys of `[textbox]`; the files do the typing (TEXT-1).
    if crate::core::app::field_keys::field_action(app, cmds, &k, crate::core::docs::FieldAt::Prompt).is_some() {
        return;
    }
    let act = app.keys.get::<crate::keys::QuestionAct>(&k);
    let root = app.cfg.root.clone();
    docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Prompt { key: k, act, root }));
}

/// The best folder for the last part of a typed path: `docs/zen` → `docs/zendo/`.
pub fn complete_folder(app: &App, text: &str) -> Option<String> {
    app.docs.complete_folder(text)
}

/// The runtime gave a new note the file `at`: a file with the name `asked` was there, of a
/// worktree or of another program. The document, its writes that wait, its undo history and
/// its keys follow the file (NOTE-35).
pub(crate) fn note_placed(app: &mut App, cmds: &mut Commands, asked: &Path, at: &Path) {
    docs_msg(app, cmds, crate::core::docs::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf(), follow: crate::core::docs::Follow::Now });
    keys_moved(app, cmds, asked, at);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf() }));
    cmds.push(Cmd::NoteFollowed { asked: asked.to_path_buf() });
    crate::core::app::info::flash(app, format!("saved as {}: a file with the first name is there", crate::core::app::info::rel(app, at)));
}

/// Move a file, and its thread and session with it. The model has the new path at once; the
/// runtime moves the file after the writes of the old path that wait.
pub(crate) fn move_file(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    if super::conflict::holds_op(app, cmds, &FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }) {
        return;
    }
    // The editors and the writes follow when the move is done (`Effect::Followed`, S76-26). A
    // write asked before the move runs on the old file, and its answer comes under the old name.
    // A write asked after `move_file` runs on the new file after the move: its answer comes under
    // the new name, when the writes moved, and the end of its request under the name that it was
    // asked under. A save meanwhile takes its base under the new name (S76-27).
    // A move from a name that a waiting move goes to waits for that answer (S76-35).
    let waits = app.docs.moves_into(old);
    docs_msg(app, cmds, crate::core::docs::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf(), follow: crate::core::docs::Follow::Asked });
    keys_moved(app, cmds, old, target);
    if !waits {
        cmds.push(Cmd::File(FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }));
    }
    // A load of the notes that runs now has the file under its old name: one more load,
    // after the move, makes its answer old (TICKET-1).
    docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Reload));
}

/// The runtime did a file operation, or refused it.
pub(crate) fn file_done(app: &mut App, cmds: &mut Commands, op: FileOp, result: Result<Option<String>, Refusal>) {
    let at = app.now.local;
    // A move of a folder answered before this move took its names there (B4B-190).
    let op = app.docs.as_now(op);
    // A move of the tree ends at its answer, done or refused (B4B-222).
    if let FileOp::Move { old, target, done: Some(_) } = &op {
        docs_msg(app, cmds, crate::core::docs::Msg::TreeMove { old: old.clone(), target: target.clone(), asked: false });
    }
    let moved = matches!(op, FileOp::Move { .. }) && result.is_ok();
    docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Done { op, result, at }));
    // FILES-87: the state keeps the moves of zendo for the next run.
    if moved {
        let text = |p: &PathBuf| p.display().to_string();
        app.state.moves = super::tree::moves(app, cmds).iter().map(|(old, new)| (text(old), text(new))).collect();
        crate::core::app::cmd::save_state(app, cmds);
    }
}

/// The documents of the newest load came. Each editor that writes a document takes its change:
/// the float, and the note pane behind it (WRITE-12). What waited for the text of the open
/// document goes on.
fn notes_came(app: &mut App, cmds: &mut Commands) {
    // The editors took the changes in the docs group (`Docs::loaded`).
    crate::core::app::files_open::place_when_open(app, cmds);
    crate::core::app::new::start_has_notes(app, cmds);
}

/// The thread, the session and the history of a deleted file go with it: its name is free
/// for a new note (NOTE-35).
fn file_deleted(app: &mut App, cmds: &mut Commands, key: String) {
    // A text whose write failed goes with its document (S76-16).
    let path = app.cfg.root.join(&key);
    docs_msg(app, cmds, crate::core::docs::Msg::Writes(crate::core::writes::Msg::Deleted(path)));
    app.state.forget_note(&key);
    app.state.files.remove(&key);
    app.state.recent.retain(|opened| opened.path != key);
    docs_msg(app, cmds, crate::core::docs::Msg::Logs(crate::core::logs::Msg::Remove(key.clone())));
    crate::core::app::cmd::save_state(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Remove(key.clone())));
    crate::core::app::info::scan_tree(app, cmds);
    crate::core::app::info::flash(app, format!("deleted {key}"));
}

/// A new file opens to write.
fn file_made(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    crate::core::app::info::scan_tree(app, cmds);
    let rel = path.strip_prefix(&app.cfg.root).unwrap_or(&path).to_path_buf();
    super::tree::reveal(app, cmds, rel.clone());
    crate::core::app::files::open_file(app, cmds, path);
    app.focus = Focus::Note;
    // The new file shows when its open answers; write mode starts on it then (DOC-12).
    if app.docs.library_view().opening.is_some() {
        return docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::WriteWhenOpen));
    }
    crate::core::app::files::start_write(app, cmds, false);
}

/// A renamed or moved file shows in the tree and the notes list under its new name.
fn file_moved(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path, done: &str) {
    keys_moved(app, cmds, old, target);
    // The editors, the writes and the visit followed the file in the docs group (`Docs::update`).
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf() }));
    cmds.push(Cmd::NoteFollowed { asked: old.to_path_buf() });
    crate::core::app::info::scan_tree(app, cmds);
    // Show the file under its new name, also when a name filter found it.
    super::tree::close_filter(app, cmds);
    let new_rel = target.strip_prefix(&app.cfg.root).unwrap_or(target).to_path_buf();
    super::tree::reveal(app, cmds, new_rel.clone());
    // A question about a path in it follows it (B4B-281).
    let old_rel = old.strip_prefix(&app.cfg.root).unwrap_or(old).to_path_buf();
    docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::PromptMoved { old: old_rel, new: new_rel.clone() }));
    crate::core::app::info::flash(app, format!("{done} to {}", crate::core::app::info::rel(app, target)));
}

/// The session, the place in the recent files, the last document of the agent sessions and the
/// thread of a file follow its new path.
fn keys_moved(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    let (ok, nk) = (crate::core::app::info::rel(app, old), crate::core::app::info::rel(app, target));
    if app.state.move_note(&ok, &nk) {
        crate::core::app::cmd::save_state(app, cmds);
    }
    crate::core::app::version::rename_session_docs(app, old, target);
    crate::core::app::chip_keys::tools::moved(app, cmds, old, target);
    crate::core::app::find::rename_recent(app, cmds, &ok, &nk);
    // The undo history and the facts of the file follow it: the old name is free.
    if let Some(facts) = app.state.files.remove(&ok) {
        app.state.files.insert(nk.clone(), facts);
        crate::core::app::cmd::save_state(app, cmds);
    }
    docs_msg(app, cmds, crate::core::docs::Msg::Logs(crate::core::logs::Msg::Rename { old: ok.clone(), new: nk.clone() }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Rename { old: ok, new: nk }));
}

/// A file operation that the runtime did not do shows why (FAIL-1). A move that the model
/// made by itself goes back to the old path.
fn file_refused(app: &mut App, cmds: &mut Commands, op: FileOp, refusal: Refusal) {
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
        docs_msg(app, cmds, crate::core::docs::Msg::MoveRefused(format!("the move of {} to {} was refused: {text}", old.display(), target.display())));
    }
    if let FileOp::Move { old, target, done: None } = op {
        // The moves that waited for this one go back with it, the last first, so the model ends
        // at the name of the file (S76-34).
        let held = app.docs.held_after(target);
        held.iter().rev().chain([(old.clone(), target.clone())].iter()).for_each(|(from, to)| take_back(app, cmds, from, to));
    }
    crate::core::app::info::flash(app, text);
}

/// The model takes back the move of `old` to `target` that the core asked for. `move_file` moved
/// neither the editors nor the writes: they keep the old name already.
fn take_back(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    docs_msg(app, cmds, crate::core::docs::Msg::Moved { old: target.to_path_buf(), new: old.to_path_buf(), follow: crate::core::docs::Follow::Back });
    keys_moved(app, cmds, target, old);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: target.to_path_buf(), new: old.to_path_buf() }));
}

/// Why the operation of the open question waits, while the move that it waits for still waits
/// (B4B-261, B4B-281).
pub(crate) fn prompt_waits(app: &App) -> Option<String> {
    let path = app.docs.library_view().prompt_waits?;
    let waits = app.docs.moves_under(path) || app.docs.tree_moves_under(path).is_some();
    waits.then(|| format!("waits for {}", path.strip_prefix(&app.cfg.root).unwrap_or(path).display()))
}

/// A file operation that the library asks for goes to the runtime, unless a waiting move or a
/// conflict holds it.
fn file_op(app: &mut App, cmds: &mut Commands, op: FileOp) {
    if let Some(path) = waits_for_a_move(app, &op) {
        crate::core::app::info::flash(app, format!("the move of {} waits: try again in a moment", crate::core::app::info::rel(app, &path)));
        // The question opens again with the typed name, and its line says why (B4B-245, B4B-261).
        docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::AskAgain(path)));
    } else if !super::conflict::holds_op(app, cmds, &op) {
        // The core follows a move of the tree at its answer: until then a file operation of the
        // tree on its names waits (B4B-221, B4B-222).
        if let FileOp::Move { old, target, done: Some(_) } = &op {
            docs_msg(app, cmds, crate::core::docs::Msg::TreeMove { old: old.clone(), target: target.clone(), asked: true });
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

/// What the library asks the root for (ADR 0008): a flash, a file op, and what a file that went,
/// moved or came changes in the chat, the sessions, the tree and the focus.
pub(crate) fn files_said(app: &mut App, cmds: &mut Commands, effect: Effect) {
    match effect {
        Effect::Flash(text) => crate::core::app::info::flash(app, text),
        Effect::Deleted(key) => file_deleted(app, cmds, key),
        // FILES-87: the tree pairs the two places of a move that the runtime did.
        Effect::Moved { old, target, done } => {
            super::tree::moved_here(app, cmds, &old, &target);
            file_moved(app, cmds, &old, &target, done)
        }
        Effect::MadeFile(path) => file_made(app, cmds, path),
        Effect::Open { ticket, path, text } => crate::core::app::files_open::open_document(app, cmds, ticket, path, text),
        Effect::Do(op) => file_op(app, cmds, op),
        // The model follows the file since it asked for the move (`move_file`).
        Effect::Followed { old, target } => {
            super::tree::moved_here(app, cmds, &old, &target);
            cmds.push(Cmd::NoteFollowed { asked: old });
        }
        Effect::Refused { op, refusal } => file_refused(app, cmds, op, refusal),
        Effect::Loaded => notes_came(app, cmds),
        // The callers of the looks, of the place and of the answer of an open read them
        // (`files::files`, `files_open::document_opened`).
        Effect::Shown { .. } | Effect::RecapDue | Effect::Stepped | Effect::Look(_) | Effect::Watched | Effect::Seen(_) | Effect::Place(_) | Effect::WantFolders(_) | Effect::Unknown(_) | Effect::Peek(_) => {}
        // The docs group gives a load as a command (`Out::Cmd`).
        Effect::Load { .. } | Effect::Cancel(..) | Effect::HashNotes(_) => {}
        Effect::Hash { ticket, root, known } => cmds.push(Cmd::HashFiles { ticket, root, known }),
        // FILES-17: the text view shows a new folder.
        Effect::MadeFolder(path) => {
            super::tree::folder_made(app, cmds);
            crate::core::app::info::scan_tree(app, cmds);
            let rel = path.strip_prefix(&app.cfg.root).unwrap_or(&path).to_path_buf();
            super::tree::reveal(app, cmds, rel.clone());
            crate::core::app::info::flash(app, format!("made {}/ · the text view shows it", rel.display()));
        }
    }
}

#[cfg(test)]
#[path = "files_apply_tests.rs"]
mod tests;
