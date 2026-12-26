//! The laid rows of a thread in its model (MODEL-7, VIEW-4, VIEW-6, BUDGET-1): the counts in parts,
//! the windows, the places and the limit of memory, as functions over plain data.
use super::{COUNT_BYTES, DROP_ROWS, Laid, Work};
use crate::core::agent::conversation::transcript::lay::item_inked;
use crate::core::shared::{Item, Items};

pub(super) const W: usize = 10;

/// An item of `n` rows at the width `W` whose guess is another count: `n` words of the width.
pub(super) fn block(name: &str, n: usize) -> Item {
    let it = Item::Error(
        (0..n)
            .map(|k| format!("{name:.>5}{k:0>5}"))
            .collect::<Vec<_>>()
            .join(" "),
    );
    assert_eq!(item_inked(&it, W).rows.len(), n);
    it
}

/// The items laid at the width `W` by one cycle that counts `budget` bytes.
fn laid(items: &Items, budget: usize) -> Laid {
    let mut laid = Laid {
        budget,
        ..Laid::default()
    };
    laid.fit(W, items);
    laid
}

/// A new cycle that uses the rows of the item `i`.
fn cycle(laid: &mut Laid, i: usize, items: &Items) -> bool {
    laid.memory.tick += 1;
    laid.settle(laid.first(i)..laid.first(i) + 1, items)
}

fn text(laid: &Laid, row: usize) -> Option<String> {
    let i = laid.item_of(row)?;
    Some(
        laid.rows_of(i)?
            .rows
            .get(row - laid.first(i))
            .map(|r| r.text.trim_end().to_string())
            .unwrap_or_default(),
    )
}

// MODEL-7, VIEW-4, BUDGET-1 (plan W4.5): the count of the rows of an item is a guess until a
// window settles it: the sums then follow the layout, the rows above the item stay, the rows
// below it move, and a place keeps its row of its item. Only the items of the window are laid.
#[test]
fn a_window_settles_the_guesses_of_its_items() {
    let items: Items = (0..30).map(|i| block(&format!("i{i}"), 3)).collect();
    let mut laid = laid(&items, 0);
    assert_eq!(
        (laid.work().laid, laid.rows()),
        (1, 29 * 5 + 4),
        "the last item is laid, the others are guesses of 4 rows"
    );
    let (place, before) = (laid.place_of(20 * 5 + 1), laid.work());
    assert!(laid.settle(5..12, &items), "the rows moved");
    assert_eq!(
        laid.work().laid - before.laid,
        2,
        "the items 1 and 2 of the window"
    );
    assert_eq!(
        (laid.first(1), laid.first(2), laid.first(3)),
        (5, 9, 13),
        "the rows above stay, the rows below move"
    );
    assert_eq!(
        (laid.rows(), laid.row_of(place)),
        (29 * 5 + 4 - 2, 20 * 5 + 1 - 2)
    );
    assert_eq!(text(&laid, 9).as_deref(), Some("...i200000"));
    assert!(!laid.settle(5..12, &items), "nothing moves again");
    assert!(laid.sure(1) && !laid.sure(0) && laid.rows_of(0).is_none());
}

// MODEL-7, VIEW-4 (review W45-7): a place in the rows of an item that has fewer rows than its guess
// is the empty row after the item, not a row of the next item.
#[test]
fn a_place_past_the_rows_of_its_item_is_the_row_after_it() {
    let items: Items = [block("a", 1), block("b", 2), block("c", 3)]
        .into_iter()
        .collect();
    let mut laid = laid(&items, 0);
    assert_eq!(
        (laid.first(1), laid.first(2)),
        (3, 7),
        "guesses of 2 and 3 rows"
    );
    let (deep, next) = (laid.place_of(3 + 2), laid.place_of(7));
    assert!(laid.settle(3..4, &items));
    assert_eq!(
        (laid.row_of(deep), text(&laid, laid.row_of(deep)).as_deref()),
        (5, Some("")),
        "the empty row after item b"
    );
    assert_eq!(
        text(&laid, laid.row_of(next)).as_deref(),
        Some("....c00000")
    );
}

// MODEL-7, VIEW-4, VIEW-6 (plan W4.5, reviews W42-1 and W52X-6): a count of the rows of an item
// that differs from its layout is corrected by the layout: no row is cut and none is added, here
// for a count that is too small and one that is too large; the work tells the defect.
#[test]
fn a_count_that_differs_from_the_layout_follows_the_layout() {
    let items: Items = [block("a", 2), block("b", 3), block("c", 2), block("d", 1)]
        .into_iter()
        .collect();
    let mut laid = laid(&items, 0);
    for (i, count) in [(1, 1), (2, 5)] {
        (
            laid.entries[i].count,
            laid.entries[i].sure,
            laid.entries[i].counted,
        ) = (count, true, true);
    }
    laid.resum(0);
    assert_eq!(
        (laid.first(2), laid.first(3)),
        (6, 12),
        "the sums of the wrong counts"
    );
    assert!(laid.settle(0..laid.rows(), &items));
    assert_eq!(
        (laid.first(1), laid.first(2), laid.first(3), laid.rows()),
        (3, 7, 10, 12)
    );
    assert_eq!(
        (
            text(&laid, 5).as_deref(),
            text(&laid, 6).as_deref(),
            text(&laid, 8).as_deref()
        ),
        (Some("....b00002"), Some(""), Some("....c00001"))
    );
    assert_eq!(laid.work().miscounted, 2);
}

// MODEL-7, CLAUDE-6, VIEW-4, BUDGET-1: an item that goes before the first one gets a guess of its
// rows with no layout, and the others keep their rows and their sums: a place keeps its row of
// its item; the window lays the new item.
#[test]
fn a_place_follows_an_item_that_goes_in_front() {
    let mut items: Items = (0..20).map(|i| block(&format!("i{i}"), 2)).collect();
    let mut laid = laid(&items, 0);
    laid.settle(0..6, &items);
    let (place, before) = (laid.place_of(4), laid.work());
    assert_eq!(text(&laid, 4).as_deref(), Some("...i100001"));
    items.insert(0, Item::Info("resumed".into()));
    laid.follow(W, &items);
    assert_eq!(
        (
            laid.work().laid - before.laid,
            laid.work().visited - before.visited
        ),
        (0, 1),
        "only the new item, and no layout"
    );
    assert_eq!(
        (laid.len(), laid.row_of(place), laid.counts_left()),
        (21, 6, true)
    );
    laid.settle(0..1, &items);
    assert_eq!(
        (text(&laid, 0).as_deref(), text(&laid, 6).as_deref()),
        (Some("resumed"), Some("...i100001"))
    );
}

// MODEL-7, BUDGET-1 (plan W4.5, review W45-7): a cycle counts a bounded part of the items that
// wait, from the end of the thread up, the same for a thread of 600 items and of 3,000; the
// counts go on to the first item, also after an item went before it, and then no item waits.
#[test]
fn a_cycle_counts_a_bounded_part_of_the_thread() {
    let part = |n: usize| {
        let mut items: Items = (0..n)
            .map(|i| Item::Agent(format!("message {i}")))
            .collect();
        let mut laid = laid(&items, COUNT_BYTES);
        let before = laid.work();
        laid.fit(W, &items);
        let first = Work {
            laid: laid.work().laid - before.laid,
            counted: laid.work().counted - before.counted,
            visited: laid.work().visited - before.visited,
            ..Work::default()
        };
        assert!(laid.sure(n - 2) && !laid.sure(0) && laid.counts_left());
        items.insert(0, Item::Info("resumed".into()));
        let mut cycles = 2;
        while laid.counts_left() {
            laid.fit(W, &items);
            cycles += 1;
        }
        assert!((0..=n).all(|i| laid.sure(i)), "each item of {n} is counted");
        assert_eq!(
            laid.rows(),
            (0..=n)
                .map(|i| item_inked(&items[i], W).rows.len() + 1)
                .sum::<usize>()
        );
        (first, cycles)
    };
    let (short, long) = (part(600), part(3000));
    assert_eq!(
        short.0, long.0,
        "the work of a cycle does not grow with the thread"
    );
    assert!(
        short.0.laid == 0
            && short.0.counted == COUNT_BYTES / 64
            && short.0.visited == COUNT_BYTES / 64,
        "a cycle counts a part: {:?}",
        short.0
    );
    assert!(
        long.1 > short.1 && long.1 <= 3000 * 64 / COUNT_BYTES + 3,
        "the counts of 3,000 items arrive in {} cycles",
        long.1
    );
}

// MODEL-7, VIEW-6, BUDGET-1: over the limit, the rows used longest ago go first, whatever the order
// in which the items were laid: an item that was laid first and that the last cycles used keeps
// its rows, and an item whose rows went keeps their count.
#[test]
fn the_limit_drops_the_rows_used_longest_ago_first() {
    let items: Items = ["first", "secnd", "third", "last"]
        .into_iter()
        .map(|name| block(name, 8))
        .collect();
    let mut laid = laid(&items, 0);
    laid.memory.spare = 10;
    for i in [0, 1, 2, 0, 0, 0] {
        cycle(&mut laid, i, &items);
    }
    assert!(
        laid.rows_of(0).is_some() && laid.rows_of(1).is_none() && laid.rows_of(2).is_none(),
        "the items used longest ago gave their rows"
    );
    assert_eq!(
        (laid.count_at(1), laid.rows(), laid.held()),
        (8, 4 * 9, 8),
        "the counts stay"
    );
    let before = laid.work().laid;
    cycle(&mut laid, 0, &items);
    assert_eq!(
        laid.work().laid,
        before,
        "the item of the last cycles kept its rows"
    );
    cycle(&mut laid, 1, &items);
    assert_eq!(
        (laid.work().laid - before, text(&laid, 9).as_deref()),
        (1, Some("secnd00000")),
        "an item whose rows went is laid again"
    );
}

// MODEL-7, BUDGET-1, VIEW-6 (plan W4.5, concern C7; reviews W45-7 and W52X-2): the rows over the
// limit go at once, so the memory has a bound at each moment; from the limit down to half of it
// they go in parts, about `DROP_ROWS` rows a trim, so that no message pays for all of them; and
// an item that the cycles use keeps its rows.
#[test]
fn the_rows_over_the_limit_go_at_once_and_the_rest_in_parts() {
    let items: Items = (0..200).map(|i| block(&format!("{i}"), 100)).collect();
    let mut laid = laid(&items, 0);
    laid.memory.spare = 4 * DROP_ROWS;
    // 60 items in one cycle: they stay while that cycle and the next one are the last.
    laid.settle(laid.first(140)..laid.rows(), &items);
    cycle(&mut laid, 199, &items);
    assert_eq!(laid.held(), 6000);
    cycle(&mut laid, 170, &items);
    assert!(
        (4 * DROP_ROWS - DROP_ROWS - 100..=4 * DROP_ROWS).contains(&laid.held()),
        "the rows over the limit went at once: {} held",
        laid.held()
    );
    let mut trims = 0;
    while laid.held() > 2 * DROP_ROWS + 200 {
        let before = laid.held();
        cycle(&mut laid, if trims % 2 == 0 { 199 } else { 170 }, &items);
        trims += 1;
        assert!(
            (1..=DROP_ROWS + 100).contains(&(before - laid.held())),
            "a trim drops a part: {} rows",
            before - laid.held()
        );
    }
    assert!(
        (1..=2).contains(&trims),
        "the rows over half of the limit went in {trims} trims"
    );
    assert!(
        laid.rows_of(199).is_some()
            && laid.rows_of(170).is_some()
            && laid.rows_of(140).is_none()
            && laid.rows_of(171).is_none(),
        "the rows of the last cycles stay"
    );
    assert_eq!(laid.rows(), 60 * 101 + 140 * 111, "the counts stay");
}

#[path = "laid_event_tests.rs"]
mod events;
#[path = "laid_limit_tests.rs"]
mod limit;
