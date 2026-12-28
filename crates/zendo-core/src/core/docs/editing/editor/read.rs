//! The read view of the note pane and of the float as a component (COMP-1, COMP-4;
//! docs/zendo/read.md): the read cursor, the selection and the scroll. The model is the writer;
//! the active view takes the message (ACTIVE-2), and moves in the rows of the document that the
//! model keeps (DOC-2). The parent maps the keys and counts the moves as work (COMP-7). The read
//! view tells its parent with the out-messages of the editor (COMP-3).
use super::{Out, Pos, Writer};
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::rc::Rc;
use std::time::Instant;

/// A message of the read view.
#[derive(Clone)]
pub enum Msg {
    /// The cursor to row `row`, char `col`; to the start of row `row`; with the scroll too.
    Place {
        row: usize,
        col: usize,
    },
    /// A press of the mouse puts the cursor on row `row`, char `col`, and the view keeps its rows
    /// (PANES-73).
    Press {
        row: usize,
        col: usize,
    },
    Jump(usize),
    SetPlace {
        scroll: usize,
        row: usize,
        col: usize,
    },
    /// The view at the top; the cursor and the view at the start of the note.
    ToTop,
    ToStart,
    /// The selection starts at the cursor, goes, or starts and goes by turns.
    Select,
    Unselect,
    ToggleSelect,
    /// The cursor `by` rows, a char, or a word, in the rows of the document in the model (DOC-2).
    MoveRows {
        by: isize,
    },
    MoveCol {
        right: bool,
    },
    MoveWord {
        right: bool,
    },
    /// A turn of the wheel: `n` rows.
    Wheel {
        up: bool,
        n: usize,
    },
    /// After the action `act` from the place `before`, at the time of the update: a long move stops
    /// softly at a heading.
    SoftStop {
        act: &'static str,
        before: Pos,
    },
    /// The text changes under the view: the cursor keeps its row on the screen.
    KeepScreenRow,
    /// The place of the cursor in the text, as the rows show it now (DOC-4).
    Remember(super::reader::TextPlace),
    /// New rows of the document: the cursor and the other end of the selection on their rows.
    PutBack {
        cursor: Pos,
        anchor: Option<Pos>,
    },
    /// The screen shows `height` rows of the rows of the document: the cursor stays in the text,
    /// and the view follows it (LAYOUT-3).
    Fit {
        height: usize,
    },
    /// Write mode: the view of `height` rows follows the row `vrow` of the cursor of the editor,
    /// in `total` rows.
    Follow {
        vrow: usize,
        height: usize,
        total: usize,
    },
    /// A render of other blocks moved the rows: the scroll, the row of the cursor and of the
    /// other end of the selection are these now (DOC-4).
    RowsMoved {
        scroll: usize,
        row: usize,
        anchor: Option<usize>,
    },
    /// A message for the view of the screen, the one of the note pane, also while a float is
    /// open: the fit of the screen behind the float sends it (FLOAT-8).
    Screen(Box<Msg>),
    /// A click on the row `row` of the document of the note pane, past its head: on an annotation,
    /// its source takes the message of the annotation, and the cursor does not go into it (DOC-22,
    /// DOC-23).
    Click(usize),
}

impl Debug for Msg {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("reader::Msg")
    }
}

/// The active read view of the writer after the message. A message that places or moves the
/// cursor makes its place in the text new (DOC-4); a change of the selection keeps the place of
/// the cursor, and the other end of the selection starts at it or ends. `now`: the instant of the
/// message of the root (MSG-3), which a soft stop takes.
pub fn update(writer: &mut Writer, msg: Msg, now: Instant) -> Vec<Out> {
    let msg = match msg {
        Msg::Screen(msg) => return writer.on_screen(|writer| update(writer, *msg, now)),
        Msg::Click(row) => return click(writer, row),
        msg => msg,
    };
    let rows = writer
        .document()
        .map(|d| Rc::clone(d.geometry()))
        .unwrap_or_default();
    let Some(msg) = corrected(writer.reader_mut(), &rows, msg) else {
        return Vec::new();
    };
    let v = writer.reader_mut();
    let before = v.cursor();
    let keeps = matches!(
        msg,
        Msg::Remember(_) | Msg::PutBack { .. } | Msg::KeepScreenRow
    );
    let selection = matches!(msg, Msg::Select | Msg::Unselect | Msg::ToggleSelect);
    let places = matches!(
        msg,
        Msg::Place { .. }
            | Msg::Press { .. }
            | Msg::Jump(_)
            | Msg::SetPlace { .. }
            | Msg::ToTop
            | Msg::ToStart
    );
    let up = matches!(msg, Msg::MoveRows { by } if by < 0)
        || matches!(
            msg,
            Msg::MoveCol { right: false }
                | Msg::MoveWord { right: false }
                | Msg::Wheel { up: true, .. }
        );
    let out = apply(v, &rows.text, msg, now);
    v.off_notes(&rows.text, &rows.note, !up);
    if selection {
        v.anchor_changed();
    } else if places || (!keeps && v.cursor() != before) {
        v.forget_place();
    }
    out
}

/// A click on the row `row` of the document, past its head: on an annotation, the parent gets the
/// message of the annotation and keeps the cursor out of it (DOC-22, DOC-23). A reserved place
/// whose content did not come yet gives no message.
fn click(writer: &Writer, row: usize) -> Vec<Out> {
    let annotation = writer.document().and_then(|d| d.kept().annotation_at(row));
    annotation
        .map(|a| Out::OnAnnotation { click: a.click })
        .into_iter()
        .collect()
}

/// The corrections of the view for the screen: a fit reads the rows `rows` of the document, and
/// the place of the cursor in the text stays. Another message comes back.
fn corrected(v: &mut super::Reader, rows: &super::Geometry, msg: Msg) -> Option<Msg> {
    match msg {
        Msg::Fit { height } => {
            v.off_notes(&rows.text, &rows.note, true);
            v.fit(&rows.text, height);
        }
        Msg::Follow {
            vrow,
            height,
            total,
        } => v.follow(vrow, height, total),
        Msg::RowsMoved {
            scroll,
            row,
            anchor,
        } => v.rows_moved(scroll, row, anchor),
        other => return Some(other),
    }
    None
}

fn apply<T: super::Texts + ?Sized>(
    v: &mut super::Reader,
    rows: &T,
    msg: Msg,
    now: Instant,
) -> Vec<Out> {
    match msg {
        Msg::Place { row, col } => v.place(row, col),
        Msg::Press { row, col } => v.press(row, col),
        Msg::Jump(row) => v.jump(row),
        Msg::SetPlace { scroll, row, col } => v.set_place(scroll, row, col),
        Msg::ToTop => v.go_top(),
        Msg::ToStart => v.go_start(),
        Msg::Select => v.select(),
        Msg::Unselect => v.unselect(),
        Msg::ToggleSelect => v.toggle_select(),
        Msg::MoveRows { by } => v.move_rows(rows, by),
        Msg::MoveCol { right } => v.move_col(rows, right),
        Msg::MoveWord { right } => return vec![Out::Steps(v.move_word(rows, right))],
        Msg::Wheel { up, n } => v.wheel(up, n),
        Msg::SoftStop { act, before } => v.soft_stop(rows, act, before, now),
        Msg::KeepScreenRow => v.keep_screen_row(),
        Msg::Remember(at) => v.remember(at),
        Msg::PutBack { cursor, anchor } => v.put_back(cursor, anchor),
        // `corrected` and `update` take these.
        Msg::Fit { .. }
        | Msg::Follow { .. }
        | Msg::RowsMoved { .. }
        | Msg::Screen(_)
        | Msg::Click(_) => {}
    }
    Vec::new()
}

#[path = "read_plain.rs"]
mod plain;
pub use plain::PlainMsg;

#[cfg(test)]
#[path = "read_tests.rs"]
pub(super) mod tests;
