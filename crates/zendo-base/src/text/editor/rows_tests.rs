//! The soft wrap keeps the ranges that its caller names on one row (CLAUDE-70).
use super::{wrap_line, wrap_line_kept};
use crate::text::editor::Editor;

/// The ranges of `⟦…⟧` in a line, in chars: the chips of the chat input in their simplest form.
fn marked(line: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let opens = chars.iter().enumerate().filter(|(_, c)| **c == '⟦');
    opens
        .filter_map(|(a, _)| {
            let b = chars[a..].iter().position(|c| *c == '⟧')?;
            Some((a, a + b + 1))
        })
        .collect()
}

/// The text of each row of `line`.
fn texts(line: &str, rows: &[(usize, usize)]) -> Vec<String> {
    rows.iter()
        .map(|(a, b)| line.chars().skip(*a).take(b - a).collect())
        .collect()
}

// CLAUDE-70: a kept range that does not fit the rest of a row starts the next row whole; the
// spaces in it are no breaks.
#[test]
fn a_kept_range_moves_whole_to_the_next_row() {
    let line = "aaaa bb ⟦c d e⟧ f";
    assert_eq!(
        texts(line, &wrap_line(line, 12)),
        ["aaaa bb ⟦c ", "d e⟧ f"],
        "the plain wrap breaks in the range"
    );
    assert_eq!(
        texts(line, &wrap_line_kept(line, 12, &marked(line))),
        ["aaaa bb ", "⟦c d e⟧ f"]
    );
}

// CLAUDE-70: a row breaks at the edge of a kept range also with no space before it, as after a
// long word that the wrap cut.
#[test]
fn a_kept_range_after_a_long_word_starts_its_own_row() {
    let line = "xxxxxxxxxxxxxx⟦ab cd⟧";
    assert_eq!(
        texts(line, &wrap_line_kept(line, 10, &marked(line))),
        ["xxxxxxxxxx", "xxxx", "⟦ab cd⟧"]
    );
}

// CLAUDE-70: a kept range wider than a whole row is cut where the row is full, as a long word is.
#[test]
fn a_kept_range_wider_than_a_row_is_cut() {
    let line = "⟦abcdefghijkl⟧";
    assert_eq!(
        texts(line, &wrap_line_kept(line, 6, &marked(line))),
        ["⟦abcde", "fghijk", "l⟧"]
    );
}

// CLAUDE-70, HISTORY-5: the cursor, the moves up and down and the edges of the input use the rows
// that keep the ranges whole.
#[test]
fn the_cursor_moves_in_the_rows_that_keep_the_ranges() {
    let mut e = Editor::new("aaaa bb ⟦c d e⟧ f");
    let rows: Vec<(usize, usize)> = e
        .segments_kept(12, marked)
        .iter()
        .map(|s| (s.start, s.end))
        .collect();
    assert_eq!(rows, [(0, 8), (8, 17)]);
    e.end();
    assert_eq!(e.cursor_visual(&e.segments_kept(12, marked), 12), (1, 9));
    assert!(e.on_edge_kept(1, 12, marked) && !e.on_edge_kept(-1, 12, marked));
    e.vertical_kept(-1, 12, marked);
    assert_eq!((e.row, e.col), (0, 7), "the last char of the row above");
    e.home();
    e.vertical_kept(1, 12, marked);
    assert_eq!((e.row, e.col), (0, 8), "the start of the chip");
}
