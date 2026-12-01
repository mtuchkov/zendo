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
            self.docs.writer.touch(self.now.instant);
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
        let page = self.view_height() as isize - 2;
        let rows = [(WriteAct::Up, -1), (WriteAct::Down, 1), (WriteAct::PageUp, -page), (WriteAct::PageDown, page)];
        if let Some((_, delta)) = rows.iter().find(|(act, _)| *act == a) {
            self.docs.writer.editor_mut().clear_selection();
            self.write_vertical(*delta);
            return Some(false);
        }
        let prose = !self.docs.writer.file().is_some_and(crate::text::code::is_code);
        let e = self.docs.writer.editor_mut();
        match a {
            // Prose goes on with the list and closes a fence; code keeps the indent of the line.
            WriteAct::Newline => e.enter(prose),
            WriteAct::Backspace => e.delete_selection_or(Editor::backspace),
            WriteAct::Delete => e.delete_selection_or(Editor::delete),
            WriteAct::Left | WriteAct::Right => {
                e.clear_selection();
                if a == WriteAct::Left { e.left() } else { e.right() }
                return Some(false);
            }
            WriteAct::Paste => {
                // The text goes into the editor when the runtime has read the clipboard.
                self.held.hold(self.now.instant);
                self.out.push(Cmd::ReadClipboard { into: PasteInto::Editor });
                return None;
            }
            WriteAct::Indent => self.docs.writer.editor_mut().type_str("  "),
            WriteAct::Undo => return self.write_undo(),
            WriteAct::Redo => return self.write_redo(),
            WriteAct::SelectUp | WriteAct::SelectDown => {
                let e = self.docs.writer.editor();
                let anchor = e.anchor.unwrap_or((e.row, e.col));
                self.write_vertical(if a == WriteAct::SelectUp { -1 } else { 1 });
                self.docs.writer.editor_mut().anchor = Some(anchor);
                return Some(false);
            }
            _ => return text_edit::rich_action(self.docs.writer.editor_mut(), a.name(), &mut self.pointer),
        }
        Some(true)
    }

    /// A key with no action: the char that it types. True when the text changed.
    fn write_key(&mut self, k: KeyEvent) -> bool {
        let Some(c) = crate::keys::typed(&k) else { return false };
        let w = self.text_width();
        let prose = !self.docs.writer.file().is_some_and(crate::text::code::is_code);
        let (today, dates) = (self.now.today(), self.machine.dates);
        let e = self.docs.writer.editor_mut();
        e.type_over(c);
        if prose && c == '/' {
            Self::slashes_to_date(e, today, dates);
        }
        // A line of prose longer than the text column breaks at a word; code only wraps.
        if prose {
            e.hard_wrap(w);
        }
        true
    }
}
