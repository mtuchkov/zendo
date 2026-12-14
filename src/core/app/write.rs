//! Write mode keys.
use super::{App, Cmd, Commands, Focus, KeyEvent, PasteInto, held};
use crate::keys::WriteAct;

pub(crate) fn key_write(app: &mut App, cmds: &mut Commands, k: KeyEvent, act: Option<WriteAct>) {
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
    let plain = || {
        app.keys
            .get::<WriteAct>(&crate::keys::plain(&k))
            .filter(edits)
    };
    let act = act.or_else(|| crate::keys::typed(&k).is_none().then(plain).flatten());
    if crate::core::app::write_large::key(app, cmds, &k, act) {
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
        crate::core::app::files_apply::docs_msg(
            app,
            cmds,
            crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)),
        );
    }
}

/// An action of the keymap. `Some(edited)`, or `None` when the action needs no more work.
fn write_action(app: &mut App, cmds: &mut Commands, a: WriteAct) -> Option<bool> {
    match a {
        WriteAct::Done => crate::core::app::files::finish_write(app, cmds),
        WriteAct::Delta => {
            crate::core::app::work::toggle_delta(app, cmds);
            app.focus = Focus::Note;
        }
        WriteAct::ToggleTree => crate::core::app::modes::toggle_tree(app, cmds),
        WriteAct::Say => crate::core::app::say::start_say(app, cmds),
        WriteAct::Review => crate::core::app::work::review::review_key(app, cmds),
        WriteAct::Chat => {
            crate::core::app::files::save(app, cmds);
            crate::core::app::chat::toggle_chat(app, cmds);
        }
        WriteAct::AddToChat => crate::core::app::selection::add_line_to_chat(app, cmds),
        WriteAct::OpenLink => crate::core::app::link_open::open_link_at_editor(app, cmds),
        _ => return write_edit(app, cmds, a),
    }
    None
}

/// The actions that change the text, then the moves.
fn write_edit(app: &mut App, cmds: &mut Commands, a: WriteAct) -> Option<bool> {
    use crate::core::editor::Msg as Edit;
    let page = crate::core::app::fit::view_height(app) as isize - 2;
    let rows = [
        (WriteAct::Up, -1),
        (WriteAct::Down, 1),
        (WriteAct::PageUp, -page),
        (WriteAct::PageDown, page),
    ];
    if let Some((_, delta)) = rows.iter().find(|(act, _)| *act == a) {
        edit(app, cmds, Edit::Unselect);
        crate::core::app::fit::reach(app, cmds, *delta);
        crate::core::app::write_rows::write_vertical(app, cmds, *delta);
        return Some(false);
    }
    let prose = !app
        .docs
        .writer()
        .file()
        .is_some_and(crate::text::code::is_code);
    let msg = match a {
        // Prose goes on with the list and closes a fence; code keeps the indent of the line.
        WriteAct::Newline => Edit::Newline { prose },
        WriteAct::Backspace => Edit::Backspace,
        WriteAct::Delete => Edit::Delete,
        WriteAct::Left => Edit::Left,
        WriteAct::Right => Edit::Right,
        WriteAct::Paste => {
            // The text goes into the editor when the runtime has read the clipboard.
            app.held.update(held::Ask::Hold(app.now.instant));
            cmds.push(Cmd::ReadClipboard {
                into: PasteInto::Editor,
            });
            return None;
        }
        WriteAct::Indent => Edit::Indent,
        WriteAct::Undo => return crate::core::app::undo::write_undo(app, cmds),
        WriteAct::Redo => return crate::core::app::undo::write_redo(app, cmds),
        WriteAct::SelectUp | WriteAct::SelectDown => {
            let e = app.docs.writer().editor();
            let anchor = e.anchor.unwrap_or((e.row, e.col));
            let by = if a == WriteAct::SelectUp { -1 } else { 1 };
            crate::core::app::fit::reach(app, cmds, by);
            crate::core::app::write_rows::write_vertical(app, cmds, by);
            edit(app, cmds, Edit::Anchor(anchor));
            return Some(false);
        }
        _ => Edit::Rich(a.name()),
    };
    edit(app, cmds, msg)
}

/// A key with no action: the char that it types. True when the text changed.
fn write_key(app: &mut App, cmds: &mut Commands, k: KeyEvent) -> bool {
    let Some(c) = crate::keys::typed(&k) else {
        return false;
    };
    let width = crate::core::app::fit::text_width(app);
    let prose = !app
        .docs
        .writer()
        .file()
        .is_some_and(crate::text::code::is_code);
    let (today, dates) = (app.now.today(), app.machine.dates);
    edit(
        app,
        cmds,
        crate::core::editor::Msg::Type {
            c,
            prose,
            width,
            today,
            dates,
        },
    );
    true
}

/// A message of the editor: the parent copies what it copies. `Some(edited)`; none when the
/// action is no edit of the editor.
fn edit(app: &mut App, cmds: &mut Commands, msg: crate::core::editor::Msg) -> Option<bool> {
    use crate::core::editor::Out;
    let mut edited = false;
    for out in
        crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Editor(msg))
    {
        match out {
            crate::core::docs::Out::Editor(Out::Edited) => edited = true,
            crate::core::docs::Out::Editor(Out::Copy(text)) => cmds.copy(text),
            crate::core::docs::Out::Editor(Out::Unused) => return None,
            // A command of the editor goes with the commands of the root, and the other outs of
            // the editor go where `docs_said` names their readers.
            out @ (crate::core::docs::Out::Do(_)
            | crate::core::docs::Out::Editor(
                Out::Do(_)
                | Out::History { .. }
                | Out::SaveText(_)
                | Out::Steps(_)
                | Out::OnAnnotation,
            )) => crate::core::app::files_apply::docs_said(app, cmds, out),
            // The docs group gives a message of the editor to the editor alone, so no other child
            // tells anything here; what one would tell, the root does as for any message.
            out @ (crate::core::docs::Out::Library(_)
            | crate::core::docs::Out::Find(_)
            | crate::core::docs::Out::Tree(_)
            | crate::core::docs::Out::Work(_)
            | crate::core::docs::Out::Writes(_)
            | crate::core::docs::Out::Tabs(_)
            | crate::core::docs::Out::Logs
            | crate::core::docs::Out::Typed(_)
            | crate::core::docs::Out::Write(_)
            | crate::core::docs::Out::Cmd(_)
            | crate::core::docs::Out::Large(_)
            | crate::core::docs::Out::TabsCancel { .. }
            | crate::core::docs::Out::Explain { .. }) => {
                crate::core::app::files_apply::docs_said(app, cmds, out)
            }
        }
    }
    Some(edited)
}
