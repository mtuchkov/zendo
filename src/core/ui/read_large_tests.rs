use super::caret_line;
use crate::core::ui::theme::THEMES;

/// The text of the caret line of `text` with the caret at the char `col`, `width` columns wide.
fn shown(text: &str, col: usize, width: usize) -> String {
    let line = caret_line(text, col, width, &THEMES[0]);
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

// DOC-32, DOC-34: the caret line of write mode shows each char before the caret: a control char
// fills one column as a space, as in the other rows, so an escape or a bare carriage return takes
// no char before the caret away.
#[test]
fn a_control_char_before_the_caret_fills_one_column() {
    assert_eq!(shown("a\x1bb", 3, 10), "a b ");
    assert_eq!(shown("50%\r100%", 8, 12), "50% 100% ");
}

// DOC-32: with too little room, the caret line starts at the first char that lets the caret show,
// a control char counting one column.
#[test]
fn a_caret_line_with_control_chars_scrolls_by_their_columns() {
    assert_eq!(shown("ab\x1bcd", 5, 4), " cd ");
}

// DOC-32: a wide char under the caret fills two columns: the caret line starts far enough to the
// right that the caret and the chars before it fit, so the caret shows.
#[test]
fn a_wide_char_under_the_caret_fits_in_the_line() {
    assert_eq!(shown("abc日", 3, 4), "bc日");
    assert_eq!(shown("ab日", 2, 2), "日");
}
