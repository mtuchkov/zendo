//! The rows of the transcript as the rows of its items (VIEW-4, VIEW-6, BUDGET-1).
use super::*;
use crate::core::app::Transcript;
use std::cell::RefCell;

/// An item whose rows are `rows`, made when a draw or the cursor needs them.
fn later(rows: Vec<String>) -> Rc<Part> {
    Rc::new(Part::later(rows.len(), move || ItemRows { lines: rows.iter().cloned().map(Line::raw).collect(), ..Default::default() }))
}

/// The rows of items, each with the empty row after it, then the rows `after`. The sums start
/// below zero, as after items that went before the first one: the rows count from the first item.
fn shown(mut items: Vec<Rc<Part>>, after: &[&str]) -> Shown {
    let first = (!items.is_empty()).then(|| items.remove(0));
    let mut laid: Laid = items.into_iter().collect();
    first.into_iter().for_each(|p| laid.push_front(p));
    Shown::new(Rc::new(RefCell::new(laid)), after.iter().map(|s| Line::raw(s.to_string())).collect())
}

/// `n` items of `rows` rows each: `item i row k`.
fn numbered(n: usize, rows: usize) -> Shown {
    shown((0..n).map(|i| later((0..rows).map(|k| format!("item {i} row {k}")).collect())).collect(), &["the end"])
}

/// The items that rendered and the rows that windows copied during `f`.
fn work<R>(f: impl FnOnce() -> R) -> (R, usize, usize) {
    let (made, copied) = (items_made(), rows_copied());
    let r = f();
    (r, items_made() - made, rows_copied() - copied)
}

// VIEW-4, VIEW-6, BUDGET-1: a window renders only the items with a row in it and copies only its
// rows; the rows of the transcript stay those of all items with an empty row after each.
#[test]
fn a_window_renders_only_its_items_and_copies_only_its_rows() {
    let rows = numbered(100, 10);
    assert_eq!(rows.len(), 100 * 11 + 1, "the rows of the items, an empty row after each, and the end");
    let (window, made, copied) = work(|| rows.window(500..520));
    assert_eq!((made, copied), (3, 20), "items 45, 46 and 47; the 20 rows of the window");
    let texts: Vec<String> = window.lines.iter().map(|l| l.to_string()).collect();
    assert_eq!(texts[0], "item 45 row 5");
    assert_eq!(texts[5], "", "the empty row after item 45");
    assert_eq!(texts[6], "item 46 row 0");
    assert_eq!(texts[19], "item 47 row 2");
    let (_, made, _) = work(|| rows.window(500..520));
    assert_eq!(made, 0, "the items keep their rows");
    let (end, made, _) = work(|| rows.window(1095..2000));
    assert_eq!(made, 1, "only the last item");
    assert_eq!(end.lines.last().map(|l| l.to_string()).as_deref(), Some("the end"), "the rows after the items");
    let (text, made, _) = work(|| rows.text(733));
    assert_eq!((text.as_deref(), made), (Some("item 66 row 7"), 1), "a row renders only its item");
}

// INTER-2, VIEW-6: the shell blocks, the steps and the chips of a window are in rows of the
// transcript, and a step names its item; a row finds its step and its block by its item.
#[test]
fn the_places_of_a_window_are_in_rows_of_the_transcript() {
    let item = |i: usize| {
        let rows = ItemRows {
            lines: (0..4).map(|k| Line::raw(format!("{i}.{k}"))).collect(),
            blocks: vec![(1, 3, format!("make {i}"))],
            steps: vec![(2, Some(i))],
            chips: vec![(0, 3, 4, format!("chip {i}"))],
        };
        Rc::new(Part::made(move || rows.clone()))
    };
    let rows = shown((0..6).map(item).collect(), &[]);
    let window = rows.window(10..20);
    assert_eq!(window.blocks, vec![(11, 13, "make 2".to_string()), (16, 18, "make 3".to_string())], "blocks that start in the window");
    assert_eq!(window.steps, vec![(12, 2, Some(2)), (17, 3, Some(3))]);
    assert_eq!(window.chips, vec![(10, 3, 4, "chip 2".to_string()), (15, 3, 4, "chip 3".to_string())]);
    assert_eq!(rows.step_at(22), Some((4, Some(4))), "the step of item 4");
    assert_eq!(rows.step_at(23), None);
    assert_eq!(rows.block_at(27).as_deref(), Some("make 5"));
    assert_eq!(rows.block_at(29), None, "the empty row after an item");
    assert_eq!(rows.blocks_in(0..30).len(), 6);
}

// PANES-54, BUDGET-1: the last row with text renders the last items only.
#[test]
fn the_last_row_with_text_renders_only_the_last_item() {
    let rows = shown((0..50).map(|i| later(vec![format!("item {i}"), String::new()])).collect(), &[]);
    let (last, made, _) = work(|| rows.last_text());
    assert_eq!((last, made), (49 * 3, 1));
    let blank = shown(vec![later(vec!["text".into()]), later(vec![String::new()])], &[""]);
    assert_eq!(blank.last_text(), 0, "the rows below have no text");
}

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

// VIEW-4, BUDGET-1: `prepare` renders the items of the screen and of a screen above and below it,
// so that a page up or down finds them made, and no other item.
#[test]
fn prepare_renders_the_screen_and_a_screen_around_it() {
    let rows = numbered(100, 10);
    let (_, made, _) = work(|| rows.prepare(500, 20));
    assert_eq!(made, 7, "items 43 to 49: rows 480 to 539");
    let (_, made, _) = work(|| rows.window(480..540));
    assert_eq!(made, 0, "the screens above and below are made");
    let (_, made, _) = work(|| rows.window(470..551));
    assert_eq!(made, 2, "items 42 and 50 were not");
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

// BUDGET-1, VIEW-6: over the limit, the rows used longest ago go first, whatever the order in which
// the items rendered: an item that rendered first and that the last reads used keeps its rows.
#[test]
fn the_limit_drops_the_rows_used_longest_ago_first() {
    use crate::core::app::shown_held::{next_draw, set_spare_rows, trim};
    set_spare_rows(10);
    let part = |name: &str| later((0..8).map(|k| format!("{name} {k}")).collect());
    let (first, second, third) = (part("first"), part("second"), part("third"));
    for p in [&first, &second, &third, &first, &first, &first] {
        next_draw();
        p.rows();
    }
    let made = items_made();
    trim();
    first.rows();
    assert_eq!(items_made() - made, 0, "the item of the last reads kept its rows");
    second.rows();
    third.rows();
    assert_eq!(items_made() - made, 2, "the items used longest ago gave theirs");
}

/// An item of about `guess` rows whose render has the rows `rows`; `counted`: a count of its rows
/// with no render.
fn lazy(guess: usize, counted: bool, rows: Vec<String>) -> Rc<Part> {
    let n = rows.len();
    let counter: Option<Counter> = counted.then(|| Box::new(move || n) as Counter);
    Rc::new(Part::lazy(64, guess, counter, move || ItemRows { lines: rows.iter().cloned().map(Line::raw).collect(), ..Default::default() }))
}

fn named(name: &str, n: usize) -> Vec<String> {
    (0..n).map(|k| format!("{name} {k}")).collect()
}

// VIEW-4, BUDGET-1 (plan W4.5): the count of the rows of an item is a guess until a window settles
// it: the sums then follow the render, the rows above the item stay, the rows below it move, and a
// place keeps its row of its item. Only the items of the window render.
#[test]
fn a_window_settles_the_guesses_of_its_items() {
    let rows = shown(vec![later(named("a", 2)), lazy(3, false, named("b", 6)), lazy(9, true, named("c", 4)), later(named("d", 2))], &["end"]);
    assert_eq!((rows.len(), rows.guesses()), (3 + 4 + 10 + 3 + 1, 2), "the rows of the guesses");
    let (d, a) = (rows.place_of(18), rows.place_of(1));
    let made = items_made();
    assert!(rows.settle(3..5), "the count of item b differed from its guess");
    assert_eq!((items_made() - made, rows.guesses()), (1, 1), "only item b rendered");
    assert_eq!((rows.len(), rows.row_of(d), rows.row_of(a)), (24, 21, 1), "the rows below moved by three, the rows above stayed");
    assert!(!rows.settle(3..5), "the sums have the count");
    assert_eq!(rows.text(8).as_deref(), Some("b 5"), "the last row of item b");
    assert!(rows.settle(10..12), "item c has four rows, not nine");
    assert_eq!(rows.texts(), [named("a", 2), vec![String::new()], named("b", 6), vec![String::new()], named("c", 4), vec![String::new()], named("d", 2), vec![String::new(), "end".into()]].concat());
    assert_eq!(rows.row_of(d), 16, "the place of the row of item d");
}

// VIEW-4, VIEW-6 (plan W4.5, review W42-1): a count of the rows of an item that differs from its
// render is corrected by the render: no row is cut and no row is added, here for a count that is
// too small and one that is too large.
#[test]
fn a_count_that_differs_from_the_render_follows_the_render() {
    let wrong = |count: usize, name: &str, n: usize| {
        let rows = named(name, n);
        Rc::new(Part::later(count, move || ItemRows { lines: rows.iter().cloned().map(Line::raw).collect(), ..Default::default() }))
    };
    let rows = shown(vec![wrong(2, "short", 5), wrong(7, "long", 3), later(named("next", 1))], &[]);
    assert!(rows.settle(0..rows.len()));
    let want = [named("short", 5), vec![String::new()], named("long", 3), vec![String::new()], named("next", 1), vec![String::new()]].concat();
    let window: Vec<String> = rows.window(0..rows.len()).lines.iter().map(|l| l.to_string()).collect();
    assert_eq!((rows.len(), window), (want.len(), want), "each row of the renders, and no other row");
}

// CLAUDE-6, VIEW-4: a place keeps its row when an item goes before the first one, and frozen rows
// keep their sums when the rows that they came from change.
#[test]
fn a_place_follows_an_item_that_goes_in_front_and_frozen_rows_stay() {
    let laid: Laid = [later(named("a", 2)), lazy(1, false, named("b", 3))].into_iter().collect();
    let laid = Rc::new(RefCell::new(laid));
    let rows = Shown::new(laid.clone(), Vec::new());
    let frozen = rows.frozen();
    let b = rows.place_of(3);
    laid.borrow_mut().push_front(later(named("front", 4)));
    assert_eq!((rows.row_of(b), frozen.row_of(b)), (8, 3), "five rows went before the shared rows, none before the frozen ones");
    assert!(rows.settle(8..9));
    assert_eq!((rows.len(), frozen.len()), (5 + 3 + 4, 3 + 2), "the frozen rows keep the guess until they settle it");
    assert!(frozen.settle(3..4), "the frozen rows follow the count of the render");
    assert_eq!(frozen.texts(), [named("a", 2), vec![String::new()], named("b", 3), vec![String::new()]].concat());
}

// PANES-53, VIEW-4: the rows that wait below frozen rows are the rows from their last item on: a
// count that arrived for an earlier item of the thread is no new row.
#[test]
fn the_rows_that_wait_do_not_count_the_counts_that_arrive() {
    let live = Shown::new(Rc::new(RefCell::new([lazy(1, true, named("a", 30)), later(named("b", 2))].into_iter().collect())), vec![Line::raw("end")]);
    let frozen = live.frozen();
    assert_eq!(live.new_below(&frozen), 0);
    live.laid.borrow().part(0).settle();
    live.laid.borrow_mut().reconcile(0..1);
    assert_eq!((live.len() - frozen.len(), live.new_below(&frozen)), (29, 0), "the count of item a is no new row");
    live.laid.borrow_mut().push(later(named("c", 4)));
    live.laid.borrow_mut().resum(2);
    assert_eq!(live.new_below(&frozen), 5, "the rows of item c and the empty row after it");
}

// BUDGET-1, VIEW-6 (plan W4.5, concern C7): the rows over the limit go in parts: one trim drops
// about `DROP_ROWS` rows, so that no cycle pays for all of them, and the next trims the rest; the
// rows that wait for their drop stay within the limit, so the memory has a bound.
#[test]
fn the_rows_over_the_limit_go_in_parts() {
    use crate::core::app::shown_held::{DROP_ROWS, next_draw, rows_held, set_spare_rows, trim};
    set_spare_rows(4 * DROP_ROWS);
    let parts: Vec<Rc<Part>> = (0..60).map(|i| later(named(&format!("item {i}"), 100))).collect();
    next_draw();
    parts.iter().for_each(|p| drop(p.rows()));
    assert_eq!(rows_held().0, 6000);
    (0..3).for_each(|_| {
        next_draw();
        parts[59].rows();
    });
    trim();
    let held = rows_held().0;
    assert!((6000 - DROP_ROWS - 100..6000).contains(&held), "one trim drops a part: {held} rows stay");
    let mut trims = 1;
    while rows_held().0 > 100 + 2 * DROP_ROWS {
        let before = rows_held().0;
        trim();
        trims += 1;
        assert!((1..=DROP_ROWS + 100).contains(&(before - rows_held().0)), "trim {trims} drops a part");
    }
    assert!((3..=5).contains(&trims), "the rows over half of the limit went in {trims} trims");
    assert!(parts[59].held().is_some() && parts[0].held().is_none(), "the rows of the last reads stay, the oldest went first");
    // More rows than the limit come while rows wait for their drop: a trim drops the ones that
    // waited and the new ones over the limit at once.
    next_draw();
    parts.iter().for_each(|p| drop(p.rows()));
    (0..3).for_each(|_| {
        next_draw();
        parts[59].rows();
    });
    trim();
    assert!(rows_held().0 > 100 + 2 * DROP_ROWS + DROP_ROWS, "rows wait for their drop: {} rows held", rows_held().0);
    let more: Vec<Rc<Part>> = (0..100).map(|i| later(named(&format!("more {i}"), 100))).collect();
    more.iter().for_each(|p| drop(p.rows()));
    (0..3).for_each(|_| {
        next_draw();
        parts[59].rows();
    });
    trim();
    let held = rows_held().0;
    assert!(held > 100 + 2 * DROP_ROWS && held <= 100 + 2 * DROP_ROWS + 4 * DROP_ROWS, "the rows that wait are within the limit: {held} rows held");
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

// VIEW-4 (review W45-7): a place in the rows of an item that has fewer rows than its guess is the
// empty row after the item, not a row of the next item.
#[test]
fn a_place_past_the_rows_of_its_item_is_the_row_after_it() {
    let rows = shown(vec![later(named("a", 1)), lazy(9, true, named("b", 2)), later(named("c", 3))], &[]);
    let (deep, next) = (rows.place_of(2 + 7), rows.place_of(12));
    assert!(rows.settle(2..3));
    assert_eq!((rows.row_of(deep), rows.text(rows.row_of(deep)).as_deref()), (4, Some("")), "the empty row after item b");
    assert_eq!(rows.text(rows.row_of(next)).as_deref(), Some("c 0"));
}

// BUDGET-1, VIEW-6 (review W45-7): an item that waits for its drop and that a read uses again
// keeps its rows: the trims drop the others.
#[test]
fn an_item_that_a_read_uses_again_keeps_its_rows() {
    use crate::core::app::shown_held::{DROP_ROWS, next_draw, rows_held, set_spare_rows, trim};
    set_spare_rows(4 * DROP_ROWS);
    let parts: Vec<Rc<Part>> = (0..60).map(|i| later(named(&format!("item {i}"), 100))).collect();
    next_draw();
    parts.iter().for_each(|p| drop(p.rows()));
    (0..3).for_each(|_| {
        next_draw();
        parts[59].rows();
    });
    trim();
    assert!(parts[30].held().is_some() && parts[0].held().is_none(), "item 30 waits for its drop");
    let made = items_made();
    for _ in 0..8 {
        next_draw();
        parts[30].rows();
        trim();
    }
    assert_eq!(items_made() - made, 0, "the item that the reads use keeps its rows");
    assert!(parts[29].held().is_none() && parts[31].held().is_none() && rows_held().0 <= 200 + 2 * DROP_ROWS, "the others went: {} rows", rows_held().0);
}
