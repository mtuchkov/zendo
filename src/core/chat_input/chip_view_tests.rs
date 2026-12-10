use super::*;
use std::time::{Duration, Instant};

// CLAUDE-48: two clicks on one chip within DOUBLE_CLICK are a double-click; a click on another
// chip, or a late one, starts again.
#[test]
fn two_clicks_on_one_chip_are_a_double_click() {
    let mut c = Composer::default();
    let t0 = Instant::now();
    assert!(!c.double_click("⟦a⟧", t0));
    assert!(c.double_click("⟦a⟧", t0 + Duration::from_millis(200)));
    assert!(!c.double_click("⟦a⟧", t0 + Duration::from_millis(300)), "a third click starts again");
    assert!(!c.double_click("⟦b⟧", t0 + Duration::from_millis(400)), "another chip");
    assert!(!c.double_click("⟦b⟧", t0 + Duration::from_secs(2)), "too late");
}

// CLAUDE-48: the text of a text chip: the quoted lines without `> `, the other lines dim.
#[test]
fn a_context_shows_its_quote_plain_and_its_source_dim() {
    let lines = context_lines("Text from this chat:\n> one\n> two");
    assert_eq!(lines, [("Text from this chat:".to_string(), true), ("one".into(), false), ("two".into(), false)]);
}

// CLAUDE-48 (issue #107): the cells of a table, with a tab between them (PANES-40), show in
// columns: the screen draws no tab, so the cells of a row would run into one another.
#[test]
fn the_cells_of_a_table_show_in_columns() {
    let lines = context_lines("Selected text from a.md (about lines 7–9):\n> Name\tWhat\n> a1\tb1\n> a22\tb2\n> after");
    let text: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(text, ["Selected text from a.md (about lines 7–9):", "Name  What", "a1    b1", "a22   b2", "after"]);
}

// CLAUDE-48: a wide char takes two cells of its column; an empty cell keeps its column.
#[test]
fn a_column_is_as_wide_as_its_widest_cell_on_the_screen() {
    let lines = context_lines("> 日本\tx\n> \ty\n> a\tb\tc");
    let text: Vec<&str> = lines.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(text, ["日本  x", "      y", "a     b  c"]);
}
