//! The reader without an app (ADR 0008).
use super::{Reader, drag_text};
use crate::text::boxtable;
use crate::text::rejoin::Cont;
use std::cmp::Ordering;
use zendo_test_support::testing;

fn text() -> Vec<String> {
    [
        "one two  three",
        "",
        "a long second paragraph",
        "its end",
        "",
        "last",
    ]
    .map(String::from)
    .to_vec()
}

// ADR 0008: up and down keep the column that the cursor wants; a short row does not lose it.
#[test]
fn up_and_down_keep_the_wanted_column() {
    let (t, mut r) = (text(), Reader::default());
    r.place(2, 9);
    r.move_rows(&t, 1);
    assert_eq!(r.cursor(), (3, 6), "the last char of the short row");
    r.move_rows(&t, -1);
    assert_eq!(r.cursor(), (2, 9));
    r.move_rows(&t, 100);
    assert_eq!(r.cursor(), (5, 3), "the last row is the limit");
}

// ADR 0008: left and right cross the ends of the rows and stop at the ends of the text.
#[test]
fn left_and_right_cross_the_rows() {
    let (t, mut r) = (text(), Reader::default());
    r.move_col(&t, false);
    assert_eq!(r.cursor(), (0, 0), "nothing before the first char");
    r.place(2, 22);
    r.move_col(&t, true);
    assert_eq!(r.cursor(), (3, 0));
    r.move_col(&t, false);
    assert_eq!(r.cursor(), (2, 22));
    r.place(5, 3);
    r.move_col(&t, true);
    assert_eq!(r.cursor(), (5, 3), "nothing after the last char");
}

// ADR 0008: a word move goes to the start of a word, and counts its moves by one char.
#[test]
fn a_word_move_stops_at_the_start_of_a_word() {
    let (t, mut r) = (text(), Reader::default());
    assert_eq!(r.move_word(&t, true), 4);
    assert_eq!(r.cursor(), (0, 4), "two");
    r.move_word(&t, true);
    assert_eq!(r.cursor(), (0, 9), "three, over two spaces");
    r.move_word(&t, false);
    assert_eq!(r.cursor(), (0, 4));
    r.place(0, 6);
    r.move_word(&t, false);
    assert_eq!(r.cursor(), (0, 4), "the start of this word");
}

// ADR 0008: the selection has its start before its end, and gives the chars between them.
#[test]
fn the_selection_runs_from_the_anchor_to_the_cursor() {
    let (t, mut r) = (text(), Reader::default());
    r.place(3, 2);
    r.select();
    r.place(2, 7);
    r.select();
    assert_eq!(
        r.selection(),
        Some(((2, 7), (3, 2))),
        "a second start does not move the anchor"
    );
    assert_eq!(r.selection_text(&t, &[], &[]), "second paragraph\nits");
    assert_eq!(r.selection_rows(&t, &[]), (2, 3));
    r.toggle_select();
    assert_eq!(r.selection(), None);
}

// ADR 0008: without a selection, the text is the paragraph under the cursor.
#[test]
fn without_a_selection_the_text_is_the_paragraph() {
    let (t, mut r) = (text(), Reader::default());
    r.place(3, 0);
    assert_eq!(r.selection_rows(&t, &[]), (2, 3));
    assert_eq!(
        r.selection_text(&t, &[], &[]),
        "a long second paragraph\nits end"
    );
}

// ADR 0008: the draw keeps the cursor in the text and the cursor in the view.
#[test]
fn the_view_follows_the_cursor() {
    let t: Vec<String> = (0..100).map(|i| format!("row {i}")).collect();
    let mut r = Reader::default();
    r.place(500, 40);
    r.fit(&t, 20);
    assert_eq!(r.cursor(), (99, 5), "the last row and its last char");
    assert_eq!(
        (r.scroll(), r.cursor_y()),
        (80, 19),
        "the view ends with the text"
    );
    r.place(50, 5);
    r.fit(&t, 20);
    assert_eq!(
        (r.scroll(), r.cursor_y()),
        (47, 3),
        "a margin of three rows"
    );
    r.wheel(false, 10);
    assert_eq!((r.row(), r.scroll()), (60, 57));
}

// PANES-73 (issue #91): a press of the mouse on the first or the last rows of the view puts the
// cursor there and keeps the view, also at the next draws; a move of the cursor away from the edge
// does not move the view the other way.
#[test]
fn a_press_keeps_the_view() {
    let t: Vec<String> = (0..100).map(|i| format!("row {i}")).collect();
    let mut r = Reader::default();
    r.set_place(40, 45, 0);
    r.fit(&t, 20);
    for row in [59, 40] {
        r.press(row, 2);
        r.fit(&t, 20);
        r.fit(&t, 20);
        assert_eq!(
            (r.cursor(), r.scroll()),
            ((row, 2), 40),
            "a press on row {row}"
        );
    }
    r.move_rows(&t, 1);
    r.fit(&t, 20);
    assert_eq!(
        (r.row(), r.scroll()),
        (41, 40),
        "a move down does not move the view up"
    );
}

/// 100 rows in a view of 20 rows at row 40, after a press on row `row`.
fn pressed(row: usize) -> (Vec<String>, Reader) {
    let t: Vec<String> = (0..100).map(|i| format!("row {i}")).collect();
    let mut r = Reader::default();
    r.set_place(40, 45, 0);
    r.fit(&t, 20);
    r.press(row, 2);
    r.fit(&t, 20);
    (t, r)
}

// PANES-14, PANES-20, PANES-73 (issue #91): after a press on the first or the last row of the
// view, each turn of the wheel moves the view by its rows, in its direction.
#[test]
fn the_wheel_after_a_press_moves_the_view_by_its_rows() {
    for row in [59, 40] {
        let (t, mut r) = pressed(row);
        r.wheel(true, 1);
        r.fit(&t, 20);
        assert_eq!((r.row(), r.scroll()), (row - 1, 39), "up 1 from row {row}");
        r.wheel(false, 3);
        r.fit(&t, 20);
        assert_eq!(
            (r.row(), r.scroll()),
            (row + 2, 42),
            "down 3 from row {row}"
        );
    }
}

// PANES-73 (issue #91): after a press on an edge row, a key moves the view only in the direction
// of the cursor, and the margin comes back when the cursor leaves the rows of the margin.
#[test]
fn a_key_after_a_press_never_moves_the_view_the_other_way() {
    let (t, mut r) = pressed(59);
    let moves = |r: &mut Reader, by: isize| {
        r.move_rows(&t, by);
        r.fit(&t, 20);
        (r.row(), r.scroll())
    };
    assert_eq!(
        moves(&mut r, 1),
        (60, 41),
        "down from the last row: one row"
    );
    assert_eq!(moves(&mut r, -1), (59, 41), "up: the view stays");
    assert_eq!(moves(&mut r, -3), (56, 41), "out of the rows of the margin");
    assert_eq!(moves(&mut r, 1), (57, 41), "inside the view: it stays");
    assert_eq!(moves(&mut r, 1), (58, 42), "down: the margin again");
    let (t, mut r) = pressed(40);
    r.move_rows(&t, -1);
    r.fit(&t, 20);
    assert_eq!(
        (r.row(), r.scroll()),
        (39, 39),
        "up from the first row: one row"
    );
}

// TABS-8 (issue #91): a place that comes back with the cursor on the last rows of the view keeps
// the view, also at the next draws, as a press does (PANES-73).
#[test]
fn a_place_that_comes_back_keeps_the_view() {
    let t: Vec<String> = (0..100).map(|i| format!("row {i}")).collect();
    let mut r = Reader::default();
    r.press(30, 1);
    r.set_place(18, 37, 4);
    r.fit(&t, 20);
    r.fit(&t, 20);
    assert_eq!((r.cursor(), r.scroll()), ((37, 4), 18));
    r.move_rows(&t, -1);
    r.fit(&t, 20);
    assert_eq!(
        (r.row(), r.scroll()),
        (36, 18),
        "a move up does not move the view down"
    );
}

// ADR 0008: after a mode change the cursor keeps its row on the screen, once.
#[test]
fn a_mode_change_keeps_the_screen_row_of_the_cursor() {
    let mut r = Reader::default();
    r.follow(30, 20, 100);
    let y = r.cursor_y();
    r.keep_screen_row();
    r.follow(60, 20, 100);
    assert_eq!((r.cursor_y(), r.scroll()), (y, 60 - y));
    r.follow(70, 20, 100);
    assert_eq!(
        r.cursor_y(),
        16,
        "the next draw follows with the margin again"
    );
}

// ADR 0008: a jump puts the row in the view, with a margin above it.
#[test]
fn a_jump_puts_the_row_in_the_view() {
    let mut a = Reader::default();
    a.place(12, 3);
    a.go_start();
    a.jump(40);
    assert_eq!((a.row(), a.scroll()), (40, 37));
}

// FAIL-1: a scroll past every row, as a broken state can give, follows the cursor with no
// overflow.
#[test]
fn a_scroll_past_the_rows_follows_with_no_overflow() {
    let mut r = Reader::default();
    r.set_place(usize::MAX, 5, 0);
    r.follow(5, 20, 40);
    assert!(r.scroll() <= 5, "{}", r.scroll());
}

/// 200 rows of text, then a table with box borders on the rows 200 to 204, then 400 rows of text.
fn table_far_down() -> Vec<String> {
    let table = [
        "┌─────┬─────┐",
        "│ a   │ b   │",
        "├─────┼─────┤",
        "│ c   │ d   │",
        "└─────┴─────┘",
    ];
    let text = |n: usize| (0..n).map(|i| format!("row {i}"));
    text(200)
        .chain(table.map(String::from))
        .chain(text(400))
        .collect()
}

// PANES-34, PANES-35: a selection that starts in a cell of a table, with the cursor more than the
// reach of a table above or below it, is the selection of the whole rows: the head above the table
// takes the column of the anchor to its top, the head below it to its bottom.
#[test]
fn a_far_cursor_selects_the_table_as_the_whole_rows_do() {
    let t = table_far_down();
    for cursor in [(10, 3), (0, 0), (99, 1), (500, 2), (604, 0)] {
        let mut r = Reader::default();
        r.place(203, 2);
        r.select();
        r.place(cursor.0, cursor.1);
        let whole = boxtable::in_table(&t, (203, 2), cursor, None);
        assert_eq!(r.table(&t), whole, "the cursor at {cursor:?}");
    }
}

// PANES-42: a selection key moves a cursor that is far above or below the table of the anchor by
// one row: no soft stop holds it, and it does not jump to the rows near the table.
#[test]
fn a_far_cursor_moves_by_one_row_out_of_the_table() {
    let t = table_far_down();
    for (from, by) in [(50, -1), (50, 1), (0, 1), (99, -1), (450, -1), (450, 1)] {
        let mut r = Reader::default();
        r.place(203, 2);
        r.select();
        r.place(from, 1);
        let before = r.cursor();
        r.move_rows(&t, by);
        r.soft_stop(
            &t,
            if by < 0 { "select_up" } else { "select_down" },
            before,
            testing::now(),
        );
        assert_eq!(
            r.cursor().0,
            from.saturating_add_signed(by),
            "from the row {from} by {by}"
        );
    }
}

/// Rows that the wrap broke: a list item over three rows, its path cut inside a word, and a
/// paragraph after an empty row; with how each row goes on.
fn wrapped() -> (Vec<String>, Vec<Option<Cont>>) {
    let rows = [
        "• one two ",
        "  three /a/very",
        "  /long.md end",
        "",
        "last row",
    ]
    .map(String::from)
    .to_vec();
    let cont = |above, space| {
        Some(Cont {
            above,
            lead: 2,
            space,
        })
    };
    (rows, vec![None, cont(9, true), cont(15, false), None, None])
}

/// The text of a drag from `anchor` to `head` in the rows of `wrapped`.
fn dragged(anchor: (usize, usize), head: (usize, usize)) -> String {
    let (rows, conts) = wrapped();
    drag_text((&rows, &[] as &[bool], &conts), (anchor, head), false, None)
}

// PANES-70: a drag joins the rows that the wrap broke, also upward; a drag of one row, a drag that
// ends in the lead of a row, one that ends below the last row and one that starts right of the text
// of a row copy the chars that they hold.
#[test]
fn a_drag_joins_the_rows_that_the_wrap_broke() {
    assert_eq!(
        dragged((2, 5), (0, 2)),
        "one two three /a/very/lon",
        "upward"
    );
    assert_eq!(dragged((4, 0), (4, 3)), "last", "one row");
    assert_eq!(dragged((0, 0), (1, 1)), "• one two", "an end in the lead");
    assert_eq!(dragged((4, 0), (9, 0)), "last row", "below the last row");
    assert_eq!(
        dragged((0, 10), (1, 6)),
        "three",
        "a start right of the text"
    );
    assert_eq!(
        dragged((0, 0), (4, 7)),
        "• one two three /a/very/long.md end\n\nlast row"
    );
}

// PANES-70, DOC-19: a drag over the row of an annotation copies no text of it, as the keys do.
#[test]
fn a_drag_copies_no_annotation() {
    let rows = ["first row", "by Ann, 2 days ago", "second row"].map(String::from);
    let (notes, conts) = ([false, true, false], [None; 3]);
    assert_eq!(
        drag_text((&rows, &notes, &conts), ((0, 0), (2, 9)), false, None),
        "first row\nsecond row"
    );
}

// PANES-41 (issue #91): past the last or the first row of the view, a drag from a cell of a table
// takes its column to that row of the view, and not the rows of the table that the view does not
// show.
#[test]
fn a_drag_past_the_view_takes_the_column_to_its_edge() {
    let rows = [
        "intro",
        "┌────┬────┐",
        "│ a  │ b  │",
        "├────┼────┤",
        "│ a1 │ b1 │",
        "│ a2 │ b2 │",
        "│ a3 │ b3 │",
        "└────┴────┘",
    ]
    .map(String::from);
    let conts = [None; 8];
    let drag = |ends, past| drag_text((&rows, &[] as &[bool], &conts), ends, false, past);
    let (below, above) = (Some((Ordering::Greater, 5)), Some((Ordering::Less, 4)));
    assert_eq!(drag(((4, 7), (5, 7)), below), "b1\nb2", "below");
    assert_eq!(drag(((4, 7), (5, 7)), None), "b1\nb", "in the view");
    assert_eq!(
        drag(((4, 7), (4, 10)), below),
        "b1\nb2",
        "below, left of the view: the head on the row above"
    );
    assert_eq!(drag(((5, 8), (4, 8)), above), "b1\nb2", "above");
}

// PANES-13 (issue #91): a drag straight past the edge of the view from plain text copies nothing.
#[test]
fn a_drag_straight_past_the_view_from_plain_text_copies_nothing() {
    let rows = ["one", "two", "three"].map(String::from);
    let below = Some((Ordering::Greater, 2));
    let drag = drag_text(
        (&rows, &[] as &[bool], &[None; 3]),
        ((2, 1), (2, 1)),
        false,
        below,
    );
    assert_eq!(drag, "");
}

// PANES-14, PANES-73 (issue #91): at the top and at the end of the document, the hold of a press
// on the first or the last row ends only when the cursor leaves the rows of the margin, so a turn
// of the wheel moves the view by its rows.
#[test]
fn the_hold_lasts_at_the_ends_of_the_document() {
    let t: Vec<String> = (0..100).map(|i| format!("row {i}")).collect();
    let mut r = Reader::default();
    r.press(0, 0);
    r.fit(&t, 20);
    r.wheel(false, 3);
    r.fit(&t, 20);
    assert_eq!((r.row(), r.scroll()), (3, 3), "down 3 from the first row");
    let mut r = Reader::default();
    r.set_place(80, 95, 0);
    r.fit(&t, 20);
    r.press(99, 0);
    r.fit(&t, 20);
    r.wheel(true, 3);
    r.fit(&t, 20);
    assert_eq!((r.row(), r.scroll()), (96, 77), "up 3 from the last row");
}
