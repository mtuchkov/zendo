//! The spans of the rows of write mode of a note whose title is not on its first line: after front
//! matter, whose rows the head shows the title above, or after a blank line (COMP-4): a writer, its
//! messages, and its rows.
use crate::core::docs::editing::editor::{self, DocumentChange, Msg, Pass, Writer};
use crate::core::shared::row_span::{WrittenRows, cursor_span};
use crate::core::times;

const W: usize = 36;
const H: usize = 20;
/// The key of the rows of write mode in these tests.
const KEY: u64 = 7;
/// The rows of the head: the title, the date and a blank row.
const HEAD: usize = 3;
/// The front matter, a blank line, the title on line 4, a blank line, and a paragraph on line 6.
const TEXT: &str = "---\nstatus: \"draft\"\n---\n\n# zendo\n\nThe first paragraph.\n";
const TITLE: usize = 4;

/// The rows of write mode of `TEXT` with the cursor at `(row, col)`.
fn rows_at(row: usize, col: usize) -> (Writer, WrittenRows) {
    rows_of(TEXT, row, col)
}

/// The rows of write mode of `text` with the cursor at `(row, col)`, as the fit and the view make
/// them: the cursor line shows as source, but on the title, which the head shows.
fn rows_of(text: &str, row: usize, col: usize) -> (Writer, WrittenRows) {
    let mut w = Writer::default();
    w.start_on(text, "/r/w.md".into());
    editor::update(&mut w, Msg::Cursor { row, col }, times::now());
    let title = w.title_line_in(Pass::Front);
    let live = (row, title != Some(row));
    let change = DocumentChange {
        key: KEY,
        path: "/r/w.md".into(),
        src: Vec::new(),
        body: None,
        width: W,
        head: vec![],
        limit: None,
        live: Some(live),
    };
    editor::update(&mut w, Msg::Written(Box::new(change)), times::now());
    let rows = w.written_rows_in(Pass::Front, (KEY, live), (HEAD, title), (H, W));
    (w, rows)
}

/// The rows of the spans that hold a char of the source line `line`.
fn rows_of_line(rows: &WrittenRows, line: usize) -> Vec<usize> {
    rows.spans
        .iter()
        .filter(|s| s.chars.iter().any(|((l, _), _)| *l == line))
        .map(|s| s.row)
        .collect()
}

// NOTE-30, NOTE-31 (#74): with the cursor on the title of a note with front matter, the title row
// of the head holds the cursor and the source of the title; no row of the text below shows the
// title again.
#[test]
fn the_cursor_on_the_title_after_front_matter_is_in_the_head() {
    let (w, rows) = rows_at(TITLE, 0);
    assert_eq!(w.title_line_in(Pass::Front), Some(TITLE));
    let cur = cursor_span(&rows.spans, (TITLE, 0)).expect("a span of the cursor");
    assert_eq!(
        rows.spans[cur].row, 0,
        "the cursor on the title row of the head"
    );
    assert_eq!(rows.spans[cur].text(), "# zendo");
    assert_eq!(rows.spans[cur].x_of((TITLE, 0)), 0, "the cursor before `#`");
    assert_eq!(
        rows_of_line(&rows, TITLE),
        vec![0],
        "only the head holds the title"
    );
    let cur = cursor_span(&rows.spans, (TITLE, 5)).expect("a span of the cursor");
    assert_eq!(rows.spans[cur].row, 0, "inside the title, still the head");
}

// NOTE-30, NOTE-32 (#74): with the cursor in the text of a note with front matter, the rows of the
// text end before the title, which is in the head: the blank line above the title and the end of
// the front matter hold no char of it, so up and down never put the cursor inside the title.
#[test]
fn the_rows_of_the_text_do_not_reach_into_the_title_after_front_matter() {
    let (_, rows) = rows_at(6, 2);
    assert_eq!(
        rows_of_line(&rows, TITLE),
        vec![0],
        "the title only in the head"
    );
    let blank = rows
        .line_row(3)
        .expect("the row of the blank line above the title");
    let span = rows
        .spans
        .iter()
        .find(|s| s.row == blank)
        .expect("a span of the blank row");
    assert_eq!(
        span.text(),
        "",
        "the blank line above the title shows no title"
    );
    assert_eq!(
        span.at_x(2),
        (3, 0),
        "a column of the blank row is on the blank line"
    );
    let rows_in_order: Vec<usize> = rows.spans.iter().map(|s| s.row).collect();
    assert!(
        rows_in_order.windows(2).all(|p| p[0] < p[1]),
        "the spans go by the rows on the screen: {rows_in_order:?}"
    );
}

// NOTE-30, NOTE-32 (#74): a blank line above the title, as an enter at the start of the title of a
// note with no front matter makes it: the title shows only in the head, the spans go by the rows
// on the screen, and down from the title goes to the blank line, not into the paragraph.
#[test]
fn a_blank_line_above_the_title_keeps_the_title_in_the_head() {
    let (w, rows) = rows_of("\n# zendo\n\nThe first paragraph.\n", 1, 0);
    assert_eq!(w.title_line_in(Pass::Front), Some(1));
    assert_eq!(
        rows_of_line(&rows, 1),
        vec![0],
        "only the head holds the title"
    );
    let rows_in_order: Vec<usize> = rows.spans.iter().map(|s| s.row).collect();
    assert!(
        rows_in_order.windows(2).all(|p| p[0] < p[1]),
        "the spans go by the rows on the screen: {rows_in_order:?}"
    );
    let cur = cursor_span(&rows.spans, (1, 0)).expect("a span of the cursor");
    assert_eq!(
        rows.spans[cur].row, 0,
        "the cursor on the title row of the head"
    );
    assert_eq!(rows.spans[cur].text(), "# zendo");
    let down = rows.spans.get(cur + 1).expect("a row under the title");
    assert_eq!(down.at_x(0), (0, 0), "down from the title: the blank line");
}
