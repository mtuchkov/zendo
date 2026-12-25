use super::{ChipMove, ChipView, Composer, context_lines};
use std::time::Duration;
use zendo_test_support::testing;

// CLAUDE-48: two clicks on one chip within DOUBLE_CLICK are a double-click; a click on another
// chip, or a late one, starts again.
#[test]
fn two_clicks_on_one_chip_are_a_double_click() {
    let mut c = Composer::default();
    let t0 = testing::now();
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

// CLAUDE-48 (issue #107): the cells of a table, with a tab between them (PANES-40), show in
// columns: the screen draws no tab, so the cells of a row would run into one another.
#[test]
fn the_cells_of_a_table_show_in_columns() {
    let lines = context_lines(
        "Selected text from a.md (about lines 7–9):\n> Name\tWhat\n> a1\tb1\n> a22\tb2\n> after",
    );
    let text: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        text,
        [
            "Selected text from a.md (about lines 7–9):",
            "Name  What",
            "a1    b1",
            "a22   b2",
            "after"
        ]
    );
}

// CLAUDE-48: a wide char takes two cells of its column; an empty cell keeps its column.
#[test]
fn a_column_is_as_wide_as_its_widest_cell_on_the_screen() {
    let lines = context_lines("> 日本\tx\n> \ty\n> a\tb\tc");
    let text: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(text, ["日本  x", "      y", "a     b  c"]);
}

// CLAUDE-48: tab-indented code (Go, a Makefile) is no table: its leading tabs are indentation
// of a fixed width, so its nesting shows.
#[test]
fn the_leading_tabs_of_code_are_its_indentation() {
    let lines = context_lines(
        "Text that the user pasted:\n> if err != nil {\n> \tlog.Println(err)\n> \tif retry {\n> \t\treturn err\n> \t}\n> }",
    );
    let text: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        text,
        [
            "Text that the user pasted:",
            "if err != nil {",
            "    log.Println(err)",
            "    if retry {",
            "        return err",
            "    }",
            "}"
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
