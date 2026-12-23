//! The view of the editor without an app (COMP-1, COMP-4, VIEW-1): a writer, its messages, and its
//! draw into a test terminal.
use crate::core::docs::editor::read::tests::writer_of;
use crate::core::docs::editor::read::{Msg, update};
use crate::core::docs::editor::{self, DocumentChange, Pass, Writer};
use crate::core::shared::paint::{Mark, confusing, cursor_line, occurrence_bg, selection_bg};
use crate::core::shared::theme::THEMES;
use crate::testing;
use crate::text::decor::Decor;
use crate::text::markdown;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use ratatui::text::Line;

const W: u16 = 40;
const H: u16 = 5;
/// Where the cursor of the terminal is before a draw: a draw that shows no cursor leaves it there.
const AWAY: (u16, u16) = (W - 1, H - 1);

/// What the draw of a writer lends: the pass, whether the keys go to the view, the confusing
/// source lines and the occurrences.
struct Lent<'a> {
    pass: Pass,
    active: bool,
    review: &'a [usize],
    occurrences: &'a [Mark],
    gutter: u16,
}

impl Default for Lent<'_> {
    fn default() -> Self {
        Lent {
            pass: Pass::Front,
            active: true,
            review: &[],
            occurrences: &[],
            gutter: 0,
        }
    }
}

/// The buffer and the cursor of a draw of read mode of `w`, rows of the key 1.
fn drawn(w: &Writer, lent: Lent) -> (Buffer, Position) {
    let mut term = Terminal::new(TestBackend::new(W, H)).unwrap();
    term.set_cursor_position(AWAY).unwrap();
    let gut = Rect::new(0, 0, lent.gutter, H);
    let col = Rect::new(lent.gutter, 0, W - lent.gutter, H);
    let buf = term
        .draw(|f| {
            let marks = (lent.active, lent.review, lent.occurrences);
            let style = (&THEMES[0], Decor::none());
            w.draw(
                f,
                lent.pass,
                (gut, col, lent.gutter > 0),
                (1, &[]),
                style,
                marks,
            );
        })
        .unwrap()
        .buffer
        .clone();
    (buf, term.get_cursor_position().unwrap())
}

fn text(buf: &Buffer, y: u16) -> String {
    (0..W).map(|x| buf[(x, y)].symbol()).collect()
}

fn bg(buf: &Buffer, (x, y): (u16, u16)) -> Option<Color> {
    buf[(x, y)].style().bg
}

// COMP-1, COMP-4, DOC-10, LAYOUT-3: the editor draws the rows of its document, the cursor line
// across the column and the block cursor on the char of the cursor where the keys go; elsewhere
// neither shows.
#[test]
fn the_editor_draws_its_rows_the_cursor_line_and_the_block_cursor() {
    let mut w = writer_of(&["one two", "", "three four"]);
    update(
        &mut w,
        Msg::Place { row: 2, col: 3 },
        testing::now().instant,
    );
    let t = &THEMES[0];
    let (buf, cursor) = drawn(&w, Lent::default());
    assert_eq!(text(&buf, 0).trim_end(), "one two");
    assert_eq!(text(&buf, 2).trim_end(), "three four");
    assert_eq!(bg(&buf, (0, 2)), Some(cursor_line(t)));
    assert_eq!(
        bg(&buf, (W - 1, 2)),
        Some(cursor_line(t)),
        "across the column"
    );
    assert_ne!(bg(&buf, (0, 0)), Some(cursor_line(t)));
    assert_eq!((cursor.x, cursor.y), (3, 2), "the block cursor");
    let away = Lent {
        active: false,
        ..Lent::default()
    };
    let (buf, cursor) = drawn(&w, away);
    assert_ne!(bg(&buf, (0, 2)), Some(cursor_line(t)), "no cursor line");
    assert_eq!((cursor.x, cursor.y), AWAY, "no block cursor");
}

// COMP-1, NOTE-19: the selection of read mode has its background from its start to its end.
#[test]
fn the_editor_draws_its_selection() {
    let mut w = writer_of(&["one two", "", "three four"]);
    let at = testing::now().instant;
    update(&mut w, Msg::Place { row: 0, col: 4 }, at);
    update(&mut w, Msg::Select, at);
    update(&mut w, Msg::MoveRows { by: 2 }, at);
    let sel = Some(selection_bg(&THEMES[0], false));
    let (buf, _) = drawn(&w, Lent::default());
    assert_ne!(bg(&buf, (3, 0)), sel, "before the start");
    assert_eq!(bg(&buf, (4, 0)), sel, "the start");
    assert_eq!(bg(&buf, (0, 2)), sel, "the row of the end");
}

// NAV-28, WORK-13: the occurrences of the name under the cursor have their backgrounds where the keys
// go, and the rows of the confusing source lines are tinted.
#[test]
fn the_editor_draws_the_occurrences_and_the_confusing_rows() {
    let mut w = writer_of(&["one two", "", "three four"]);
    update(
        &mut w,
        Msg::Place { row: 2, col: 0 },
        testing::now().instant,
    );
    let t = &THEMES[0];
    let lent = Lent {
        review: &[0],
        occurrences: &[(2, 6, 10, true)],
        ..Lent::default()
    };
    let (buf, _) = drawn(&w, lent);
    assert_eq!(bg(&buf, (6, 2)), Some(occurrence_bg(t, true)), "the name");
    assert_eq!(bg(&buf, (0, 0)), Some(confusing(t)), "a confusing row");
}

// FILES-22, DOC-8: a code file has its line numbers in the gutter, the line of the cursor in the
// color of the text.
#[test]
fn the_editor_draws_the_line_numbers_of_a_code_file() {
    let mut w = Writer::default();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.rs".into(),
        src: ["fn a() {}", "fn b() {}"]
            .iter()
            .map(|l| (l.to_string(), markdown::Mark::None))
            .collect(),
        body: None,
        width: 36,
        head: vec![],
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        testing::now(),
    );
    update(
        &mut w,
        Msg::Place { row: 1, col: 0 },
        testing::now().instant,
    );
    let lent = Lent {
        gutter: 4,
        ..Lent::default()
    };
    let (buf, _) = drawn(&w, lent);
    assert_eq!(text(&buf, 0).trim_end(), "  1 fn a() {}");
    assert_eq!(buf[(2, 1)].symbol(), "2");
    assert_eq!(
        buf[(2, 1)].style().fg,
        Some(THEMES[0].fg),
        "the line of the cursor"
    );
    assert_eq!(buf[(2, 0)].style().fg, Some(THEMES[0].dim));
}

// FLOAT-8, VIEW-1: while a float is open, the screen behind it draws the note pane with its own
// cursor.
#[test]
fn the_screen_behind_a_float_draws_the_note_pane() {
    let mut w = writer_of(&["one", "", "two"]);
    let at = testing::now();
    update(&mut w, Msg::Place { row: 2, col: 2 }, at.instant);
    editor::update(&mut w, editor::Msg::OpenFloat { error: None }, at);
    let behind = Lent {
        pass: Pass::Screen,
        ..Lent::default()
    };
    let (buf, cursor) = drawn(&w, behind);
    assert_eq!(text(&buf, 2).trim_end(), "two");
    assert_eq!((cursor.x, cursor.y), (2, 2));
}

// COMP-2, DOC-10: the words of the rows of a key and the row of the word after the limit, under
// the rows of the head; none for rows of another key.
#[test]
fn the_editor_tells_the_words_of_its_rows() {
    let w = writer_of(&["one two", "", "three four five"]);
    assert_eq!(w.read_words(1, 0, 0), (5, None));
    assert_eq!(w.read_words(1, 1, 2), (5, Some(3)), "the third word");
    assert_eq!(w.read_words(9, 0, 2), (0, None));
}

/// A writer whose read view has the document of the key 1 with the lines `lines` under the head
/// rows `head`.
fn with_head(lines: &[&str], head: &[&str]) -> Writer {
    let mut w = Writer::default();
    let change = DocumentChange {
        key: 1,
        path: "/r/a.md".into(),
        src: lines
            .iter()
            .map(|l| (l.to_string(), markdown::Mark::None))
            .collect(),
        body: None,
        width: W.into(),
        head: head.iter().map(|h| h.to_string()).collect(),
        limit: None,
        live: None,
    };
    editor::update(
        &mut w,
        editor::Msg::Document(Box::new(change)),
        testing::now(),
    );
    w
}

/// The buffer of a draw of `w` under the head rows `head`, rows of the key `key`.
fn drawn_with(w: &Writer, key: u64, head: &[&str]) -> (Buffer, Position) {
    let mut term = Terminal::new(TestBackend::new(W, H)).unwrap();
    term.set_cursor_position(AWAY).unwrap();
    let head: Vec<Line<'static>> = head.iter().map(|h| Line::raw(h.to_string())).collect();
    let col = Rect::new(0, 0, W, H);
    let buf = term
        .draw(|f| {
            let style = (&THEMES[0], Decor::none());
            let areas = (Rect::default(), col, false);
            w.draw(f, Pass::Front, areas, (key, &head), style, (true, &[], &[]));
        })
        .unwrap()
        .buffer
        .clone();
    (buf, term.get_cursor_position().unwrap())
}

// DOC-10, LAYOUT-3: the rows of the head stand above the text, and a scroll past the first screen
// draws the rows from the scroll.
#[test]
fn the_editor_draws_the_head_and_the_rows_from_the_scroll() {
    let lines: Vec<String> = (0..20).map(|i| format!("line {i}")).collect();
    let src: Vec<&str> = lines.iter().flat_map(|l| [l.as_str(), ""]).collect();
    let mut w = with_head(&src, &["Title", ""]);
    let (buf, _) = drawn_with(&w, 1, &["Title", ""]);
    assert_eq!(text(&buf, 0).trim_end(), "Title");
    assert_eq!(
        text(&buf, 2).trim_end(),
        "line 0",
        "the text under the head"
    );
    let place = Msg::SetPlace {
        scroll: 10,
        row: 10,
        col: 0,
    };
    update(&mut w, place, testing::now().instant);
    let (buf, cursor) = drawn_with(&w, 1, &["Title", ""]);
    let row = w.read_row_text(Some(1), 10).unwrap_or_default().to_string();
    assert_eq!(
        text(&buf, 0).trim_end(),
        row,
        "the row of the scroll on top"
    );
    assert_eq!((cursor.x, cursor.y), (0, 0));
}

// VIEW-7: before the model has the rows of the key, the pane is empty.
#[test]
fn the_editor_draws_no_rows_of_another_key() {
    let w = with_head(&["one two"], &[]);
    let (buf, _) = drawn_with(&w, 9, &[]);
    assert!(
        (0..H).all(|y| text(&buf, y).trim().is_empty()),
        "an empty pane"
    );
}

// PANES-34: a selection in a table covers the cells between its ends, row by row, not the rows of
// the text from its start to its end.
#[test]
fn the_editor_draws_a_selection_in_a_table() {
    let mut w = with_head(&["| a | b |", "|---|---|", "| 1 | 2 |"], &[]);
    let rows: Vec<String> = (0..8)
        .map_while(|r| w.read_row_text(Some(1), r).map(str::to_string))
        .collect();
    let find = |c: char| {
        rows.iter()
            .enumerate()
            .find_map(|(r, t)| t.chars().position(|x| x == c).map(|k| (r, k)))
    };
    let ((ra, ca), (r1, c1), (rb, cb)) = (
        find('a').expect("a"),
        find('1').expect("1"),
        find('b').expect("b"),
    );
    let at = testing::now().instant;
    update(&mut w, Msg::Place { row: ra, col: ca }, at);
    update(&mut w, Msg::Select, at);
    update(&mut w, Msg::Place { row: r1, col: c1 }, at);
    let (buf, _) = drawn_with(&w, 1, &[]);
    let sel = Some(selection_bg(&THEMES[0], false));
    let cell = |(r, c): (usize, usize)| bg(&buf, (c as u16, r as u16));
    assert_eq!(cell((ra, ca)), sel, "the first cell");
    assert_eq!(cell((r1, c1)), sel, "the cell under it");
    assert_ne!(cell((rb, cb)), sel, "not the next cell of the first row");
}
