//! What the library of documents tells the root (COMP-3, ADR 0008): one router for each of its
//! out-messages.
use super::{App, Cmd, Commands};
use crate::core::library::Out;

/// What the library tells the root: a flash, a file op, and what a file that went, moved or came
/// changes in the chat, the sessions, the tree and the focus; the open that shows, what a look
/// changed, the changes of a worktree for its recap.
pub(crate) fn library_said(app: &mut App, cmds: &mut Commands, out: Out) {
    use crate::core::app::files_apply as apply;
    match out {
        Out::Flash(text) => crate::core::app::info::flash(app, text),
        Out::Deleted(key) => apply::file_deleted(app, cmds, key),
        // FILES-87: the tree pairs the two places of a move that the runtime did.
        Out::Moved { old, target, done } => {
            super::tree::moved_here(app, cmds, &old, &target);
            apply::file_moved(app, cmds, &old, &target, done)
        }
        Out::MadeFile(path) => apply::file_made(app, cmds, path),
        Out::Open { ticket, path, text } => {
            crate::core::app::files_open::open_document(app, cmds, ticket, path, text)
        }
        Out::Shown { write } => crate::core::app::files_open::shown(app, cmds, write),
        // The open document shows again at its top (DOC-9).
        Out::Again => crate::core::app::files_open::after_open(app, cmds),
        // A new file that shows already takes write mode now (FILES-19).
        Out::WriteNow => crate::core::app::files::start_write(app, cmds, false),
        // A file that could not be read shows why, and `i` starts no new note over it (FAIL-6,
        // S71-21).
        Out::Unreadable { path, why } => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let said = format!("{name}: {why}");
            crate::core::app::library::refused(app, cmds, path, why);
            crate::core::app::info::flash(app, said);
        }
        Out::Large { path, budget } => {
            crate::core::app::read::large::opened(app, cmds, path, budget)
        }
        Out::File(op) => apply::file_op(app, cmds, op),
        // The model follows the file since it asked for the move (`move_file`).
        Out::Followed { old, target } => {
            super::tree::moved_here(app, cmds, &old, &target);
            cmds.push(Cmd::NoteFollowed { asked: old });
        }
        Out::Refused { op, refusal } => apply::file_refused(app, cmds, op, refusal),
        Out::Loaded => apply::notes_came(app, cmds),
        Out::Seen(changed) => crate::core::app::files::seen_changed(app, cmds, changed),
        Out::WorktreeDiff {
            wt,
            diff,
            name,
            base,
        } => crate::core::app::worktree::worktree_diff(app, cmds, wt, (diff, name, base)),
        // The callers of the watches, of the branches, of the held key, of the place and of a step
        // through the notes read them (`library::watch`, `library::branches`,
        // `library::peek_hold`, `library::peek_key`, `library::peek_tick`, `library::take_place`,
        // `library::step_note`, `library::unwritable`).
        Out::Watched
        | Out::Unknown(_)
        | Out::Peek(_)
        | Out::PeekEnded
        | Out::Place(_)
        | Out::Stepped
        | Out::Unwritable(_) => {}
        // The docs group gives a load, a cancel and a command as commands, and what a key did in
        // the field of a question as the words of a field (`docs::loads::said`).
        Out::Load { .. } | Out::Cancel(..) | Out::Do(_) | Out::Typed(_) => {}
        // FILES-17: the text view shows a new folder.
        Out::MadeFolder(path) => {
            super::tree::folder_made(app, cmds);
            crate::core::app::info::scan_tree(app, cmds);
            let rel = path
                .strip_prefix(&app.cfg.root)
                .unwrap_or(&path)
                .to_path_buf();
            super::tree::reveal(app, cmds, rel.clone());
            let made = format!("made {}/ · the text view shows it", rel.display());
            crate::core::app::info::flash(app, made);
        }
    }
}
