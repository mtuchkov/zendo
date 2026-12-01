//! The chat input as a component (COMP-1, COMP-4; docs/zendo/chat.md, TEXT-1 to TEXT-5): the edit
//! actions, the chars that the keys type, the chips as units, and the history on the edges. The
//! parent gives the width of the input and the history of the session (COMP-7), and does the
//! clipboard, the templates and the shared edits with the copy of the pointer.
use crate::app::Composer;
use crate::keys::ChatAct;
use crate::setup::history::Sent;
use crate::text::editor::{DateFormat, Editor};

/// A message of the chat input.
#[derive(Clone, Debug)]
pub enum Msg {
    /// An action of `[chat]` on the input, `width` chars wide; `history`: the messages before.
    Act { act: ChatAct, width: usize, history: Vec<Sent> },
    /// A key with no action typed `c`; `//` at the start of a word becomes the date (TEXT-15).
    Type { c: char, today: chrono::NaiveDate, dates: DateFormat },
}

/// What the chat input tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// Read the clipboard into the input (TEXT-2).
    Paste,
    /// Add a template (CLAUDE-62).
    Templates,
    /// A shared edit of the text inputs, with the copy of the pointer (TEXT-4, TEXT-5).
    Shared(ChatAct),
}

impl Composer {
    pub fn edit(&mut self, msg: Msg) -> Vec<Out> {
        let (act, w, history) = match msg {
            Msg::Type { c, today, dates } => {
                let e = self.input_mut();
                e.type_over(c);
                if c == '/' {
                    e.slashes_to_date(today, dates);
                }
                return Vec::new();
            }
            Msg::Act { act, width, history } => (act, width, history),
        };
        match act {
            ChatAct::Newline => self.input_mut().enter(true),
            // The clear can be undone; the chips stay for their labels (UNDO-1).
            ChatAct::Clear => self.input_mut().clear_text(),
            ChatAct::Paste => return vec![Out::Paste],
            ChatAct::Templates => return vec![Out::Templates],
            ChatAct::SelectUp => self.input_mut().select_with(|e| e.vertical(-1, w)),
            ChatAct::SelectDown => self.input_mut().select_with(|e| e.vertical(1, w)),
            // A chip is one unit for the moves and the deletes.
            ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete if self.input().selection().is_none() && self.chip_key(act) => {}
            // On the edge of the input, up and down take the messages before (HISTORY-1, HISTORY-5).
            ChatAct::Up if self.input().on_edge(-1, w) && self.recall_back(&history) => {}
            ChatAct::Down if self.input().on_edge(1, w) && self.recall_forward(&history) => {}
            ChatAct::Backspace => self.input_mut().delete_selection_or(Editor::backspace),
            ChatAct::Delete => self.input_mut().delete(),
            ChatAct::Left => self.input_mut().left(),
            ChatAct::Right => self.input_mut().right(),
            ChatAct::Up => self.input_mut().vertical(-1, w),
            ChatAct::Down => self.input_mut().vertical(1, w),
            _ => return vec![Out::Shared(act)],
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "chat_input_tests.rs"]
mod tests;
