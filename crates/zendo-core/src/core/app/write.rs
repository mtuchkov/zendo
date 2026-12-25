//! Write mode keys.
use super::{App, Cmd, Commands, Focus, KeyEvent, PasteInto, held};
use crate::core::app::work::review;
use crate::core::app::{
    chat, docs_calls, files, files_apply, fit, link_open, modes, say, selection, undo, work,
    write_large, write_rows,
};
use crate::core::docs;
use crate::keys;
use crate::keys::WriteAct;
use crate::text::code;

pub(in crate::core) fn key_write(
    app: &mut App,
    cmds: &mut Commands,
    k: KeyEvent,
    act: Option<WriteAct>,
) {
    // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
    let edits = |a: &WriteAct| {
        matches!(
            a,
            WriteAct::Left
                | WriteAct::Right
                | WriteAct::Up
                | WriteAct::Down
                | WriteAct::PageUp
                | WriteAct::PageDown
                | WriteAct::Newline
                | WriteAct::Backspace
                | WriteAct::Delete
        )
    };
    let plain = || app.keys.get::<WriteAct>(&keys::plain(&k)).filter(edits);
    let act = act.or_else(|| keys::typed(&k).is_none().then(plain).flatten());
    if write_large::key(app, cmds, &k, act) {
        return;
    }
    let edited = match act {
        Some(a) => match write_action(app, cmds, a) {
            Some(edited) => edited,
            None => return,
        },
        None => write_key(app, cmds, k),
    };
    if edited {
        files_apply::docs_msg(app, cmds, docs::Msg::editor_touch());
    }
}

/// An action of the keymap. `Some(edited)`, or `None` when the action needs no more work.
fn write_action(app: &mut App, cmds: &mut Commands, a: WriteAct) -> Option<bool> {
    match a {
        WriteAct::Done => files::finish_write(app, cmds),
        WriteAct::Delta => {
            work::toggle_delta(app, cmds);
            app.focus = Focus::Note;
        }
        WriteAct::ToggleTree => modes::toggle_tree(app, cmds),
        WriteAct::Say => say::start_say(app, cmds),
        WriteAct::Review => review::review_key(app, cmds),
        WriteAct::Chat => {
            files::save(app, cmds);
            chat::toggle_chat(app, cmds);
        }
        WriteAct::AddToChat => selection::add_line_to_chat(app, cmds),
        WriteAct::OpenLink => link_open::open_link_at_editor(app, cmds),
        _ => return write_edit(app, cmds, a),
    }
    None
}

/// The actions that change the text, then the moves.
fn write_edit(app: &mut App, cmds: &mut Commands, a: WriteAct) -> Option<bool> {
    let page = fit::view_height(app) as isize - 2;
    let rows = [
        (WriteAct::Up, -1),
        (WriteAct::Down, 1),
        (WriteAct::PageUp, -page),
        (WriteAct::PageDown, page),
    ];
    if let Some((_, delta)) = rows.iter().find(|(act, _)| *act == a) {
        edit(app, cmds, docs::Msg::editor_unselect());
        write_rows::move_rows(app, cmds, *delta);
        return Some(false);
    }
    let prose = !app.docs.edit_path().is_some_and(|p| code::is_code(p));
    let msg = match a {
        // Prose goes on with the list and closes a fence; code keeps the indent of the line.
        WriteAct::Newline => docs::Msg::editor_newline(prose),
        WriteAct::Backspace => docs::Msg::editor_backspace(),
        WriteAct::Delete => docs::Msg::editor_delete(),
        WriteAct::Left => docs::Msg::editor_left(),
        WriteAct::Right => docs::Msg::editor_right(),
        WriteAct::Paste => {
            // The text goes into the editor when the runtime has read the clipboard.
            app.held.update(held::Ask::Hold(app.now.instant));
            cmds.push(Cmd::ReadClipboard {
                into: PasteInto::Editor,
            });
            return None;
        }
        WriteAct::Indent => docs::Msg::editor_indent(),
        WriteAct::Undo => return undo::write_undo(app, cmds),
        WriteAct::Redo => return undo::write_redo(app, cmds),
        WriteAct::SelectUp | WriteAct::SelectDown => {
            let anchor = app.docs.edit_anchor();
            let by = if a == WriteAct::SelectUp { -1 } else { 1 };
            write_rows::move_rows(app, cmds, by);
            edit(app, cmds, docs::Msg::editor_anchor(anchor));
            return Some(false);
        }
        _ => docs::Msg::editor_rich(a.name()),
    };
    edit(app, cmds, msg)
}

/// A key with no action: the char that it types. True when the text changed.
fn write_key(app: &mut App, cmds: &mut Commands, k: KeyEvent) -> bool {
    let Some(c) = keys::typed(&k) else {
        return false;
    };
    let width = fit::text_width(app);
    let prose = !app.docs.edit_path().is_some_and(|p| code::is_code(p));
    let dates = app.machine.dates;
    edit(
        app,
        cmds,
        docs::Msg::Editor(docs::EditorMsg::Type {
            c,
            prose,
            width,
            dates,
        }),
    );
    true
}

/// A message of the editor: the parent copies what it copies. `Some(edited)`; none when the
/// action is no edit of the editor.
fn edit(app: &mut App, cmds: &mut Commands, msg: docs::Msg) -> Option<bool> {
    use crate::core::docs::EditorOut as Out;
    let mut edited = false;
    for out in docs_calls::docs_update(app, cmds, msg) {
        match out {
            docs::Out::Editor(Out::Edited) => edited = true,
            docs::Out::Editor(Out::Copy(text)) => cmds.copy(text),
            docs::Out::Editor(Out::Unused) => return None,
            // A command of the editor goes with the commands of the root, and the other outs of
            // the editor go where `docs_said` names their readers.
            out @ (docs::Out::Do(_)
            | docs::Out::Editor(
                Out::Do(_)
                | Out::History { .. }
                | Out::ResumeLog { .. }
                | Out::SaveText(_)
                | Out::Save
                | Out::Leave
                | Out::KeepsKeys
                | Out::Finish
                | Out::WriteNew
                | Out::Steps(_)
                | Out::OnAnnotation { .. },
            )) => files_apply::docs_said(app, cmds, out),
            // The docs group gives a message of the editor to the editor alone, so no other child
            // tells anything here; what one would tell, the root does as for any message.
            out @ (docs::Out::Library(_)
            | docs::Out::Find(_)
            | docs::Out::Tree(_)
            | docs::Out::Work(_)
            | docs::Out::WritesGo(_)
            | docs::Out::WriteFailed { .. }
            | docs::Out::NotePlaced { .. }
            | docs::Out::WritesWait
            | docs::Out::Tabs(_)
            | docs::Out::TabAt(_)
            | docs::Out::Logs(_)
            | docs::Out::Typed(_)
            | docs::Out::Write(_)
            | docs::Out::Cmd(_)
            | docs::Out::Flash(_)
            | docs::Out::Reached(_)
            | docs::Out::Stays
            | docs::Out::TabsCancel { .. }
            | docs::Out::Cancel { .. }
            | docs::Out::BackupFailed(_)
            | docs::Out::Review { .. }
            | docs::Out::Say(_)
            | docs::Out::BaseCopy(_)
            | docs::Out::BasePaste
            | docs::Out::LinkCancel(_)
            | docs::Out::LinkAsked
            | docs::Out::LinkFile(..)
            | docs::Out::NoLink(_)) => files_apply::docs_said(app, cmds, out),
        }
    }
    Some(edited)
}
