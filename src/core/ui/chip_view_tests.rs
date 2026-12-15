//! The chip window on the screen: the work of a frame follows the size of the window, not the size
//! of its text (BUDGET-1, CLAUDE-49, CLAUDE-50).
use super::{fit_label, wrapped_rows};
use crate::core::app::{ChipMove, ChipView};
use unicode_width::UnicodeWidthStr;

fn view(lines: Vec<String>) -> ChipView {
    ChipView::new(
        "label".into(),
        lines.into_iter().map(|l| (l, false)).collect(),
        1,
    )
}

// BUDGET-1, CLAUDE-50 (W2R-1, W2R-2): a frame takes the rows of the window from the row of the
// scroll, also at a scroll past 65,535 lines; the rows of the height count up to the rows that the
// window can have.
#[test]
fn a_frame_takes_the_rows_that_fill_the_window() {
    let mut v = view((0..90_000).map(|i| format!("line {i}")).collect());
    v.scroll_rows(ChipMove::Rows(70_000), 40);
    let shown: Vec<&str> = v.shown(40, 10).map(|(l, _)| l).collect();
    assert_eq!((shown.len(), shown[0]), (10, "line 70000"));
    assert_eq!(
        wrapped_rows(&v, 40, 12),
        12,
        "the rows count up to the room"
    );
    assert_eq!(
        wrapped_rows(&view(vec!["a".into(), "b".repeat(50)]), 40, 12),
        3,
        "a short text has its rows"
    );
}

// CLAUDE-49 (W2R-11): an empty line is a row of the height of the window.
#[test]
fn an_empty_line_is_a_row_of_the_window() {
    assert_eq!(
        wrapped_rows(
            &view(vec![String::new(), String::new(), "a".into()]),
            40,
            12
        ),
        3
    );
}

// CLAUDE-49 (W2R-11): the window is as wide as its widest line, measured once when the text comes.
#[test]
fn the_width_is_the_widest_line() {
    assert_eq!(
        view(vec!["abc".into(), "a".repeat(10), "abcde".into()]).widest,
        10
    );
    assert_eq!(view(vec!["ж".repeat(1_000_000)]).widest, 1_000_000);
}

// INTER-15, CLAUDE-49 (W2R-10): a label too long for the window is cut with `…` in front of its
// count of lines, so that the count shows; its white space and control chars show as one space.
#[test]
fn a_long_label_keeps_its_count() {
    let long = format!(
        "↩ Read docs/a.md {} · 3 lines",
        "very long title ".repeat(30)
    );
    let fit = fit_label(&long, 40);
    assert!(
        fit.starts_with("↩ Read docs/a.md very")
            && fit.ends_with("… · 3 lines")
            && fit.width() <= 40,
        "{fit}"
    );
    assert_eq!(
        fit_label("↩ Read\tdocs/a.md\n\u{1b}more · 1 line", 80),
        "↩ Read docs/a.md more · 1 line"
    );
    assert_eq!(
        fit_label("a short label", 13),
        "a short label",
        "a label that fits stays"
    );
    assert_eq!(fit_label("label without count", 10), "label wit…");
    assert_eq!(
        fit_label("ab · 12345 lines", 8),
        "ab · 12…",
        "a count wider than the room is cut too"
    );
}

// INTER-15 (W2R-14): a count exactly as wide as the room does not fit with its `…`: the label is
// cut as a whole, and is never wider than its cells.
#[test]
fn a_count_as_wide_as_the_room_is_cut_too() {
    for cells in 8..12 {
        let fit = fit_label("ab · 1 line", cells);
        assert!(fit.width() <= cells, "{fit} at {cells}");
    }
    assert_eq!(fit_label("ab · 1 line", 9), "ab · 1 l…");
}
