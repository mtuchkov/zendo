//! The chip window on the screen: the work of a frame follows the size of the window, not the size
//! of its text (BUDGET-1, CLAUDE-50).
use super::*;
use crate::core::app::ChipView;

fn view(lines: Vec<String>, scroll: usize) -> ChipView {
    ChipView { scroll, ..ChipView::new("label".into(), lines.into_iter().map(|l| (l, false)).collect(), 1) }
}

// BUDGET-1, CLAUDE-50 (W2R-1, W2R-2): a frame takes the lines of the window from the line of the
// scroll, as many as fill it, also at a scroll past 65,535 lines; the rows of the height count up
// to the rows that the window can have.
#[test]
fn a_frame_takes_the_lines_that_fill_the_window() {
    let v = view((0..90_000).map(|i| format!("line {i}")).collect(), 70_000);
    let shown: Vec<&str> = shown_lines(&v, 40, 10).map(|(l, _)| l).collect();
    assert_eq!((shown.len(), shown[0]), (10, "line 70000"));
    assert_eq!(wrapped_rows(&v, 40, 12), 12, "the rows count up to the room");
    assert_eq!(wrapped_rows(&view(vec!["a".into(), "b".repeat(50)], 0), 40, 12), 3, "a short text has its rows");
}

// BUDGET-1 (W2R-1): a line longer than the window can show goes to the frame cut to the chars of
// the window, and the width of each line is measured once, when the text comes.
#[test]
fn a_frame_cuts_a_long_line_to_the_window() {
    let v = view(vec!["ж".repeat(1_000_000)], 0);
    assert_eq!(v.widest, 1_000_000);
    let shown: Vec<&str> = shown_lines(&v, 40, 10).map(|(l, _)| l).collect();
    assert_eq!(shown.iter().map(|l| l.chars().count()).collect::<Vec<_>>(), [400]);
}
