//! The answers of the editor about the selection of read mode, without an app (COMP-2, COMP-4).
use crate::core::docs::editing::editor::Writer;
use crate::core::docs::editing::editor::read::tests::writer_of;
use crate::core::docs::editing::editor::read::{Msg, update};
use crate::core::times;

/// The rows `one two`, an empty row and `three`, of the key 1, with the rows 0 to 2 selected.
fn selected() -> Writer {
    let mut w = writer_of(&["one two", "", "three"]);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 0, col: 0 }, now);
    update(&mut w, Msg::Select, now);
    update(&mut w, Msg::MoveRows { by: 2 }, now);
    w
}

// COMP-2, NOTE-19, FIND-19: the selection of read mode gives its rows, its text and the query of
// the find panel from the rows of the key; a new line goes before a row that starts a source line.
#[test]
fn the_editor_tells_its_selection_of_read_mode() {
    let w = selected();
    let key = Some(1);
    assert_eq!(w.read_selection_rows(key), (0, 2));
    assert_eq!(
        w.read_selection_text(key),
        "one two\n\nt",
        "to the char of the cursor"
    );
    let seed = w.read_seed(key);
    assert!(seed.starts_with("one two\n"), "{seed:?}");
    assert!(!w.read_selects_in_table(key));
}

// COMP-2: rows of another key are no rows: the selection gives no text.
#[test]
fn rows_of_another_key_are_no_rows() {
    let w = selected();
    assert_eq!(w.read_seed(Some(2)), "");
    assert_eq!(w.read_seed(None), "");
    assert!(w.read_selection_text(Some(2)).is_empty());
}

// COMP-2: the source lines of the rows `a` to `b` skip a title and an empty line that share the
// first row.
#[test]
fn the_editor_tells_the_source_lines_of_rows() {
    let w = selected();
    let src: Vec<String> = ["one two", "", "three"].map(String::from).to_vec();
    assert_eq!(w.read_source_lines(Some(1), &src, (0, 2)), (0, 2));
    assert_eq!(w.read_source_lines(Some(1), &src, (2, 2)), (2, 2));
    assert_eq!(w.read_source_lines(None, &src, (0, 2)), (0, 0), "no rows");
}

// COMP-2, DOC-19: a row, the row of a source line, an annotation and the head rows are answers of
// the rows of the key; rows of another key are none.
#[test]
fn the_editor_tells_the_rows_of_its_read_view() {
    let w = writer_of(&["one two", "", "three"]);
    let key = Some(1);
    assert_eq!(w.read_row_text(key, 2), Some("three"));
    assert_eq!(w.read_row_of_line(key, 2), Some(2));
    assert!(!w.read_row_is_note(key, 0));
    assert_eq!(w.read_head_rows(key), 0);
    assert_eq!(
        (w.read_row_text(Some(2), 0), w.read_row_of_line(None, 0)),
        (None, None)
    );
}

// PANES-70, FIND-19: a path that the wrap cut joins whole in the text of the selection, and the
// query of the find panel keeps FIND-19: a space before each row that only wraps the line.
#[test]
fn the_text_joins_a_cut_path_and_the_query_keeps_its_space() {
    let path = format!("/{}/file.md", "a-folder".repeat(8));
    let mut w = writer_of(&[&format!("see {path} end")]);
    let now = times::now().instant;
    update(&mut w, Msg::Place { row: 0, col: 0 }, now);
    update(&mut w, Msg::Select, now);
    update(&mut w, Msg::MoveRows { by: 2 }, now);
    let key = Some(1);
    let row = |r: usize| w.read_row_text(key, r).unwrap_or_default().to_string();
    assert_eq!(row(0).trim_end(), "see", "the path starts on the next row");
    let (cut, next) = (row(1), row(2));
    assert!(path.starts_with(&cut) && !cut.is_empty(), "{cut:?}");
    let first = next.chars().next().unwrap_or_default();
    assert_eq!(w.read_selection_text(key), format!("see {cut}{first}"));
    assert_eq!(w.read_seed(key), format!("see {cut} {first}"));
}
