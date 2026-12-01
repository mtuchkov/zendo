//! Write mode keys.
use super::*;
use crate::keys::WriteAct;

impl App {
    pub(crate) fn key_write(&mut self, k: KeyEvent, act: Option<WriteAct>) {
        // A key with a modifier and no action edits as its plain key: `shift-backspace` (TEXT-1).
        let edits = |a: &WriteAct| matches!(a, WriteAct::Left | WriteAct::Right | WriteAct::Up | WriteAct::Down | WriteAct::PageUp | WriteAct::PageDown | WriteAct::Newline | WriteAct::Backspace | WriteAct::Delete);
        let plain = || self.keys.get::<WriteAct>(&crate::keys::plain(&k)).filter(edits);
        let act = act.or_else(|| crate::keys::typed(&k).is_none().then(plain).flatten());
        let edited = match act {
            Some(a) => match self.write_action(a) {
                Some(edited) => edited,
                None => return,
            },
            None => self.write_key(k),
        };
        if edited {
            self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(self.now.instant)));
        }
    }

    /// An action of the keymap. `Some(edited)`, or `None` when the action needs no more work.
    fn write_action(&mut self, a: WriteAct) -> Option<bool> {
        match a {
            WriteAct::Done => self.finish_write(),
            WriteAct::Delta => {
                self.toggle_delta();
                self.focus = Focus::Note;
            }
            WriteAct::ToggleTree => self.toggle_tree(),
            WriteAct::Say => self.start_say(),
            WriteAct::Review => self.review_key(),
            WriteAct::Chat => {
                self.save();
                self.toggle_chat();
            }
            WriteAct::AddToChat => self.add_line_to_chat(),
            _ => return self.write_edit(a),
        }
        None
    }

    /// The actions that change the text, then the moves.
    fn write_edit(&mut self, a: WriteAct) -> Option<bool> {
        use crate::core::editor::Msg as Edit;
        let page = self.view_height() as isize - 2;
        let rows = [(WriteAct::Up, -1), (WriteAct::Down, 1), (WriteAct::PageUp, -page), (WriteAct::PageDown, page)];
        if let Some((_, delta)) = rows.iter().find(|(act, _)| *act == a) {
            edit(self, Edit::Unselect);
            self.write_vertical(*delta);
            return Some(false);
        }
        let prose = !self.docs.writer.file().is_some_and(crate::text::code::is_code);
        let msg = match a {
            // Prose goes on with the list and closes a fence; code keeps the indent of the line.
            WriteAct::Newline => Edit::Newline { prose },
            WriteAct::Backspace => Edit::Backspace,
            WriteAct::Delete => Edit::Delete,
            WriteAct::Left => Edit::Left,
            WriteAct::Right => Edit::Right,
            WriteAct::Paste => {
                // The text goes into the editor when the runtime has read the clipboard.
                self.held.hold(self.now.instant);
                self.out.push(Cmd::ReadClipboard { into: PasteInto::Editor });
                return None;
            }
            WriteAct::Indent => Edit::Indent,
            WriteAct::Undo => return self.write_undo(),
            WriteAct::Redo => return self.write_redo(),
            WriteAct::SelectUp | WriteAct::SelectDown => {
                let e = self.docs.writer.editor();
                let anchor = e.anchor.unwrap_or((e.row, e.col));
                self.write_vertical(if a == WriteAct::SelectUp { -1 } else { 1 });
                edit(self, Edit::Anchor(anchor));
                return Some(false);
            }
            _ => Edit::Rich(a.name()),
        };
        edit(self, msg)
    }

    /// A key with no action: the char that it types. True when the text changed.
    fn write_key(&mut self, k: KeyEvent) -> bool {
        let Some(c) = crate::keys::typed(&k) else { return false };
        let width = self.text_width();
        let prose = !self.docs.writer.file().is_some_and(crate::text::code::is_code);
        let (today, dates) = (self.now.today(), self.machine.dates);
        edit(self, crate::core::editor::Msg::Type { c, prose, width, today, dates });
        true
    }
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
            crate::core::docs::Out::Files(_) | crate::core::docs::Out::Reader(_) | crate::core::docs::Out::Find(_) | crate::core::docs::Out::Tree(_) | crate::core::docs::Out::Work(_) | crate::core::docs::Out::Writes(_) | crate::core::docs::Out::Logs => {}
        }
    }
    Some(edited)
}
