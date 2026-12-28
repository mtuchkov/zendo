//! The reader without an app (ADR 0008).
use super::{Reader, drag_places, drag_text};
use crate::text::boxtable;
use crate::text::rejoin::Cont;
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
        let whole = boxtable::in_table(&t, (203, 2), cursor);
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
    drag_text((&rows, &[] as &[bool], &conts), anchor, head, false)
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
        drag_text((&rows, &notes, &conts), (0, 0), (2, 9), false),
        "first row\nsecond row"
    );
}

// DOC-19, NOTE-18: an end of a drag on the row of an annotation goes into the drag, to the text
// next to the annotation, at either end and in either direction; an end on a row of text stays.
#[test]
fn the_places_of_a_drag_keep_out_of_annotations() {
    let rows = ["first row", "by Ann", "second row", "by Bob", "third"].map(String::from);
    let notes = [false, true, false, true, false];
    let places = |a, h| drag_places((&rows, &notes), a, h, false);
    assert_eq!(
        places((0, 2), (1, 3)),
        ((0, 2), (0, 9)),
        "an end on an annotation"
    );
    assert_eq!(places((3, 1), (0, 2)), ((2, 10), (0, 2)), "upward");
    assert_eq!(
        places((1, 4), (2, 3)),
        ((2, 0), (2, 3)),
        "a start on an annotation"
    );
    assert_eq!(places((0, 1), (4, 2)), ((0, 1), (4, 2)), "ends on text");
}

// PANES-41, NOTE-18: a drag from a cell of a table to below or above the table keeps its start,
// and its end stops at the table, so a key right after the drag acts on the rows of the table.
#[test]
fn the_end_of_a_drag_out_of_a_table_stops_at_the_table() {
    let rows = [
        "Before.",
        "┌──────┬─────────┐",
        "│ Name │ keep it │",
        "│ Path │ folder  │",
        "└──────┴─────────┘",
        "After.",
    ]
    .map(String::from);
    let notes = [false; 6];
    let places = |a, h| drag_places((&rows, &notes), a, h, false);
    let (anchor, below) = places((2, 9), (5, 1));
    assert_eq!(anchor, (2, 9), "the start stays");
    assert!((2..=4).contains(&below.0), "below: {below:?}");
    let (_, above) = places((2, 9), (0, 1));
    assert!((1..=2).contains(&above.0), "above: {above:?}");
}
