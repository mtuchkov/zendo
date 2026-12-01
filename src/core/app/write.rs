//! Write mode keys.
use super::*;
use crate::keys::WriteAct;

pub(crate) fn key_write(app: &mut App, k: KeyEvent, act: Option<WriteAct>) {
    // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
    let edits = |a: &WriteAct| matches!(a, WriteAct::Left | WriteAct::Right | WriteAct::Up | WriteAct::Down | WriteAct::PageUp | WriteAct::PageDown | WriteAct::Newline | WriteAct::Backspace | WriteAct::Delete);
    let plain = || app.keys.get::<WriteAct>(&crate::keys::plain(&k)).filter(edits);
    let act = act.or_else(|| crate::keys::typed(&k).is_none().then(plain).flatten());
    let edited = match act {
        Some(a) => match write_action(app, a) {
            Some(edited) => edited,
            None => return,
        },
        None => write_key(app, k),
    };
    if edited {
        crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)));
    }
}

/// An action of the keymap. `Some(edited)`, or `None` when the action needs no more work.
fn write_action(app: &mut App, a: WriteAct) -> Option<bool> {
    match a {
        WriteAct::Done => crate::app::files::finish_write(app),
        WriteAct::Delta => {
            crate::agent::work::toggle_delta(app);
            app.focus = Focus::Note;
        }
        WriteAct::ToggleTree => crate::app::tree::toggle_tree(app),
        WriteAct::Say => crate::app::say::start_say(app),
        WriteAct::Review => crate::agent::work::review::review_key(app),
        WriteAct::Chat => {
            crate::app::files::save(app);
            crate::app::chat::toggle_chat(app);
        }
        WriteAct::AddToChat => crate::app::selection::add_line_to_chat(app),
        _ => return write_edit(app, a),
    }
    None
}

/// The actions that change the text, then the moves.
fn write_edit(app: &mut App, a: WriteAct) -> Option<bool> {
    use crate::core::editor::Msg as Edit;
    let page = crate::app::fit::view_height(app) as isize - 2;
    let rows = [(WriteAct::Up, -1), (WriteAct::Down, 1), (WriteAct::PageUp, -page), (WriteAct::PageDown, page)];
    if let Some((_, delta)) = rows.iter().find(|(act, _)| *act == a) {
        edit(app, Edit::Unselect);
        crate::app::write_rows::write_vertical(app, *delta);
        return Some(false);
    }
    let prose = !app.docs.writer.file().is_some_and(crate::text::code::is_code);
    let msg = match a {
        // Prose goes on with the list and closes a fence; code keeps the indent of the line.
        WriteAct::Newline => Edit::Newline { prose },
        WriteAct::Backspace => Edit::Backspace,
        WriteAct::Delete => Edit::Delete,
        WriteAct::Left => Edit::Left,
        WriteAct::Right => Edit::Right,
        WriteAct::Paste => {
            // The text goes into the editor when the runtime has read the clipboard.
            app.held.hold(app.now.instant);
            app.out.push(Cmd::ReadClipboard { into: PasteInto::Editor });
            return None;
        }
        WriteAct::Indent => Edit::Indent,
        WriteAct::Undo => return crate::app::undo::write_undo(app),
        WriteAct::Redo => return crate::app::undo::write_redo(app),
        WriteAct::SelectUp | WriteAct::SelectDown => {
            let e = app.docs.writer.editor();
            let anchor = e.anchor.unwrap_or((e.row, e.col));
            crate::app::write_rows::write_vertical(app, if a == WriteAct::SelectUp { -1 } else { 1 });
            edit(app, Edit::Anchor(anchor));
            return Some(false);
        }
        _ => Edit::Rich(a.name()),
    };
    edit(app, msg)
}

/// A key with no action: the char that it types. True when the text changed.
fn write_key(app: &mut App, k: KeyEvent) -> bool {
    let Some(c) = crate::keys::typed(&k) else { return false };
    let width = crate::app::fit::text_width(app);
    let prose = !app.docs.writer.file().is_some_and(crate::text::code::is_code);
    let (today, dates) = (app.now.today(), app.machine.dates);
    edit(app, crate::core::editor::Msg::Type { c, prose, width, today, dates });
    true
}

/// A message of the editor: the parent copies what it copies. `Some(edited)`; none when the
/// action is no edit of the editor.
fn edit(app: &mut App, msg: crate::core::editor::Msg) -> Option<bool> {
    use crate::core::editor::Out;
    let mut edited = false;
    for out in app.docs.update(crate::core::docs::Msg::Editor(msg)) {
        match out {
            crate::core::docs::Out::Editor(Out::Edited) => edited = true,
            crate::core::docs::Out::Editor(Out::Copy(text)) => app.pointer.copy(text),
            crate::core::docs::Out::Editor(Out::Unused) => return None,
            // Write mode takes no history, and the other children tell nothing here.
            _ => {}
        }
    }
    Some(edited)
}
