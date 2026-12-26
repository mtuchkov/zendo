use super::{caret_line, on_cursor};
use crate::core::shared::theme::THEMES;

/// The text of the caret line of `text` with the caret at the char `col`, `width` columns wide.
fn shown(text: &str, col: usize, width: usize) -> String {
    let line = caret_line(text, col, width, &THEMES[0]);
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

// DOC-32: the caret line of write mode shows each char before the caret: a control char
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

// DOC-32: on the colour of the cursor line, the caret keeps its own colours, so it shows also past
// the end of the line, where it is a space.
#[test]
fn the_caret_keeps_its_colours_on_the_cursor_line() {
    let t = &THEMES[0];
    let line = on_cursor(caret_line("ab", 2, 10, t), 10, t);
    let caret = &line.spans[1];
    assert_eq!(
        (caret.content.as_ref(), caret.style.fg, caret.style.bg),
        (" ", Some(t.bg), Some(t.fg))
    );
}

// DOC-32: on a mark that fills no column, as a combining accent, the caret shows as a space in
// reverse, so it is seen.
#[test]
fn the_caret_on_a_mark_of_no_column_shows_as_a_space() {
    assert_eq!(shown("e\u{301}x", 1, 10), "e x");
}

// DOC-32: in a line one column wide, a wide char under the caret does not fit: the caret shows as
// a space in reverse.
#[test]
fn the_caret_on_a_char_wider_than_the_line_shows_as_a_space() {
    assert_eq!(shown("日", 0, 1), " ");
}
