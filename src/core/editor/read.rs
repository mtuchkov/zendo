//! The read view of the note pane and of the float as a component (COMP-1, COMP-4;
//! docs/zendo/read.md): the read cursor, the selection and the scroll. The model is the writer;
//! the active view takes the message (ACTIVE-2). The parent gives the rows of the view as the
//! draw has them, maps the keys, and counts the moves as work (COMP-7).
use super::{Pos, Writer};
use super::Geometry as ReadRows;
use std::rc::Rc;
use std::time::Instant;

/// A message of the read view.
#[derive(Clone)]
pub enum Msg {
    /// The cursor to row `row`, char `col`; to the start of row `row`; with the scroll too.
    Place { row: usize, col: usize },
    Jump(usize),
    SetPlace { scroll: usize, row: usize, col: usize },
    /// The view at the top; the cursor and the view at the start of the note.
    ToTop,
    ToStart,
    /// The selection starts at the cursor, goes, or starts and goes by turns.
    Select,
    Unselect,
    ToggleSelect,
    /// The cursor `by` rows, a char, or a word, in the rows of the view.
    MoveRows { rows: Rc<ReadRows>, by: isize },
    MoveCol { rows: Rc<ReadRows>, right: bool },
    MoveWord { rows: Rc<ReadRows>, right: bool },
    /// A turn of the wheel: `n` rows.
    Wheel { up: bool, n: usize },
    /// After the action `act` from the place `before`: a long move stops softly at a heading.
    SoftStop { rows: Rc<ReadRows>, act: &'static str, before: Pos, now: Instant },
    /// The text changes under the view: the cursor keeps its row on the screen.
    KeepScreenRow,
    /// The place of the cursor in the text, as the rows show it now (DOC-4).
    Remember(super::reader::TextPlace),
    /// New rows of the document: the cursor and the other end of the selection on their rows.
    PutBack { cursor: Pos, anchor: Option<Pos> },
}

impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("reader::Msg")
    }
}

/// What the read view tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// The cursor moved over this many words or chars: they count as work.
    Steps(u32),
}

/// The active read view of the writer after the message. A message that places or moves the
/// cursor makes its place in the text new (DOC-4); a change of the selection keeps the place of
/// the cursor, and the other end of the selection starts at it or ends.
pub fn update(writer: &mut Writer, msg: Msg) -> Vec<Out> {
    let v = writer.view_mut();
    let before = v.cursor();
    let keeps = matches!(msg, Msg::Remember(_) | Msg::PutBack { .. } | Msg::KeepScreenRow);
    let selection = matches!(msg, Msg::Select | Msg::Unselect | Msg::ToggleSelect);
    let places = matches!(msg, Msg::Place { .. } | Msg::Jump(_) | Msg::SetPlace { .. } | Msg::ToTop | Msg::ToStart);
    let out = apply(v, msg);
    if selection {
        v.anchor_changed();
    } else if places || (!keeps && v.cursor() != before) {
        v.forget_place();
    }
    out
}

fn apply(v: &mut super::Reader, msg: Msg) -> Vec<Out> {
    match msg {
        Msg::Place { row, col } => v.place(row, col),
        Msg::Jump(row) => v.jump(row),
        Msg::SetPlace { scroll, row, col } => v.set_place(scroll, row, col),
        Msg::ToTop => v.to_top(),
        Msg::ToStart => v.to_start(),
        Msg::Select => v.select(),
        Msg::Unselect => v.unselect(),
        Msg::ToggleSelect => v.toggle_select(),
        Msg::MoveRows { rows, by } => v.move_rows(&rows.text, by),
        Msg::MoveCol { rows, right } => v.move_col(&rows.text, right),
        Msg::MoveWord { rows, right } => return vec![Out::Steps(v.move_word(&rows.text, right))],
        Msg::Wheel { up, n } => v.wheel(up, n),
        Msg::SoftStop { rows, act, before, now } => v.soft_stop(&rows.text, act, before, now),
        Msg::KeepScreenRow => v.keep_screen_row(),
        Msg::Remember(at) => v.remember(at),
        Msg::PutBack { cursor, anchor } => v.put_back(cursor, anchor),
    }
    Vec::new()
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
