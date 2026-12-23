//! The view of the editor without an app (COMP-1, COMP-4, VIEW-1): a writer, its messages, and its
//! draw into a test terminal.
use crate::core::editor::read::tests::writer_of;
use crate::core::editor::read::{Msg, update};
use crate::core::editor::{self, DocumentChange, Pass, Writer};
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
