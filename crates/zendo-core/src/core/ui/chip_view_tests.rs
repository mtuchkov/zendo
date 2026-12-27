//! The label of the chip window on the screen (INTER-15, CLAUDE-49).
use super::fit_label;
use unicode_width::UnicodeWidthStr;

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
