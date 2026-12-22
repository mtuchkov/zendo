use super::{ChipMove, ChipView, Composer, context_lines};
use std::time::{Duration, Instant};

// CLAUDE-48: two clicks on one chip within DOUBLE_CLICK are a double-click; a click on another
// chip, or a late one, starts again.
#[test]
fn two_clicks_on_one_chip_are_a_double_click() {
    let mut c = Composer::default();
    let t0 = Instant::now();
    assert!(!c.double_click("⟦a⟧", t0));
    assert!(c.double_click("⟦a⟧", t0 + Duration::from_millis(200)));
    assert!(
        !c.double_click("⟦a⟧", t0 + Duration::from_millis(300)),
        "a third click starts again"
    );
    assert!(
        !c.double_click("⟦b⟧", t0 + Duration::from_millis(400)),
        "another chip"
    );
    assert!(
        !c.double_click("⟦b⟧", t0 + Duration::from_secs(2)),
        "too late"
    );
}

// CLAUDE-48: the text of a text chip: the quoted lines without `> `, the other lines dim.
#[test]
fn a_context_shows_its_quote_plain_and_its_source_dim() {
    let lines = context_lines("Text from this chat:\n> one\n> two");
    assert_eq!(
        lines,
        [
            ("Text from this chat:".to_string(), true),
            ("one".into(), false),
            ("two".into(), false)
        ]
    );
}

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
    assert_eq!(v.wrapped_rows(40, 12), 12, "the rows count up to the room");
    assert_eq!(
        view(vec!["a".into(), "b".repeat(50)]).wrapped_rows(40, 12),
        3,
        "a short text has its rows"
    );
}

// CLAUDE-49 (W2R-11): an empty line is a row of the height of the window.
#[test]
fn an_empty_line_is_a_row_of_the_window() {
    assert_eq!(
        view(vec![String::new(), String::new(), "a".into()]).wrapped_rows(40, 12),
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
