//! The transcript in the rows of the items of a thread: the cursor, the selection and the keys
//! cross the items.
use super::{Shown, Transcript};
use crate::core::agent::conversation::transcript::shown::tests::{W, block, laid, numbered};
use crate::core::agent::conversation::transcript::{Frozen, FrozenMsg};
use crate::core::shared::Item;
use std::time::Duration;
use zendo_test_support::testing;

fn shown(f: &Frozen) -> Shown<'_> {
    Shown::new(f.laid(), f.items(), &[], None).laying()
}

// CLAUDE-29, PANES-51, PANES-70: the cursor and a selection cross the items: the text of a
// selection joins the rows of three items (75, 76, 77 at rows 300 to 310), and the rows that the
// wrap broke at a space join with that space.
#[test]
fn a_selection_crosses_the_items() {
    let f = numbered(200, 3);
    let r = shown(&f);
    let mut x = Transcript::default();
    x.show_rows(&r);
    x.enter_at(301, 5);
    x.drag_to(309, 3);
    assert_eq!(
        x.text(&r),
        "00001 ..i7500002\n\n..i7600000 ..i7600001 ..i7600002\n\n..i7700000 ..i7",
        "{:?}",
        x.selection()
    );
    assert_eq!(x.marked(None, 300, &r), None);
    assert_eq!(x.marked(None, 301, &r), Some((5, 10)));
    assert_eq!(
        x.marked(None, 303, &r),
        Some((0, 1)),
        "an empty row of the selection"
    );
    assert_eq!(x.marked(None, 309, &r), Some((0, 4)));
    x.move_rows(10, &r);
    assert_eq!(x.cursor().0, 319, "the cursor moves on into the next items");
}

/// A message of the agent with a table of two columns whose second cell wraps, between two items.
fn with_table() -> Frozen {
    let table = Item::Agent(
        "Here:\n\n| Name | Value |\n| ---- | ----- |\n| a | first wrapped |\n\nDone.".into(),
    );
    Frozen::laid_by(
        [block("b", 1), table, block("c", 1)].into_iter().collect(),
        22,
        usize::MAX / 2,
    )
}

// PANES-34: a selection in a table of an item keeps to the column of the table, as in a transcript
// of one block.
#[test]
fn a_selection_in_a_table_of_an_item_keeps_to_the_column() {
    let f = with_table();
    let r = shown(&f);
    let row = (0..r.len())
        .find(|&i| r.text(i).is_some_and(|t| t.contains("first")))
        .expect("the row of the cell");
    let col = r.text(row).unwrap().chars().position(|c| c == 'f').unwrap();
    assert!(
        r.text(row + 1).is_some_and(|t| t.contains("wrapped")),
        "the cell wraps: {:?}",
        r.texts()
    );
    let mut x = Transcript::default();
    x.show_rows(&r);
    x.enter_at(row, col);
    x.drag_to(f.laid().first(2) - 2, 30);
    assert_eq!(x.text(&r), "first\nwrapped", "the end stays in the table");
    let t = x.table(&r);
    assert_eq!(x.marked(t.as_ref(), row, &r).map(|(a, _)| a), Some(col));
    assert_eq!(
        x.marked(t.as_ref(), row - 1, &r),
        None,
        "the border is not selected"
    );
    assert_eq!(x.marked(t.as_ref(), 0, &r), None, "a row of another item");
    assert_eq!(x.marked(t.as_ref(), f.laid().first(2), &r), None);
}

// CLAUDE-29, PANES-42: the selection keys move the cursor on out of the item of the anchor, row by
// row; also from an item with a table, through the table and into the next item.
#[test]
fn the_selection_keys_cross_the_items() {
    let now = testing::now();
    let f = numbered(10, 3);
    let r = shown(&f);
    let mut x = Transcript::default();
    x.show_rows(&r);
    x.place(1, 0);
    (0..8).for_each(|_| assert!(x.key("select_down", 10, now, &r)));
    assert_eq!(
        x.cursor(),
        (9, 0),
        "eight rows down, through item 1 into item 2"
    );
    assert!(
        x.text(&r).ends_with("..i100002\n\n...i200000 ."),
        "{}",
        x.text(&r)
    );
    let f = with_table();
    let r = shown(&f);
    let last = f.laid().first(3) - 2;
    let mut x = Transcript::default();
    x.show_rows(&r);
    x.place(f.laid().first(1), 0);
    for i in 0..(last - f.laid().first(1)) as u64 {
        x.key("select_down", 10, now + Duration::from_millis(100 * i), &r);
    }
    assert_eq!(
        x.cursor().0,
        last,
        "through the table into the last row of the next item"
    );
}

// PANES-46, PANES-50 (review W45-7): the press of the mouse keeps its row through a count that
// arrives above it: a drag after it starts the selection on the row that was pressed.
#[test]
fn the_press_keeps_its_row_through_a_count() {
    let mut f = Frozen::laid_by(
        [block("a", 2), block("b", 6), block("c", 4)]
            .into_iter()
            .collect(),
        W,
        0,
    );
    f.update(FrozenMsg::Settle(0..1));
    assert_eq!(f.laid().first(2), 11, "item b has a guess of seven rows");
    let mut x = Transcript::default();
    x.show_rows(&shown(&f));
    x.enter_at(12, 2);
    assert_eq!(x.row_text(12, &shown(&f)).trim_end(), "....c00001");
    let places = x.places(&shown(&f));
    assert!(
        f.update(FrozenMsg::Settle(3..4)),
        "item b has six rows, not seven"
    );
    x.put(places, &shown(&f));
    let r = shown(&f);
    assert_eq!(
        (x.cursor(), x.row_text(11, &r).trim_end()),
        ((11, 2), "....c00001"),
        "the cursor follows its row"
    );
    x.drag_to(12, 1);
    assert_eq!(
        x.selection(),
        Some(((11, 2), (12, 1))),
        "the selection starts at the press"
    );
    assert_eq!(
        x.text(&r),
        "..c00001 ..",
        "the wrap broke the row at a space (PANES-70)"
    );
}

#[test]
fn the_rows_of_the_tests_are_their_layout() {
    let f = laid(vec![block("a", 2)]);
    assert_eq!(
        shown(&f)
            .texts()
            .iter()
            .map(|t| t.trim_end())
            .collect::<Vec<_>>(),
        ["....a00000", "....a00001", ""]
    );
}

// CLAUDE-70, PANES-70 (review B-4): a selection of a message whose chip moved to the next row
// copies the words after the chip whole, at each width of the chat.
#[test]
fn a_selection_after_a_moved_chip_copies_the_words_whole() {
    let message = "ask about it ⟦one two⟧ and more more more words here";
    for w in 16..=30 {
        let items = [Item::User(message.into())].into_iter().collect();
        let f = Frozen::laid_by(items, w, 1 << 20);
        let r = shown(&f);
        let mut x = Transcript::default();
        x.show_rows(&r);
        x.enter_at(0, 0);
        x.drag_to(r.len() - 1, w);
        let text = x.text(&r);
        let words: Vec<&str> = text.split([' ', '\n']).filter(|s| !s.is_empty()).collect();
        let copy = words.join(" ");
        assert!(
            copy.ends_with("one\u{a0}two and more more more words here"),
            "{copy:?} at the width {w}"
        );
    }
}
