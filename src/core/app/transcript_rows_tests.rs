//! The transcript in the rows of the items of a thread: the cursor, the selection and the keys
//! cross the items.
use super::*;
use crate::core::app::shown::tests::{later, shown, numbered, work, lazy, named};

// CLAUDE-29, PANES-51, BUDGET-1: the cursor and a selection cross the items: the text of a
// selection joins the rows of three items (75, 76, 77 at rows 300 to 310), and only the items of
// the selection render.
#[test]
fn a_selection_crosses_the_items() {
    let rows = numbered(200, 3);
    let mut x = Transcript::default();
    x.show_rows(rows);
    x.place(301, 5);
    x.enter_at(301, 5);
    x.drag_to(309, 3);
    let (text, made, _) = work(|| x.text());
    assert_eq!(text, "75 row 1\nitem 75 row 2\n\nitem 76 row 0\nitem 76 row 1\nitem 76 row 2\n\nitem 77 row 0\nitem", "{:?}", x.selection());
    assert!(made <= 3, "only the items of the selection: {made}");
    assert_eq!(x.marked(None, 300), None);
    assert_eq!(x.marked(None, 301), Some((5, 13)));
    assert_eq!(x.marked(None, 303), Some((0, 1)), "an empty row of the selection");
    assert_eq!(x.marked(None, 309), Some((0, 4)));
    x.move_rows(10);
    assert_eq!(x.cursor().0, 319, "the cursor moves on into the next items");
}

// PANES-34: a selection in a table of an item keeps to the column of the table, as in a
// transcript of one block.
#[test]
fn a_selection_in_a_table_of_an_item_keeps_to_the_column() {
    let table = ["Here:", "┌──────┬──────────┐", "│ Name │ Value    │", "├──────┼──────────┤", "│ a    │ first    │", "│      │ wrapped  │", "└──────┴──────────┘", "Done."];
    let rows = shown(vec![later(vec!["before".into()]), later(table.map(String::from).to_vec()), later(vec!["after".into()])], &[]);
    let mut x = Transcript::default();
    x.show_rows(rows);
    x.place(6, 9);
    x.enter_at(6, 9);
    x.drag_to(11, 30);
    assert_eq!(x.text(), "first\nwrapped", "the end stays in the table");
    let t = x.table();
    assert_eq!(x.marked(t.as_ref(), 6), Some((9, 18)));
    assert_eq!(x.marked(t.as_ref(), 8), None, "the border is not selected");
    assert_eq!(x.marked(t.as_ref(), 0), None, "a row of another item");
    assert_eq!(x.marked(t.as_ref(), 12), None);
}

// CLAUDE-29, PANES-42: the selection keys move the cursor on out of the item of the anchor, row by
// row; also from an item with a table, through the table and into the next item.
#[test]
fn the_selection_keys_cross_the_items() {
    let now = std::time::Instant::now();
    let mut x = Transcript::default();
    x.show_rows(numbered(10, 3));
    x.place(1, 0);
    (0..8).for_each(|_| assert!(x.key("select_down", 10, now)));
    assert_eq!(x.cursor(), (9, 0), "eight rows down, through item 1 into item 2");
    assert!(x.text().ends_with("item 1 row 2\n\nitem 2 row 0\ni"), "{}", x.text());
    let table = ["Here:", "┌──────┬──────────┐", "│ a    │ first    │", "└──────┴──────────┘", "Done."];
    let rows = shown(vec![later(table.map(String::from).to_vec()), later(vec!["next one".into(), "next two".into()])], &[]);
    let mut x = Transcript::default();
    x.show_rows(rows);
    x.place(0, 0);
    for i in 0..7 {
        x.key("select_down", 10, now + std::time::Duration::from_millis(100 * i));
    }
    assert_eq!(x.cursor().0, 7, "through the table into the last row of the next item");
}

// PANES-46, PANES-50 (review W45-7): the press of the mouse keeps its row through a count that
// arrives above it: a drag after it starts the selection on the row that was pressed.
#[test]
fn the_press_keeps_its_row_through_a_count() {
    let mut x = Transcript::default();
    x.show_rows(shown(vec![later(named("a", 2)), lazy(1, false, named("b", 6)), later(named("c", 4))], &[]));
    x.enter_at(6, 2);
    assert_eq!(x.row_text(6), "c 1");
    assert!(x.settle(3..4), "item b has six rows, not one");
    assert_eq!((x.cursor(), x.row_text(11).as_str()), ((11, 2), "c 1"), "the cursor follows its row");
    x.drag_to(12, 1);
    assert_eq!(x.selection(), Some(((11, 2), (12, 1))), "the selection starts at the press");
    assert_eq!(x.text(), "1\nc");
}
