use super::{Buffer, Color, Rect, Region, Selection, char_at, col_at};
use crate::keys::KeyModifiers;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;
use ratatui_widgets::paragraph::Paragraph;
use std::iter;

#[test]
fn selection_stays_inside_its_panel() {
    let area = Rect::new(0, 0, 40, 3);
    let mut buf = Buffer::empty(area);
    let lines = vec![
        Line::raw("left text one       right side A"),
        Line::raw("left text two       right side B"),
        Line::raw("left three          right side C"),
    ];
    Paragraph::new(lines).render(area, &mut buf);
    // The left panel is columns 0..20.
    let left = Rect::new(0, 0, 20, 3);
    let mut s = Selection::start(Region::Note, left, 5, 0);
    s.drag(35, 1); // dragged into the right panel: clamped to the left one
    assert_eq!(s.text(&buf), "text one\nleft text two");
}

const TABLE: [&str; 6] = [
    "┌──────┬──────────┐",
    "│ Name │ Value    │",
    "├──────┼──────────┤",
    "│ a    │ first    │",
    "│      │ wrapped  │",
    "└──────┴──────────┘",
];

fn table_buffer() -> (Rect, Buffer) {
    let area = Rect::new(0, 0, 30, 7);
    let mut buf = Buffer::empty(area);
    let lines: Vec<Line> = iter::once("text before")
        .chain(TABLE)
        .map(Line::raw)
        .collect();
    Paragraph::new(lines).render(area, &mut buf);
    (area, buf)
}

#[test]
fn a_mouse_selection_in_a_table_keeps_to_the_column() {
    // PANES-34: from "first" down and to the left; the column of the names stays out.
    let (area, mut buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 9, 4);
    s.drag(16, 5);
    assert_eq!(s.text(&buf), "first\nwrapped");
    s.paint(&mut buf, Color::Red, Color::Black);
    assert_eq!(buf[(9, 4)].bg, Color::Red);
    assert_ne!(
        buf[(2, 5)].bg,
        Color::Red,
        "the other column is not selected"
    );
    assert_ne!(
        buf[(19, 5)].bg,
        Color::Red,
        "past the table is not selected"
    );
}

// PANES-41 (issue #91): the panel cuts the table; past the edge of the panel the pointer is past
// the table, so the selection takes the column of the start to the end that the panel shows.
#[test]
fn a_drag_past_the_panel_takes_the_column_of_a_cut_table() {
    let (_, buf) = table_buffer();
    let mut down = Selection::start(Region::Note, Rect::new(0, 0, 30, 6), 9, 4);
    down.drag(12, 9);
    assert_eq!(down.text(&buf), "first\nwrapped", "below the panel");
    let mut up = Selection::start(Region::Note, Rect::new(0, 2, 30, 5), 9, 5);
    up.drag(12, 0);
    assert_eq!(up.text(&buf), "Value\nfirst\nw", "above the panel");
}

// PANES-13, PANES-41 (issue #91): a drag straight down from a cell on the last row of the panel,
// or straight up from one on its first row, keeps the head on the cell of the press; past the edge
// it is no empty selection, and it takes the column of the cell to that edge.
#[test]
fn a_drag_straight_past_the_edge_of_a_cut_table_takes_its_cell() {
    let (_, buf) = table_buffer();
    let mut down = Selection::start(Region::Note, Rect::new(0, 0, 30, 6), 9, 5);
    down.drag(9, 9);
    assert!(!down.is_empty(), "below the panel: a selection");
    assert_eq!(down.text(&buf), "wrapped", "below the panel");
    let mut up = Selection::start(Region::Note, Rect::new(0, 4, 30, 3), 13, 4);
    up.drag(13, 0);
    assert!(!up.is_empty(), "above the panel: a selection");
    assert_eq!(up.text(&buf), "first", "above the panel");
}

// PANES-13 (issue #91): the same drag past the edge from plain text holds no text: it copies and
// lights nothing.
#[test]
fn a_drag_straight_past_the_edge_from_plain_text_holds_nothing() {
    let area = Rect::new(0, 0, 20, 3);
    let mut buf = Buffer::empty(area);
    Paragraph::new(vec![Line::raw("one"), Line::raw("two"), Line::raw("three")])
        .render(area, &mut buf);
    let mut s = Selection::start(Region::Note, area, 1, 2);
    s.drag(1, 9);
    assert_eq!(s.text(&buf), "", "no text");
    s.paint(&mut buf, Color::Red, Color::Black);
    assert!(
        (0..20).all(|x| buf[(x, 2)].bg != Color::Red),
        "no cell is lit"
    );
}

#[test]
fn a_mouse_selection_that_starts_before_a_table_goes_line_by_line() {
    // PANES-34
    let (area, buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 0, 0);
    s.drag(5, 2);
    assert_eq!(s.text(&buf), "text before\n┌──────┬──────────┐\n│ Name");
}

#[test]
fn ctrl_or_shift_selects_whole_lines_in_a_table() {
    // PANES-43: the modifier breaks the glass of the cell.
    let (area, buf) = table_buffer();
    let mut s = Selection::start(Region::Note, area, 9, 4).with(KeyModifiers::NONE);
    s.drag(12, 5);
    s.hold(KeyModifiers::CONTROL);
    assert!(s.free);
    assert_eq!(s.text(&buf), "first    │\n│      │ wrap");
    let s = Selection::start(Region::Note, area, 9, 4).with(KeyModifiers::SHIFT);
    assert!(s.free && !s.chat);
}

#[test]
fn alt_marks_the_selection_for_the_chat() {
    // PANES-44
    let s = Selection::start(Region::Note, Rect::new(0, 0, 10, 2), 1, 1).with(KeyModifiers::ALT);
    assert!(s.chat && !s.free);
}

#[test]
fn col_at_finds_the_char_under_the_pointer() {
    // PANES-46: the cursor goes to the char under the click, and stays in the text of the row.
    assert_eq!(col_at("hello  ", 0), 0);
    assert_eq!(col_at("hello  ", 2), 2);
    assert_eq!(col_at("hello  ", 40), 4, "past the end: the last char");
    assert_eq!(col_at("日本語", 2), 1, "a wide char takes two columns");
    assert_eq!(col_at("", 3), 0);
}

// NAV-1: the char under a column of a row; none past the end of its text, where `col_at` clamps.
#[test]
fn the_char_at_a_column_is_none_past_the_end() {
    assert_eq!(char_at("ab 漢c  ", 0), Some(0));
    assert_eq!(
        char_at("ab 漢c  ", 4),
        Some(3),
        "a wide char takes two columns"
    );
    assert_eq!(char_at("ab 漢c  ", 5), Some(4));
    assert_eq!(
        char_at("ab 漢c  ", 6),
        None,
        "the spaces at the end are no text"
    );
    assert_eq!(col_at("ab 漢c  ", 9), 4, "`col_at` clamps to the last char");
}
