//! The rows of the transcript as the rows of its items (VIEW-4, VIEW-6, BUDGET-1).
use super::*;
use crate::core::app::Transcript;

/// An item whose rows are `rows`, made when a draw or the cursor needs them.
fn later(rows: Vec<String>) -> Rc<Part> {
    Rc::new(Part::later(rows.len(), move || ItemRows { lines: rows.iter().cloned().map(Line::raw).collect(), ..Default::default() }))
}

/// The rows of items, each with the empty row after it, then the rows `after`. The sums start
/// below zero, as after items that went before the first one: the rows count from the first item.
fn shown(items: Vec<Rc<Part>>, after: &[&str]) -> Shown {
    let mut sums = std::collections::VecDeque::from([-5isize]);
    for p in &items {
        sums.push_back(sums.back().copied().unwrap_or(0) + p.count() as isize + 1);
    }
    Shown::new(Rc::new(items.into()), Rc::new(sums), after.iter().map(|s| Line::raw(s.to_string())).collect())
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
