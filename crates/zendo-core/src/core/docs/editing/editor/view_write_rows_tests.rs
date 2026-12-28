//! The spans of the rows of write mode of a note whose title is not on its first line: after front
//! matter, or after a blank line (COMP-4): a writer, its messages, and its rows. Each heading is a
//! row of the text in its place, as in read mode (NOTE-52).
use crate::core::docs::editing::editor::{self, DocumentChange, Msg, Pass, Writer};
use crate::core::shared::row_span::{WrittenRows, cursor_span};
use crate::core::times;

const W: usize = 36;
const H: usize = 20;
/// The key of the rows of write mode in these tests.
const KEY: u64 = 7;
/// The rows of the head: the name of the file, the date and a blank row.
const HEAD: usize = 3;
/// The front matter, a blank line, the title on line 4, a blank line, and a paragraph on line 6.
const TEXT: &str = "---\nstatus: \"draft\"\n---\n\n# zendo\n\nThe first paragraph.\n";
const TITLE: usize = 4;

/// The rows of write mode of `text` with the cursor at `(row, col)`, as the fit and the view make
/// them: the cursor line shows as source.
fn rows_of(text: &str, row: usize, col: usize) -> WrittenRows {
    let mut w = Writer::default();
    w.start_on(text, "/r/w.md".into());
    editor::update(&mut w, Msg::Cursor { row, col }, times::now());
    let live = (row, true);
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
    w.written_rows_in(Pass::Front, (KEY, live), HEAD, H)
}

/// The rows of the spans that hold a char of the source line `line`.
fn rows_of_line(rows: &WrittenRows, line: usize) -> Vec<usize> {
    rows.spans
        .iter()
        .filter(|s| s.chars.iter().any(|((l, _), _)| *l == line))
        .map(|s| s.row)
        .collect()
}

/// The spans go by the rows on the screen, under the head, in the order of the source.
fn in_order(rows: &WrittenRows) {
    let by_row: Vec<usize> = rows.spans.iter().map(|s| s.row).collect();
    assert!(
        by_row.windows(2).all(|p| p[0] < p[1]) && by_row.iter().all(|r| *r >= HEAD),
        "the spans go by the rows under the head: {by_row:?}"
    );
}

// NOTE-30, NOTE-52 (#74): with the cursor on the title of a note with front matter, the cursor is
// on the row of the title in the text, under the front matter, which shows the source of the title
// once; no row of the head holds it.
#[test]
fn the_cursor_on_the_title_after_front_matter_is_on_its_row_in_the_text() {
    let rows = rows_of(TEXT, TITLE, 0);
    in_order(&rows);
    let row = rows.line_row(TITLE).expect("the row of the title");
    assert!(row > rows.line_row(2).expect("the end of the front matter"));
    let cur = cursor_span(&rows.spans, (TITLE, 0)).expect("a span of the cursor");
    assert_eq!(
        rows.spans[cur].row, row,
        "the cursor on the row of the title"
    );
    assert_eq!(rows.spans[cur].text(), "# zendo");
    assert_eq!(rows.spans[cur].x_of((TITLE, 0)), 0, "the cursor before `#`");
    assert_eq!(
        rows_of_line(&rows, TITLE),
        vec![row],
        "one row holds the title"
    );
    let cur = cursor_span(&rows.spans, (TITLE, 5)).expect("a span of the cursor");
    assert_eq!(rows.spans[cur].row, row, "inside the title, the same row");
}

// NOTE-30, NOTE-32, NOTE-52 (#74): with the cursor in the text of a note with front matter, the
// blank line above the title holds no char of it, and the rows of the blank line, the title and
// the paragraph go in the order of the source.
#[test]
fn the_rows_after_front_matter_go_in_the_order_of_the_source() {
    let rows = rows_of(TEXT, 6, 2);
    in_order(&rows);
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
    let title = rows.line_row(TITLE).expect("the row of the title");
    assert_eq!(rows_of_line(&rows, TITLE), vec![title]);
    assert!(blank < title && title < rows.line_row(6).expect("the row of the paragraph"));
}

// NOTE-30, NOTE-32, NOTE-52 (#74): a blank line above the title, as an enter at the start of the
// title of a note with no front matter makes it: the blank line and the title each have their row
// in the text, and down from the title goes to the blank line under it.
#[test]
fn a_blank_line_above_the_title_keeps_each_line_on_its_row() {
    let rows = rows_of("\n# zendo\n\nThe first paragraph.\n", 1, 0);
    in_order(&rows);
    let row = rows.line_row(1).expect("the row of the title");
    assert_eq!(
        rows.line_row(0),
        Some(HEAD),
        "the blank line is the first row"
    );
    assert_eq!(rows_of_line(&rows, 1), vec![row], "one row holds the title");
    let cur = cursor_span(&rows.spans, (1, 0)).expect("a span of the cursor");
    assert_eq!(
        rows.spans[cur].row, row,
        "the cursor on the row of the title"
    );
    assert_eq!(rows.spans[cur].text(), "# zendo");
    let down = rows.spans.get(cur + 1).expect("a row under the title");
    assert_eq!(
        down.at_x(0),
        (2, 0),
        "down from the title: the blank line under it"
    );
}
