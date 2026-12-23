//! The chat input as a component (COMP-1, COMP-4; docs/zendo/chat.md, TEXT-1 to TEXT-5): the edit
//! actions, the chars that the keys type, the chips as units, and the history on the edges. The
//! parent gives the width of the input and the history of the session (COMP-7), and does the
//! clipboard, the templates and the shared edits with the copy of the pointer. The chat pane
//! (`pane.rs`), a child of the agent group, holds the input of each slot and asks the runtime with
//! `Cmd` for what an input needs; the answers come back as `News` (COMP-6).
mod cmd;
pub mod composer;
mod composer_msg;
mod facts;
mod pane;
mod shown;
pub mod tools;
pub mod window;
use crate::core::shared::history::Sent;
use crate::core::shared::{At, Chip};
use crate::keys::ChatAct;
use crate::text::edit;
use crate::text::editor::{DateFormat, Editor};
pub use cmd::{Cmd, News};
pub use composer::Composer;
pub use composer::at::{AT_ROWS, AtKey, AtPick};
pub use composer::slash::Slash;
pub use composer_msg::{Msg as ComposerMsg, Out as ComposerOut};
pub use pane::{ChatPane, Msg, Out};

/// A message of the edits of a chat input.
#[derive(Clone, Debug)]
pub enum EditMsg {
    /// An action of `[chat]` on the input, `width` chars wide; `history`: the messages before.
    Act {
        act: ChatAct,
        width: usize,
        history: Vec<Sent>,
    },
    /// A key with no action typed `c`; `//` at the start of a word becomes the date of the update
    /// (TEXT-15).
    Type { c: char, dates: DateFormat },
    /// An arrow with a modifier and no action of its own: up or down by one row, without the
    /// history (TEXT-1, HISTORY-5).
    Move { up: bool, width: usize },
}

/// What the edits of a chat input tell its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditOut {
    /// Read the clipboard into the input (TEXT-2).
    Paste,
    /// Add a template (CLAUDE-62).
    Templates,
    /// The text that a copy or a cut takes (TEXT-4).
    Copy(String),
    /// The input goes: `send` or `send now` on a message that is not in a code block.
    Send,
    /// `down` on the last row, while no message of the history shows: the chat tools take the
    /// cursor (TOOLS-6).
    Below,
}

/// The update of the input: a key that edits it, at the time `at` of the message of the root
/// (MSG-3): a typed date takes its day.
pub fn update(composer: &mut Composer, msg: EditMsg, at: At) -> Vec<EditOut> {
    composer.edit(msg, at)
}

impl Composer {
    fn edit(&mut self, msg: EditMsg, at: At) -> Vec<EditOut> {
        let (act, w, history) = match msg {
            EditMsg::Type { c, dates } => {
                let e = self.input_mut();
                e.type_over(c);
                if c == '/' {
                    e.slashes_to_date(at.today(), dates);
                }
                return Vec::new();
            }
            EditMsg::Move { up, width } => {
                self.input_mut().vertical(if up { -1 } else { 1 }, width);
                return Vec::new();
            }
            EditMsg::Act {
                act,
                width,
                history,
            } => (act, width, history),
        };
        match act {
            // `\` and Enter is a new line in every terminal, as in Claude Code: a terminal without the
            // kitty keyboard protocol sends Shift-Enter as a plain Enter.
            ChatAct::Send if self.ends_with_backslash() => {
                self.input_mut().backspace();
                self.input_mut().enter(true);
            }
            // In a code block, and after the fence that opens it, Enter is a new line (TEXT-10).
            ChatAct::Send if self.in_code() => self.input_mut().enter(true),
            ChatAct::Send | ChatAct::SendNow => return vec![EditOut::Send],
            ChatAct::Newline => self.input_mut().enter(true),
            // The clear can be undone; the chips stay for their labels (UNDO-1).
            ChatAct::Clear => self.input_mut().clear_text(),
            ChatAct::Paste => return vec![EditOut::Paste],
            ChatAct::Templates => return vec![EditOut::Templates],
            ChatAct::SelectUp => self.input_mut().select_with(|e| e.vertical(-1, w)),
            ChatAct::SelectDown => self.input_mut().select_with(|e| e.vertical(1, w)),
            // A chip is one unit for the moves and the deletes.
            ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete
                if self.input().selection().is_none() && self.chip_key(act) => {}
            // On the edge of the input, up and down take the messages before (HISTORY-1, HISTORY-5).
            ChatAct::Up if self.input().on_edge(-1, w) && self.recall_back(&history) => {}
            ChatAct::Down if self.input().on_edge(1, w) && self.recall_forward(&history) => {}
            ChatAct::Down if self.input().on_edge(1, w) => return vec![EditOut::Below],
            ChatAct::Backspace => self.input_mut().delete_selection_or(Editor::backspace),
            ChatAct::Delete => self.input_mut().delete(),
            ChatAct::Left => self.input_mut().left(),
            ChatAct::Right => self.input_mut().right(),
            ChatAct::Up => self.input_mut().vertical(-1, w),
            ChatAct::Down => self.input_mut().vertical(1, w),
            // The edits that the rich editors share (TEXT-4, TEXT-5, UNDO-1).
            _ => {
                return edit::rich_edit(self.input_mut(), act.name())
                    .and_then(|(_, copied)| copied)
                    .map(EditOut::Copy)
                    .into_iter()
                    .collect();
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "chat_input_tests.rs"]
mod tests;
