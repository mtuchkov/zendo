//! The view of write mode of the editor without an app (COMP-1, COMP-4, VIEW-1): a writer in write
//! mode, its messages, and its draw into a test terminal.
use crate::core::docs::editor::{self, DocumentChange, Msg, Pass, Say, Writer};
use crate::core::shared::paint::{cursor_line, selection_bg};
use crate::core::shared::theme::THEMES;
use crate::testing;
use crate::text::decor::Decor;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Modifier;
use ratatui::text::Line;

const W: u16 = 40;
const H: u16 = 6;
const AWAY: (u16, u16) = (W - 1, H - 1);
/// The key of the rows of write mode in these tests.
const KEY: u64 = 7;

/// A writer in write mode on the text `text` of `/r/w.md`, whose document of write mode has the
/// key `KEY` with the live block of the cursor line.
fn writing(text: &str) -> Writer {
    let mut w = Writer::default();
    w.start_on(text, "/r/w.md".into());
    written(&mut w);
    w
}

/// The model renders the rows of write mode for the cursor line, as the fit does.
fn written(w: &mut Writer) {
    let change = DocumentChange {
        key: KEY,
        path: "/r/w.md".into(),
        src: Vec::new(),
        body: None,
        width: W.into(),
        head: vec![],
        limit: None,
        live: Some((w.cursor_in(Pass::Front).0, true)),
    };
    editor::update(w, Msg::Written(Box::new(change)), testing::now());
}

/// The buffer and the cursor of a draw of write mode of `w` under the rows `head`.
fn drawn(w: &Writer, head: &[&str], cursor_shows: bool) -> (Buffer, Position) {
    let mut term = Terminal::new(TestBackend::new(W, H)).unwrap();
    term.set_cursor_position(AWAY).unwrap();
    let head: Vec<Line<'static>> = head.iter().map(|h| Line::raw(h.to_string())).collect();
    let area = Rect::new(0, 0, W, H);
    let col = Rect::new(2, 0, W - 4, H);
    let at = (w.cursor_in(Pass::Front).0, true);
    let t = &THEMES[0];
    let buf = term
        .draw(|f| {
            let areas = (area, Rect::default(), col, false);
            let rows = ((KEY, at), head.as_slice(), None);
            let style = (t, t, Decor::none());
            w.draw_write(f, Pass::Front, areas, rows, style, (cursor_shows, &[], &[]));
        })
        .unwrap()
        .buffer
        .clone();
    (buf, term.get_cursor_position().unwrap())
}

fn text(buf: &Buffer, y: u16) -> String {
    (0..W).map(|x| buf[(x, y)].symbol()).collect()
}

// COMP-1, COMP-4, DOC-7, LAYOUT-3: the editor draws the rows of its text under the head, the row of
// the cursor as its source with the cursor line across the column, and the cursor where it shows.
#[test]
fn the_editor_draws_write_mode_under_the_head() {
    let mut w = writing("one **two**\n\nthree");
    editor::update(&mut w, Msg::Cursor { row: 2, col: 3 }, testing::now());
    written(&mut w);
    let t = &THEMES[0];
    let (buf, cursor) = drawn(&w, &["Head"], true);
    assert_eq!(text(&buf, 0).trim(), "Head");
    assert_eq!(
        text(&buf, 1).trim(),
        "one two",
        "a row of the text as read mode shows it"
    );
    assert_eq!(
        text(&buf, 3).trim(),
        "three",
        "the cursor row as its source"
    );
    assert_eq!(buf[(2, 3)].style().bg, Some(cursor_line(t)));
    assert_eq!(
        buf[(W - 3, 3)].style().bg,
        Some(cursor_line(t)),
        "across the column"
    );
    assert_eq!((cursor.x, cursor.y), (5, 3), "the cursor on its char");
    let (_, cursor) = drawn(&w, &["Head"], false);
    assert_eq!(
        (cursor.x, cursor.y),
        AWAY,
        "no cursor where it does not show"
    );
}

// NOTE-32, DOC-7: the row of the cursor shows its source with its markup, in the color of the
// text; the rows around it show as read mode shows them.
#[test]
fn the_cursor_row_shows_its_source() {
    let mut w = writing("one **two**\n\nthree **four**");
    editor::update(&mut w, Msg::Cursor { row: 0, col: 1 }, testing::now());
    written(&mut w);
    let (buf, _) = drawn(&w, &["Head"], true);
    assert_eq!(
        text(&buf, 1).trim(),
        "one **two**",
        "the cursor row as its source"
    );
    assert_eq!(
        text(&buf, 3).trim(),
        "three four",
        "the next row as read mode shows it"
    );
    let two = text(&buf, 1).find("two").expect("the word") as u16;
    let style = buf[(two, 1)].style();
    assert_eq!(style.fg, Some(THEMES[0].fg), "the color of the text");
    assert!(
        !style.add_modifier.contains(Modifier::BOLD),
        "no style of the markup"
    );
}

// COMP-1, NOTE-19: the selection of write mode has its background from its start to the cursor.
#[test]
fn the_editor_draws_the_selection_of_write_mode() {
    let mut w = writing("one two three");
    let at = testing::now();
    editor::update(&mut w, Msg::Anchor((0, 4)), at);
    editor::update(&mut w, Msg::Cursor { row: 0, col: 7 }, at);
    written(&mut w);
    let sel = Some(selection_bg(&THEMES[0], false));
    let (buf, _) = drawn(&w, &[], true);
    assert_ne!(buf[(2 + 3, 0)].style().bg, sel, "before the start");
    assert_eq!(buf[(2 + 4, 0)].style().bg, sel, "the start");
    assert_eq!(buf[(2 + 6, 0)].style().bg, sel, "the last char");
    assert_ne!(buf[(2 + 7, 0)].style().bg, sel, "the cursor");
}

// NOTE-25: the arrow of "say it here" stands left of the row of its line.
#[test]
fn the_editor_draws_the_arrow_of_say_it_here() {
    let mut w = writing("one\n\ntwo\n\nthree");
    let say = Say {
        path: "/r/w.md".into(),
        line: 4,
        col: 0,
        key: "s".into(),
        rewrite: false,
    };
    editor::update(&mut w, Msg::StartSay(say), testing::now());
    let (buf, _) = drawn(&w, &[], true);
    assert_eq!(buf[(0, 4)].symbol(), "→");
    assert_eq!(
        text(&buf, 4).trim_start_matches(['→', ' ']).trim_end(),
        "three"
    );
}

// VIEW-7, BUDGET-1: before the model holds the rows of the key, a draw shows the head over an empty
// text, a placeholder.
#[test]
fn before_the_model_has_the_rows_the_pane_shows_the_head_alone() {
    let mut w = Writer::default();
    w.start_on("one\n\ntwo", "/r/w.md".into());
    let (buf, _) = drawn(&w, &["Head"], true);
    assert_eq!(text(&buf, 0).trim(), "Head");
    assert!(
        (1..H).all(|y| text(&buf, y).trim().is_empty()),
        "no row of the text"
    );
}

// COMP-2, DOC-10, NOTE-32: the spans of the rows, the rows in all, the row of each source line and
// the words are plain answers of the rows of the key.
#[test]
fn the_editor_tells_the_rows_and_the_words_of_write_mode() {
    let w = writing("one two\n\nthree");
    let key = (KEY, (0, true));
    let rows = w.written_rows_in(Pass::Front, key, (1, None), (usize::from(H), 36));
    assert_eq!(rows.total, 4, "a head row and three rows");
    assert_eq!(rows.line_row(2), Some(3));
    assert_eq!(rows.spans[0].text(), "one two");
    assert_eq!(w.written_words_in(Pass::Front, key, (1, 2)), (3, Some(3)));
    let other = (KEY + 1, (0, true));
    assert_eq!(w.written_words_in(Pass::Front, other, (1, 2)), (0, None));
    assert_eq!(
        w.written_rows_in(Pass::Front, other, (1, None), (6, 36))
            .total,
        1
    );
    assert_eq!(w.title_line_in(Pass::Front), None);
}
