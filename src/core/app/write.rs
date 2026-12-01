//! Write mode keys.
use super::*;
use crate::keys::WriteAct;

impl App {
    pub(crate) fn key_write(&mut self, k: KeyEvent, act: Option<WriteAct>) {
        let edited = match act {
            Some(a) => match self.write_action(a) {
                Some(edited) => edited,
                None => return,
            },
            None => self.write_key(k),
        };
        if edited {
            self.writer.touch(self.now.instant);
        }
    }

    /// An action of the keymap. `Some(edited)`, or `None` when the action needs no more work.
    fn write_action(&mut self, a: WriteAct) -> Option<bool> {
        match a {
            WriteAct::Done => self.finish_write(),
            WriteAct::Delta => {
                self.toggle_delta();
                self.focus = Focus::Note;
                self.make_room_for_delta();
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
        match a {
            WriteAct::Paste => {
                // The text goes into the editor when the runtime has read the clipboard.
                self.held.hold(self.now.instant);
                self.out.push(Cmd::ReadClipboard { into: PasteInto::Editor });
                return None;
            }
            WriteAct::Indent => self.writer.editor_mut().type_str("  "),
            WriteAct::Undo => return self.write_undo(),
            WriteAct::Redo => return self.write_redo(),
            WriteAct::SelectUp | WriteAct::SelectDown => {
                let e = self.writer.editor();
                let anchor = e.anchor.unwrap_or((e.row, e.col));
                self.write_vertical(if a == WriteAct::SelectUp { -1 } else { 1 });
                self.writer.editor_mut().anchor = Some(anchor);
                return Some(false);
            }
            _ => return text_edit::rich_action(self.writer.editor_mut(), a.name(), &mut self.pointer),
        }
        Some(true)
    }

    /// A key with no action: typing, deleting and the arrows. True when the text changed.
    fn write_key(&mut self, k: KeyEvent) -> bool {
        let w = self.text_width();
        let page = self.view_height() as isize - 2;
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let rows = [(KeyCode::Up, -1), (KeyCode::Down, 1), (KeyCode::PageUp, -page), (KeyCode::PageDown, page)];
        if let Some((_, delta)) = rows.iter().find(|(c, _)| *c == k.code) {
            self.writer.editor_mut().clear_selection();
            self.write_vertical(*delta);
            return false;
        }
        let prose = !self.writer.file().is_some_and(crate::text::code::is_code);
        let (today, dates) = (self.now.today(), self.machine.dates);
        let e = self.writer.editor_mut();
        match k.code {
            KeyCode::Char(c) if !ctrl => {
                e.type_over(c);
                if prose && c == '/' {
                    Self::slashes_to_date(e, today, dates);
                }
                // A line of prose longer than the text column breaks at a word; code only wraps.
                if prose {
                    e.hard_wrap(w);
                }
            }
            // Prose goes on with the list and closes a fence; code keeps the indent of the line.
            KeyCode::Enter => e.enter(prose),
            KeyCode::Backspace => e.delete_selection_or(Editor::backspace),
            KeyCode::Delete => e.delete_selection_or(Editor::delete),
            _ => {
                e.clear_selection();
                match k.code {
                    KeyCode::Left => e.left(),
                    KeyCode::Right => e.right(),
                    _ => {}
                }
                return false;
            }
        }
        true
    }
}
