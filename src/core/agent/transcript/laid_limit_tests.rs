//! The state of the laid rows of a thread after any events and cycles (MODEL-7, VIEW-6, BUDGET-1;
//! reviews W52X-2 and W52X-4): the entries are those of the items, the rows held are the layout
//! of their items and their count is right, each item that waits for its count is in the ranges
//! of the cycles, and the rows held are within the limit and the rows of the last cycles.
use super::super::{COUNT_BYTES, Laid};
use super::{W, block};
use crate::core::agent::transcript::lay::item_inked;
use crate::core::shared::{Item, Items};
use proptest::collection;
use proptest::prelude::{Just, ProptestConfig, Strategy, prop_assert_eq, prop_oneof, proptest};
use proptest::test_runner::RngSeed;
use std::env;

#[derive(Clone, Debug)]
enum Op {
    /// A new last item of this many rows.
    Push(usize),
    /// A chunk for the last item.
    Chunk,
    /// The item at this part of the thread changes in its place.
    Change(usize),
    /// An item goes before the first one.
    Front,
    /// An item goes before the item at this part of the thread.
    Insert(usize),
    /// A cycle at this width.
    Fit(usize),
    /// A window: its first row as a part of the rows, and its rows.
    Settle(usize, usize),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (1usize..9).prop_map(Op::Push),
        3 => Just(Op::Chunk),
        2 => (0usize..100).prop_map(Op::Change),
        1 => Just(Op::Front),
        1 => (0usize..100).prop_map(Op::Insert),
        4 => prop_oneof![9 => Just(W), 1 => 11usize..14].prop_map(Op::Fit),
        4 => (0usize..100, 1usize..30).prop_map(|(at, n)| Op::Settle(at, n)),
    ]
}

/// What holds for the laid rows `laid` of `items` after each message.
fn check(laid: &Laid, items: &Items, what: &str) {
    assert_eq!(
        (laid.len(), laid.fronts),
        (items.len(), items.fronts()),
        "the entries, {what}"
    );
    let (mut held, mut live, mut last) = (0, 0, 0);
    for (i, e) in laid.entries.iter().enumerate() {
        assert_eq!(e.stamp, items.stamp(i), "the stamp of item {i}, {what}");
        assert_eq!(
            laid.first(i + 1) - laid.first(i),
            e.count + 1,
            "the sum of item {i}, {what}"
        );
        let place = i as isize - laid.fronts as isize;
        assert!(
            e.sure || laid.guesses.iter().any(|g| g.contains(&place)),
            "item {i} waits for its count in no range, {what}"
        );
        if let Some(rows) = &e.rows {
            assert_eq!(
                (&**rows, e.count, e.sure),
                (&item_inked(&items[i], laid.width), rows.rows.len(), true),
                "the rows of item {i}, {what}"
            );
            (held, live) = (held + rows.rows.len(), live + 1);
            last += if e.used + 1 >= laid.memory.tick {
                rows.rows.len()
            } else {
                0
            };
        }
    }
    assert_eq!(
        (laid.memory.held, laid.memory.live),
        (held, live),
        "the count of the rows held, {what}"
    );
    assert!(
        held <= laid.memory.spare + last,
        "{held} rows held, {last} of the last cycles, over the limit of {}, {what}",
        laid.memory.spare
    );
    assert_eq!(laid.work.miscounted, 0, "{what}");
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 96,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // MODEL-7, VIEW-6, BUDGET-1 (reviews W52X-2 and W52X-4): for any new items, chunks, changes
    // in place, items that go in front or between two others, cycles at two widths and windows,
    // with a limit of 0 to 40 rows: after each of them the state of the laid rows holds, a place
    // keeps its row of its item, and no event lays an item.
    #[test]
    fn the_laid_rows_hold_after_any_events_and_cycles(spare in 0usize..40, budget in prop_oneof![Just(0usize), Just(200), Just(COUNT_BYTES)], ops in collection::vec(op(), 1..80)) {
        let mut items = Items::new(1);
        let mut laid = Laid { budget, ..Laid::default() };
        laid.memory.spare = spare;
        // Some events come in a batch: the entries follow them with the next message.
        let mut behind = false;
        for (n, op) in ops.iter().enumerate() {
            let at = |part: usize| part * items.len() / 100;
            let (before, place) = (laid.work.laid, laid.last_item().filter(|_| laid.width > 0 && !behind));
            let event = !matches!(op, Op::Fit(_) | Op::Settle(..));
            match *op {
                Op::Push(rows) if rows % 2 == 0 => items.push(Item::Agent(format!("An answer {n} of the agent."))),
                Op::Push(rows) => items.push(block(&format!("p{n}"), rows)),
                Op::Chunk => drop(items.append(items.len().saturating_sub(1), |_| true, " and more")),
                Op::Change(part) => drop(items.change(at(part), |_| true, |it| *it = block(&format!("c{n}"), 1 + n % 7))),
                Op::Front => items.insert(0, Item::Info(format!("front {n}"))),
                Op::Insert(part) => items.insert(at(part), block(&format!("m{n}"), 2)),
                Op::Fit(width) => laid.fit(width, &items),
                Op::Settle(part, rows) => {
                    laid.follow(laid.width, &items);
                    let first = part * laid.rows() / 100;
                    laid.settle(first..first + rows, &items);
                }
            }
            behind = event && n % 5 == 4;
            if behind {
                continue;
            }
            if event {
                laid.follow(laid.width, &items);
                prop_assert_eq!(laid.work.laid, before, "an event lays nothing: {:?}", op);
            }
            if laid.width > 0 {
                check(&laid, &items, &format!("after {n} of {ops:?}"));
            }
            // The last item of before the message is the same item after it, unless one went
            // between two others before it.
            if let (Some(place), false) = (place, matches!(op, Op::Insert(_))) {
                prop_assert_eq!(laid.row_of(place), laid.first(laid.len() - 1 - usize::from(matches!(op, Op::Push(_)))), "the place of the last item: {:?}", op);
            }
        }
    }
}

// MODEL-7, BUDGET-1 (reviews W52X-2 and W52X-4): the cycles alone, with no window, keep the rows
// within the limit: a cycle lays the items with no count of their own that its budget reaches,
// and the rows of the cycles before the last two go.
#[test]
fn the_cycles_keep_the_rows_within_the_limit() {
    let items: Items = (0..300).map(|i| block(&format!("{i}"), 10)).collect();
    let mut laid = Laid {
        budget: 1024,
        ..Laid::default()
    };
    laid.memory.spare = 50;
    let mut most = 0;
    for cycle in 0.. {
        let before = laid.work.laid;
        laid.fit(W, &items);
        assert!(
            laid.work.laid - before <= 10 && cycle < 100,
            "a cycle lays the part of its budget"
        );
        most = most.max(laid.held());
        if !laid.counts_left() {
            break;
        }
    }
    assert!(most <= 50 + 2 * 100, "{most} rows held at most");
    assert_eq!(
        ((0..300).filter(|i| !laid.sure(*i)).count(), laid.rows()),
        (0, 300 * 11),
        "{:?}",
        laid.guesses
    );
}
