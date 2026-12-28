//! What the library of documents tells the root (COMP-3, ADR 0008): one router for each of its
//! out-messages.
use super::{App, Cmd, Commands, SafeCmd};
use crate::core::app::{files, files_open, info, library, note_tabs, worktree};
use crate::core::shared::FileRequest as Request;
use crate::core::shared::library_io::Out;

/// What the library tells the root: a flash, a file op, and what a file that went, moved or came
/// changes in the chat, the sessions, the tree and the focus; the open that shows, what a look
/// changed, the changes of a worktree for its recap.
pub(in crate::core) fn library_said(app: &mut App, cmds: &mut Commands, out: Out) {
    use crate::core::app::files_apply as apply;
    match out {
        Out::Flash(text) => info::flash(app, text),
        Out::Deleted(key) => apply::file_deleted(app, cmds, key),
        // FILES-87: the tree pairs the two places of a move that the runtime did.
        Out::Moved { old, target, done } => {
            super::tree::moved_here(app, cmds, &old, &target);
            apply::file_moved(app, cmds, &old, &target, done)
        }
        // A rename from outside of the document of write mode: the docs group followed it; the
        // choice of the tool `open document` and the undo history follow it (TOOLS-5, UNDO-4).
        // It is no move of zendo: no pair in the tree, no thread, history of places or flash
        // follows (FILES-87, PROFILE-10, HIST-8).
        Out::MovedOutside { old, target } => apply::moved_outside(app, cmds, &old, &target),
        Out::MadeFile(path) => apply::file_made(app, cmds, path),
        // FILES-135: the file of an undo is back: the tree and the lists show it again.
        Out::Restored(path) => apply::file_restored(app, cmds, &path),
        Out::Request(Request::OpenFile(path)) => files::open_file(app, cmds, path),
        Out::Request(Request::OpenInTab { path, line }) => {
            note_tabs::open_in_tab(app, cmds, path, line)
        }
        Out::Open { ticket, path, text } => {
            files_open::open_document(app, cmds, ticket, path, text)
        }
        Out::Shown { write } => files_open::shown(app, cmds, write),
        // The open document shows again at its top (DOC-9).
        Out::Again => files_open::after_open(app, cmds),
        // A new file that shows already takes write mode now (FILES-19).
        Out::WriteNow => files::start_write(app, cmds, false),
        // A file that could not be read shows why, and `i` starts no new note over it (FAIL-6,
        // S71-21).
        Out::Unreadable { path, why } => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let said = format!("{name}: {why}");
            library::refused(app, cmds, path, why);
            info::flash(app, said);
        }
        Out::File(op) => apply::file_op(app, cmds, op),
        // The model follows the file since it asked for the move (`move_file`).
        Out::Followed { old, target } => {
            super::tree::moved_here(app, cmds, &old, &target);
            cmds.push(Cmd::Safe(SafeCmd::NoteFollowed { asked: old }));
        }
        Out::Refused { op, refusal } => apply::file_refused(app, cmds, op, refusal),
        Out::Loaded => apply::notes_came(app, cmds),
        Out::Seen(changed) => files::seen_changed(app, cmds, changed),
        Out::WorktreeDiff {
            wt,
            diff,
            name,
            base,
        } => worktree::worktree_diff(app, cmds, wt, (diff, name, base)),
        // The callers of the watches, of the branches, of the held key, of the place and of a step
        // through the notes read them (`library::watch`, `library::branches`,
        // `library::peek_hold`, `library::peek_key`, `library::peek_tick`, `library::take_place`,
        // `library::step_note`, `library::unwritable`).
        Out::Watched
        | Out::Unknown(_)
        | Out::Peek { .. }
        | Out::PeekEnded
        | Out::Place(_)
        | Out::Stepped
        | Out::Unwritable(_) => {}
        // The docs group gives a load, a cancel and a command as commands, what a key did in
        // the field of a question as the words of a field, the backups of a look to the question
        // of the backups, and a large document that shows to the view of the large documents
        // (`docs::navigation`).
        Out::Load { .. }
        | Out::LoadWaits(_)
        | Out::Notes { .. }
        | Out::Saw { .. }
        | Out::Cancel(..)
        | Out::Do(_)
        | Out::Typed(_)
        | Out::Backups(_)
        | Out::Tree(_)
        | Out::Large { .. } => {}
        // FILES-17: the text view shows a new folder.
        Out::MadeFolder(path) => {
            super::tree::folder_made(app, cmds);
            info::scan_tree(app, cmds);
            let rel = path
                .strip_prefix(&app.cfg.root)
                .unwrap_or(&path)
                .to_path_buf();
            super::tree::reveal(app, cmds, rel.clone());
            let made = format!("made {}/ · the text view shows it", rel.display());
            info::flash(app, made);
        }
    }
}
