//! The app side of the file actions: what an out-message of the library changes in the chat, the
//! sessions, the tree and the focus (ADR 0008).
use super::{App, Cmd, Commands, FileOp, Focus, KeyEvent, Own, PathBuf, Refusal, SafeCmd};
use crate::core::app::docs_told::{Find, Work};
use crate::core::app::find::find_said;
use crate::core::app::shown;
use crate::core::app::work::work_said;
use crate::core::app::{
    Task, cmd, field_keys, files, files_open, info, library, library_said, new, work,
};
use crate::core::docs;
use crate::core::shared::editor_io;
use crate::core::shared::field_msg::FieldAt;
use crate::keys::QuestionAct;
use std::path::Path;

/// A message of the docs group: the root does what the group cannot do alone (COMP-3).
pub fn docs_msg(app: &mut App, cmds: &mut Commands, msg: docs::Msg) {
    for out in shown::docs(app, msg) {
        docs_said(app, cmds, out);
    }
}

/// What the docs group tells the root: the root does what the group cannot do alone (COMP-3).
pub(in crate::core::app) fn docs_said(app: &mut App, cmds: &mut Commands, out: docs::Out) {
    match out {
        docs::Out::Library(out) => library_said::library_said(app, cmds, out),
        // `shown::docs` keeps the record and gives it to no caller, so it never comes here (D-R1-2).
        docs::Out::Shown(_) => {}
        // The callers of the acts `Autosave`, `LargeStart`, `HoldsOp` and `CloseFloat` read these.
        docs::Out::Autosave(_) | docs::Out::LargeWrites | docs::Out::HeldBack(_) => {}
        docs::Out::FloatClosed { .. } | docs::Out::FloatFits => {}
        docs::Out::Editor(out) => editor_said(app, cmds, out),
        docs::Out::FindList => find_said(app, cmds, Find::List),
        docs::Out::FindBack => find_said(app, cmds, Find::Back),
        docs::Out::FindCancel(ticket) => find_said(app, cmds, Find::Cancel(ticket)),
        docs::Out::Recent(path) => find_said(app, cmds, Find::Recent(path)),
        docs::Out::Symbols { query, deps, from } => {
            find_said(app, cmds, Find::Symbols { query, deps, from })
        }
        docs::Out::AskAll(question) => find_said(app, cmds, Find::AskAll(question)),
        docs::Out::OpenFound { path, line } => find_said(app, cmds, Find::Open { path, line }),
        docs::Out::OpenSymbol(symbol) => find_said(app, cmds, Find::OpenSymbol(symbol)),
        docs::Out::FindTook => find_said(app, cmds, Find::Took),
        docs::Out::FindLeft => find_said(app, cmds, Find::Left),
        docs::Out::FindShow => find_said(app, cmds, Find::Show),
        docs::Out::Tree(out) => super::tree::told(app, cmds, out),
        docs::Out::DeltaOpen(open) => work_said(app, cmds, Work::Open(open)),
        docs::Out::DeltaCancel(ticket) => work_said(app, cmds, Work::Cancel(ticket)),
        out @ docs::Out::VisitEnded { .. } => visit_said(app, cmds, out),
        docs::Out::DeltaChanges { label, diff } => work_said(app, cmds, Work::Changes(label, diff)),
        docs::Out::NoDeltaChanges => work_said(app, cmds, Work::NoChanges),
        docs::Out::SyncVisit => work_said(app, cmds, Work::Sync),
        docs::Out::DiffWanted { path, key, width } => {
            work_said(app, cmds, Work::DiffWanted(path, key, width))
        }
        docs::Out::CountedVisit(counted) => work_said(app, cmds, Work::Counted(counted)),
        docs::Out::DeltaDo(ask) => work_said(app, cmds, Work::Do(ask)),
        docs::Out::Logs(text) => cmds.push(Cmd::Write {
            file: Own::Logs,
            text,
        }),
        // The answers of the runtime to the writes go to `files::writes_news`, which reads what
        // the writes tell; a step that waits for a write reads it in `undo::when_written`; the
        // callers of the fields read what a key did (`field_key`).
        docs::Out::WritesGo(_)
        | docs::Out::WriteFailed { .. }
        | docs::Out::NotePlaced { .. }
        | docs::Out::WritesWait
        | docs::Out::Typed(_) => {}
        // The sender of a message of the tabs that opens, closes or shows a tab reads what they
        // tell (`note_tabs::tabs_msg`); a question of the colors that is not new and an answer
        // of the colors change no tab, and the tabs tell nothing (`colors::whose_said`).
        // The sender of `docs::Msg::tab_of_open` reads the place of the tab
        // (`note_tabs::show_tab_of_open`).
        docs::Out::TabsChanged | docs::Out::Went { .. } | docs::Out::TabAt(_) => {}
        docs::Out::BackupFailed(_) => super::conflict::backup_failed(app),
        docs::Out::TabsCancel { session, ticket } => {
            cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::TabsWhose(session), ticket)))
        }
        docs::Out::Write(write) => cmds.push(Cmd::Docs(write)),
        // A held write and a move that waited go after the commands of the root, in the part of
        // the library (B4B-93, S76-35).
        docs::Out::HeldWrite(write) => cmds.files.push(Cmd::Docs(write)),
        docs::Out::Move(op) => cmds.files.push(Cmd::File(op)),
        // A move that the core asked for goes with the commands of the root (S76-35).
        docs::Out::MoveNow(op) => cmds.push(Cmd::File(op)),
        docs::Out::Cancel { task, ticket } => {
            cmds.files.push(Cmd::Safe(SafeCmd::Cancel(task, ticket)))
        }
        // What the large documents tell through the group: words for the status line, and the
        // place of an open that a scan counted, whose words that the file has no such line go
        // (A6W-120); `Stays` is read by the sender of the message (`write_large::quit`, `answer`).
        docs::Out::Flash(words) => info::flash(app, words),
        docs::Out::Reached(line) => files_open::unsay_no_line(app, line),
        // What the base window and the search of a link tell, which the group holds (D-S6-1).
        out @ (docs::Out::BaseCopy(_) | docs::Out::BasePaste) => {
            super::base_pick::base_said(app, cmds, out)
        }
        out @ (docs::Out::LinkCancel(_)
        | docs::Out::LinkAsked
        | docs::Out::LinkFile(..)
        | docs::Out::NoLink(_)) => super::link_open::link_said(app, cmds, out),
        docs::Out::Stays => {}
        // The sender of `docs::Msg::Say` reads it (`say::start_say`).
        docs::Out::Say(_) => {}
        // The review starts: the jobs of the agent build it (WORK-13).
        docs::Out::Review { rel, text } => work::review_text(app, cmds, rel, text),
        // The commands of the editor go with the commands of the root, in the order of the step,
        // as the root sent them before the docs group (BUDGET-1, DOC-23); the group lifts each
        // (`docs::editor_said`), and one that comes unlifted goes the same way.
        docs::Out::Do(docs::Cmd::Editor(cmd)) => cmds.push(Cmd::docs(cmd)),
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

/// A visit that counted ended: the root keeps it with the text that the docs group gave
/// (WORK-1, WORK-4).
fn visit_said(app: &mut App, cmds: &mut Commands, out: docs::Out) {
    if let docs::Out::VisitEnded {
        path,
        interactions,
        edited,
        text,
    } = out
    {
        work_said(app, cmds, Work::Ended(path, interactions, edited, text));
    }
}

/// What the editor and its read view tell the root (COMP-3).
fn editor_said(app: &mut App, cmds: &mut Commands, out: editor_io::Out) {
    match out {
        editor_io::Out::Copy(text) => cmds.copy(text),
        editor_io::Out::Save => files::save(app, cmds),
        editor_io::Out::Leave => files::leave_write(app, cmds),
        editor_io::Out::Finish => files::finish_write(app, cmds),
        // The sender of `docs::Msg::editor_behind()` reads it (`chat::open_panel`).
        editor_io::Out::KeepsKeys => {}
        editor_io::Out::WriteNew => files::start_write(app, cmds, true),
        // The keys of write mode see the edits themselves, and do an action that no shared edit
        // took (`write.rs`, `undo.rs`, `date_keys.rs`).
        editor_io::Out::Edited | editor_io::Out::Unused => {}
        // The docs group keeps the history itself (`Docs::keep_log`), and the save reads its text
        // where it asks for it (`files::save`).
        editor_io::Out::History { .. }
        | editor_io::Out::ResumeLog { .. }
        | editor_io::Out::SaveText(_) => {}
        // A move by words counts as work where the read keys move (`read::move_word`), and a click
        // keeps the cursor out of an annotation where the click is (`read::click_annotation`). The
        // message of the annotation has no taker yet: no source of annotations runs (DOC-23, #319).
        editor_io::Out::Steps(_) | editor_io::Out::OnAnnotation { .. } => {}
        // The commands of the editor go with the commands of the root, in the order of the step,
        // as the root sent them before the docs group (BUDGET-1, DOC-23); the group lifts each
        // (`docs::editor_said`), and one that comes unlifted goes the same way.
        editor_io::Out::Do(cmd) => cmds.push(Cmd::docs(cmd)),
    }
}

/// The keys while a question about a file is open.
pub(in crate::core) fn key_file_prompt(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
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

/// The runtime did a file operation, or refused it.
pub(in crate::core) fn file_done(
    app: &mut App,
    cmds: &mut Commands,
    op: FileOp,
    result: Result<Option<String>, Refusal>,
) {
    // A move of a folder answered before this move took its names there (B4B-190).
    let op = app.docs.as_now(op);
    // A move of the tree ends at its answer, done or refused (B4B-222).
    if let FileOp::Move {
        old,
        target,
        done: Some(_),
    } = &op
    {
        docs_msg(
            app,
            cmds,
            docs::Msg::TreeMove {
                old: old.clone(),
                target: target.clone(),
                asked: false,
            },
        );
    }
    let moved = matches!(op, FileOp::Move { .. }) && result.is_ok();
    library::done(app, cmds, op, result);
    // FILES-87: the state keeps the moves of zendo for the next run.
    if moved {
        let text = |p: &PathBuf| p.display().to_string();
        app.state.moves = super::tree::moves(app)
            .iter()
            .map(|(old, new)| (text(old), text(new)))
            .collect();
        cmd::save_state(app, cmds);
    }
}

/// The documents of the newest load came. Each editor that writes a document takes its change:
/// the float, and the note pane behind it (WRITE-12). What waited for the text of the open
/// document goes on.
pub(in crate::core) fn notes_came(app: &mut App, cmds: &mut Commands) {
    // The editors took the changes in the docs group (`Docs::loaded`).
    files_open::place_when_open(app, cmds);
    new::start_has_notes(app, cmds);
}

/// The file of an undo is back from the trash: the tree and the lists show it again (FILES-135).
pub(in crate::core) fn file_restored(app: &mut App, cmds: &mut Commands, path: &Path) {
    info::scan_tree(app, cmds);
    library::reload(app, cmds);
    info::flash(app, format!("restored {}", info::rel(app, path)));
}

/// A new file opens to write.
pub(in crate::core) fn file_made(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    info::scan_tree(app, cmds);
    let rel = path
        .strip_prefix(&app.cfg.root)
        .unwrap_or(&path)
        .to_path_buf();
    super::tree::reveal(app, cmds, rel.clone());
    files::open_file(app, cmds, path);
    app.focus = Focus::Note;
    // The new file shows when its open answers; write mode starts on it then, or now when it shows
    // already (`Out::WriteNow`, DOC-12).
    library::write_when_open(app, cmds);
}

/// A file operation that the runtime did not do shows why (FAIL-1). A move that the model
/// made by itself goes back to the old path.
pub(in crate::core) fn file_refused(
    app: &mut App,
    cmds: &mut Commands,
    op: FileOp,
    refusal: Refusal,
) {
    // A backup of the file that waits refused it: its question comes back (S73-8).
    if let FileOp::Delete { path, .. }
    | FileOp::Move { old: path, .. }
    | FileOp::Make { path, .. }
    | FileOp::Unmake { path, .. } = &op
    {
        super::conflict::show(app, cmds, path.clone());
    }
    // The name that a move takes can have a backup with no file too (S73-12).
    if let FileOp::Move { target, .. } = &op {
        super::conflict::show(app, cmds, target.clone());
    }
    let why = match refusal {
        // FILES-138: the place of a restore is taken.
        Refusal::Exists if matches!(op, FileOp::Restore { .. }) => "the place is taken".to_string(),
        Refusal::Exists => {
            return undo_move(app, cmds, &op, "a file with that name exists".to_string());
        }
        Refusal::Failed(error) => error,
        // The library counts the folder again (FILES-130).
        Refusal::Changed => "the folder changed since the question".to_string(),
        // The core asks the backups to look at the two files, so that the question shows
        // (WRITE-26, WRITE-23).
        Refusal::Waits { path, why } => {
            super::conflict::look(app, cmds, path);
            why
        }
    };
    let text = match &op {
        FileOp::Delete { .. } | FileOp::DeleteFolder { .. } => format!("delete failed: {why}"),
        // FILES-131: the tree shows what is left.
        FileOp::DeleteAll { .. } => {
            info::scan_tree(app, cmds);
            format!("delete failed: {why}")
        }
        FileOp::Move { done, .. } => format!("{} failed: {why}", done.unwrap_or("rename")),
        FileOp::Make { .. } => format!("could not make the file: {why}"),
        FileOp::MakeFolder { .. } => format!("could not make the folder: {why}"),
        // FILES-138: the undo changed no file, and says why.
        FileOp::Restore { .. } | FileOp::Unmake { .. } | FileOp::UnmakeFolder { .. } => {
            format!("undo failed: {why}")
        }
    };
    undo_move(app, cmds, &op, text);
}

/// Why the operation of the open question waits, while the move that it waits for still waits
/// (B4B-261, B4B-281).
pub(in crate::core) fn prompt_waits(app: &App) -> Option<String> {
    let path = app.docs.prompt_waits()?;
    let waits = app.docs.moves_under(path) || app.docs.tree_moves_under(path).is_some();
    waits.then(|| {
        format!(
            "waits for {}",
            path.strip_prefix(&app.cfg.root).unwrap_or(path).display()
        )
    })
}

/// A file operation that the library asks for goes to the runtime, unless a waiting move or a
/// conflict holds it.
pub(in crate::core) fn file_op(app: &mut App, cmds: &mut Commands, op: FileOp) {
    // FILES-129: a folder with unsaved text in it stays, with all its files, also a folder whose
    // files another program removed; so does a new file with unsaved text, whose undo would remove
    // it (FILES-138).
    let (unsaved, what) = match &op {
        FileOp::DeleteAll { path, .. } | FileOp::DeleteFolder { path, .. } => {
            (unsaved_in(app, path), "delete")
        }
        FileOp::Unmake { path, .. } => (unsaved_in(app, path), "undo"),
        _ => (Vec::new(), ""),
    };
    if !unsaved.is_empty() {
        let files = unsaved.join(", ");
        info::flash(
            app,
            format!("{what} failed: unsaved text in {files}: save it first"),
        );
    } else if let Some(path) = waits_for_a_move(app, &op) {
        info::flash(
            app,
            format!(
                "the move of {} waits: try again in a moment",
                info::rel(app, &path)
            ),
        );
        // The question opens again with the typed name, and its line says why (B4B-245, B4B-261).
        library::ask_again(app, cmds, path);
    } else if !super::conflict::holds_op(app, cmds, &op) {
        // The core follows a move of the tree at its answer: until then a file operation of the
        // tree on its names waits (B4B-221, B4B-222).
        if let FileOp::Move {
            old,
            target,
            done: Some(_),
        } = &op
        {
            docs_msg(
                app,
                cmds,
                docs::Msg::TreeMove {
                    old: old.clone(),
                    target: target.clone(),
                    asked: true,
                },
            );
        }
        let op = moves::folder_goes(app, cmds, op);
        cmds.push(Cmd::File(op));
    }
}

#[path = "files_moves.rs"]
mod moves;
pub(in crate::core) use moves::{file_deleted, file_moved, move_file, moved_outside, note_placed};
use moves::{undo_move, unsaved_in, waits_for_a_move};

#[cfg(test)]
#[path = "files_apply_tests.rs"]
mod tests;
