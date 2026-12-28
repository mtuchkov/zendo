//! The edits of the chat input, a part of the composer (COMP-1, COMP-4; docs/zendo/chat.md, TEXT-1
//! to TEXT-5): the edit actions, the chars that the keys type, the chips as units, and the history
//! on the edges. The parent gives the width of the input and the history of the session (COMP-7).
use super::Composer;
use crate::core::shared::At;
use crate::core::shared::chip_text::chip_ranges;
use crate::core::shared::history::Sent;
use crate::keys::ChatAct;
use crate::text::edit;
use crate::text::editor::{DateFormat, Editor};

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
                self.rows_move(if up { -1 } else { 1 }, width, false);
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
            ChatAct::SelectUp => self.rows_move(-1, w, true),
            ChatAct::SelectDown => self.rows_move(1, w, true),
            // A chip is one unit for the moves and the deletes.
            ChatAct::Left | ChatAct::Right | ChatAct::Backspace | ChatAct::Delete
                if self.input().selection().is_none() && self.chip_key(act) => {}
            // On the edge of the input, up and down take the messages before (HISTORY-1, HISTORY-5).
            ChatAct::Up if self.on_edge(-1, w) && self.recall_back(&history) => {}
            ChatAct::Down if self.on_edge(1, w) && self.recall_forward(&history) => {}
            ChatAct::Down if self.on_edge(1, w) => return vec![EditOut::Below],
            ChatAct::Backspace => self.input_mut().delete_selection_or(Editor::backspace),
            ChatAct::Delete => self.input_mut().delete(),
            ChatAct::Left => self.input_mut().left(),
            ChatAct::Right => self.input_mut().right(),
            ChatAct::Up => self.rows_move(-1, w, false),
            ChatAct::Down => self.rows_move(1, w, false),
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

    /// The cursor is on the first row of the input (`delta` < 0) or on its last row, in rows of
    /// `width` that keep each chip whole (HISTORY-5, CLAUDE-70).
    fn on_edge(&self, delta: isize, width: usize) -> bool {
        self.input().on_edge_kept(delta, width, chip_ranges)
    }

    /// Move the cursor `delta` rows of `width` that keep each chip whole; with `select`, the
    /// selection goes with it. A cursor that the move puts inside a chip goes to the edge of that
    /// chip in the direction of the move, as a chip is one unit: a chip wider than a row starts a
    /// row, so the move always leaves the row (CLAUDE-70, HISTORY-5).
    fn rows_move(&mut self, delta: isize, width: usize, select: bool) {
        let step = |e: &mut Editor| {
            e.vertical_kept(delta, width, chip_ranges);
            out_of_chip(e, delta);
        };
        if select {
            self.input_mut().select_with(step);
        } else {
            step(self.input_mut());
        }
    }
}

/// The cursor of `e` inside a chip goes to the edge of that chip in the direction `delta` of the
/// move: its start up, its end down.
fn out_of_chip(e: &mut Editor, delta: isize) {
    let col = e.col;
    let inside = chip_ranges(&e.lines[e.row])
        .into_iter()
        .find(|&(a, b)| a < col && col < b);
    if let Some((a, b)) = inside {
        e.col = if delta < 0 { a } else { b };
    }
}

#[cfg(test)]
#[path = "composer_edit_tests.rs"]
mod tests;
