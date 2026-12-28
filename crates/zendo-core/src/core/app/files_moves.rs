//! The moves and the deletes of files: what follows the new path of a file, what goes with a
//! deleted one, and a move that the model takes back.
use super::{docs_msg, docs_said};
use crate::core::app::chip_keys::tools;
use crate::core::app::{
    App, Cmd, Commands, FileOp, Path, PathBuf, SafeCmd, cmd, conflict, events, files, find, info,
    library, shown, tree, version,
};
use crate::core::shared::file_op::Follow;
use crate::core::{agent, docs};

/// The runtime gave a new note the file `at`: a file with the name `asked` was there, of a
/// worktree or of another program. The document, its writes that wait, its undo history and
/// its keys follow the file (NOTE-35).
pub(in crate::core) fn note_placed(app: &mut App, cmds: &mut Commands, asked: &Path, at: &Path) {
    docs_msg(
        app,
        cmds,
        docs::Msg::Moved {
            old: asked.to_path_buf(),
            new: at.to_path_buf(),
            follow: Follow::Now,
        },
    );
    keys_moved(app, cmds, asked, at);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::title_moved(asked.to_path_buf(), at.to_path_buf()),
    );
    cmds.push(Cmd::Safe(SafeCmd::NoteFollowed {
        asked: asked.to_path_buf(),
    }));
    info::flash(
        app,
        format!(
            "saved as {}: a file with the first name is there",
            info::rel(app, at)
        ),
    );
}

/// Move a file, and its thread and session with it. The model has the new path at once; the
/// runtime moves the file after the writes of the old path that wait.
pub(in crate::core) fn move_file(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    if conflict::holds_op(
        app,
        cmds,
        &FileOp::Move {
            old: old.to_path_buf(),
            target: target.to_path_buf(),
            done: None,
        },
    ) {
        return;
    }
    // The editors and the writes follow when the move is done (`Out::Followed`, S76-26). A
    // write asked before the move runs on the old file, and its answer comes under the old name.
    // A write asked after `move_file` runs on the new file after the move: its answer comes under
    // the new name, when the writes moved, and the end of its request under the name that it was
    // asked under. A save meanwhile takes its base under the new name (S76-27).
    // A move from a name that a waiting move goes to waits for that answer: the storage decides
    // it, and the command of a move that goes now follows the keys of the file (S76-35).
    let moved = docs::Msg::Moved {
        old: old.to_path_buf(),
        new: target.to_path_buf(),
        follow: Follow::Asked,
    };
    let (now, outs): (Vec<_>, Vec<_>) = shown::docs(app, moved)
        .into_iter()
        .partition(|o| matches!(o, docs::Out::MoveNow(_)));
    outs.into_iter().for_each(|o| docs_said(app, cmds, o));
    keys_moved(app, cmds, old, target);
    now.into_iter().for_each(|o| docs_said(app, cmds, o));
    // A load of the notes that runs now has the file under its old name: one more load,
    // after the move, makes its answer old (TICKET-1).
    library::reload(app, cmds);
}

/// The files in the folder `path` whose text is not saved, from the repository (FILES-129).
pub(super) fn unsaved_in(app: &App, path: &Path) -> Vec<String> {
    let files = app.docs.unsaved_under(path);
    files.iter().map(|file| info::rel(app, file)).collect()
}

/// The delete of a folder goes to the runtime with the files of unsaved text, so that the runtime
/// finds one that a link in the folder names; until its answer no text in the folder changes:
/// write mode on a document in it ends, after a save, and does not start (FILES-129).
pub(super) fn folder_goes(app: &mut App, cmds: &mut Commands, op: FileOp) -> FileOp {
    let (FileOp::DeleteAll { path, .. } | FileOp::DeleteFolder { path, .. }) = &op else {
        return op;
    };
    let shown = info::note_facts(app).map(|note| note.path.to_path_buf());
    if app.docs.writing() && shown.is_some_and(|shown| shown.starts_with(path)) {
        files::leave_write(app, cmds);
    }
    library::deleting(app, cmds, path.clone());
    match op {
        FileOp::DeleteAll {
            path, count, trash, ..
        } => {
            // The files under the folder by their names are checked here, and a save of them can
            // go before the delete (`leave_write`).
            let mut unsaved = app.docs.unsaved();
            unsaved.retain(|file| !file.starts_with(&path));
            FileOp::DeleteAll {
                path,
                count,
                trash,
                unsaved,
            }
        }
        op => op,
    }
}

/// The thread, the session and the history of a deleted file go with it: its name is free
/// for a new note (NOTE-35).
pub(in crate::core) fn file_deleted(app: &mut App, cmds: &mut Commands, key: String) {
    // A text whose write failed goes with its document (S76-16).
    let path = app.cfg.root.join(&key);
    docs_msg(app, cmds, docs::Msg::writes_deleted(path));
    app.state.forget_note(&key);
    // A deleted folder takes the state of the files in it along (FILES-127).
    let gone = |rel: &str| Path::new(rel).starts_with(&key);
    app.state.files.retain(|rel, _| !gone(rel));
    app.state.recent.retain(|opened| !gone(&opened.path));
    docs_msg(app, cmds, docs::Msg::logs_remove(key.clone()));
    cmd::save_state(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::thread_remove(key.clone()));
    info::scan_tree(app, cmds);
    info::flash(app, format!("deleted {key}"));
}

/// A renamed or moved file shows in the tree and the notes list under its new name.
pub(in crate::core) fn file_moved(
    app: &mut App,
    cmds: &mut Commands,
    old: &Path,
    target: &Path,
    done: &str,
) {
    keys_moved(app, cmds, old, target);
    // The editors, the writes and the visit followed the file in the docs group (`Docs::update`).
    events::agent_msg(
        app,
        cmds,
        agent::Msg::title_moved(old.to_path_buf(), target.to_path_buf()),
    );
    cmds.push(Cmd::Safe(SafeCmd::NoteFollowed {
        asked: old.to_path_buf(),
    }));
    info::scan_tree(app, cmds);
    // Show the file under its new name, also when a name filter found it.
    tree::close_filter(app, cmds);
    let new_rel = target
        .strip_prefix(&app.cfg.root)
        .unwrap_or(target)
        .to_path_buf();
    tree::reveal(app, cmds, new_rel.clone());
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
    undo_moved(app, cmds, old, target);
    events::agent_msg(app, cmds, agent::Msg::thread_rename(ok, nk));
}

/// The file `old` of the document of write mode is `target` now, by a rename from outside: the
/// choice of the tool `open document` and the undo history follow it (TOOLS-5, UNDO-4).
pub(in crate::core) fn moved_outside(
    app: &mut App,
    cmds: &mut Commands,
    old: &Path,
    target: &Path,
) {
    tools::moved(app, cmds, old, target);
    undo_moved(app, cmds, old, target);
}

/// The undo history and the facts of the file `old` follow it to `target`: the old name is free
/// (UNDO-4).
fn undo_moved(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    let (ok, nk) = (info::rel(app, old), info::rel(app, target));
    if let Some(facts) = app.state.files.remove(&ok) {
        app.state.files.insert(nk.clone(), facts);
        cmd::save_state(app, cmds);
    }
    docs_msg(app, cmds, docs::Msg::logs_rename(ok, nk));
}

pub(super) fn undo_move(app: &mut App, cmds: &mut Commands, op: &FileOp, text: String) {
    // During a quit no screen shows the flash: the words after the exit name the refusal (FAIL-6,
    // B4B-90, B4B-95).
    if let (FileOp::Move { old, target, .. }, true) = (op, app.quit) {
        docs_msg(
            app,
            cmds,
            docs::Msg::MoveRefused(format!(
                "the move of {} to {} was refused: {text}",
                old.display(),
                target.display()
            )),
        );
    }
    if let FileOp::Move {
        old,
        target,
        done: None,
    } = op
    {
        // The moves that waited for this one go back with it, the last first, so the model ends
        // at the name of the file (S76-34).
        let held = app.docs.held_after(target);
        held.iter()
            .rev()
            .chain([(old.clone(), target.clone())].iter())
            .for_each(|(from, to)| take_back(app, cmds, from, to));
    }
    info::flash(app, text);
}

/// The model takes back the move of `old` to `target` that the core asked for. `move_file` moved
/// neither the editors nor the writes: they keep the old name already.
fn take_back(app: &mut App, cmds: &mut Commands, old: &Path, target: &Path) {
    docs_msg(
        app,
        cmds,
        docs::Msg::Moved {
            old: target.to_path_buf(),
            new: old.to_path_buf(),
            follow: Follow::Back,
        },
    );
    keys_moved(app, cmds, target, old);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::title_moved(target.to_path_buf(), old.to_path_buf()),
    );
}

/// The name of a waiting move, or the folder of one, that `op` would reach before the move: the
/// file of that name is not there yet (S76-36), and a file or a folder that took the name first,
/// or a folder that moved or went, would make the move fail (S76-37, S76-40). Else the old name
/// of a waiting move of the tree that `op` would reach: the core has the names from before it
/// (B4B-221, B4B-222).
pub(super) fn waits_for_a_move(app: &App, op: &FileOp) -> Option<PathBuf> {
    let names = match op {
        FileOp::Delete { path, .. }
        | FileOp::DeleteFolder { path, .. }
        | FileOp::DeleteAll { path, .. }
        | FileOp::Unmake { path, .. }
        | FileOp::UnmakeFolder { path }
        | FileOp::Make { path, .. }
        | FileOp::MakeFolder { path } => {
            vec![path]
        }
        FileOp::Move { old, target, .. } => vec![old, target],
        FileOp::Restore { path, .. } => vec![path],
    };
    let core = names
        .iter()
        .find(|path| app.docs.moves_under(path))
        .map(|path| (*path).clone());
    core.or_else(|| {
        names
            .into_iter()
            .find_map(|path| app.docs.tree_moves_under(path))
    })
}
