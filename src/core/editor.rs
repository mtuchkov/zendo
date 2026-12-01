//! The editor of the note pane and of the float as a component (COMP-1, COMP-4; docs/zendo/write.md,
//! TEXT-1 to TEXT-6, TEXT-15): the keys that type, break lines, delete and move in the line, and
//! the shared rich edits. The model is the writer; the active editor takes the edit (ACTIVE-2).
//! The parent maps the keys, moves by the rows of the view, pastes, undoes with the history of
//! the document, and copies to the clipboard (COMP-7).
use crate::app::Writer;
use crate::text::editor::{DateFormat, Editor};

/// A message of the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A key with no action typed `c`. In prose, `//` at the start of a word becomes the date and a
    /// line longer than `width` breaks at a word; code only wraps (TEXT-15).
    Type { c: char, prose: bool, width: usize, today: chrono::NaiveDate, dates: DateFormat },
    /// A new line: prose goes on with the list and closes a fence; code keeps the indent.
    Newline { prose: bool },
    Backspace,
    Delete,
    /// The cursor one char left or right; the selection goes.
    Left,
    Right,
    Indent,
    /// The selection goes, before a move by the rows of the view.
    Unselect,
    /// The cursor `delta` lines up or down in a text `width` chars wide, where the view has no
    /// rows for it.
    Vertical { delta: isize, width: usize },
    /// The cursor goes to a char of a row of the view; `want_x` is the column it keeps.
    Place { row: usize, col: usize, want_x: usize },
    /// The selection starts at `at` (a selection by rows).
    Anchor((usize, usize)),
    /// A shared action of the rich editors: copy, cut, bold, italic, underline, delete a word, a
    /// move in the line (TEXT-4, TEXT-5, TEXT-6).
    Rich(&'static str),
}

/// What the editor tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The text changed.
    Edited,
    /// Copy the text to the clipboard (TEXT-4).
    Copy(String),
    /// The action is no shared edit: the parent may do it.
    Unused,
}

/// The active editor of the writer after the message.
pub fn update(writer: &mut Writer, msg: Msg) -> Vec<Out> {
    let e = writer.editor_mut();
    let edited = match msg {
        Msg::Type { c, prose, width, today, dates } => {
            e.type_over(c);
            if prose && c == '/' {
                e.slashes_to_date(today, dates);
            }
            if prose {
                e.hard_wrap(width);
            }
            true
        }
        Msg::Newline { prose } => {
            e.enter(prose);
            true
        }
        Msg::Backspace => {
            e.delete_selection_or(Editor::backspace);
            true
        }
        Msg::Delete => {
            e.delete_selection_or(Editor::delete);
            true
        }
        Msg::Left | Msg::Right => {
            e.clear_selection();
            if msg == Msg::Left { e.left() } else { e.right() }
            false
        }
        Msg::Indent => {
            e.type_str("  ");
            true
        }
        Msg::Unselect => {
            e.clear_selection();
            false
        }
        Msg::Vertical { delta, width } => {
            e.vertical(delta, width);
            false
        }
        Msg::Place { row, col, want_x } => {
            (e.row, e.col, e.want_x) = (row, col, Some(want_x));
            false
        }
        Msg::Anchor(at) => {
            e.anchor = Some(at);
            false
        }
        Msg::Rich(act) => return rich(e, act),
    };
    edited.then_some(Out::Edited).into_iter().collect()
}

fn rich(e: &mut Editor, act: &str) -> Vec<Out> {
    let Some((changed, copied)) = crate::app::text_edit::rich_edit(e, act) else { return vec![Out::Unused] };
    copied.map(Out::Copy).into_iter().chain(changed.then_some(Out::Edited)).collect()
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
