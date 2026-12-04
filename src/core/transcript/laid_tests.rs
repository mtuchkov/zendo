//! The laid rows of a thread in its model (MODEL-7, VIEW-4, VIEW-6, BUDGET-1): the counts in parts,
//! the windows, the places and the limit of memory, as functions over plain data.
use super::*;
use crate::core::shared::{Item, Items, ToolUse};
use crate::core::transcript::lay::item_inked;
use crate::core::transcript::{Msg, Threads, update};

const W: usize = 10;

/// An item of `n` rows at the width `W` whose guess is another count: `n` words of the width.
fn block(name: &str, n: usize) -> Item {
    let it = Item::Error((0..n).map(|k| format!("{name:.>5}{k:0>5}")).collect::<Vec<_>>().join(" "));
    assert_eq!(item_inked(&it, W).rows.len(), n);
    it
}

/// The items laid at the width `W` by one cycle that counts `budget` bytes.
fn laid(items: &Items, budget: usize) -> Laid {
    let mut laid = Laid { budget, ..Laid::default() };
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
    Some(laid.rows_of(i)?.rows.get(row - laid.first(i)).map(|r| r.text.trim_end().to_string()).unwrap_or_default())
}

// MODEL-7, VIEW-4, BUDGET-1 (plan W4.5): the count of the rows of an item is a guess until a
// window settles it: the sums then follow the layout, the rows above the item stay, the rows
// below it move, and a place keeps its row of its item. Only the items of the window are laid.
#[test]
fn a_window_settles_the_guesses_of_its_items() {
    let items: Items = (0..30).map(|i| block(&format!("i{i}"), 3)).collect();
    let mut laid = laid(&items, 0);
    assert_eq!((laid.work().laid, laid.rows()), (1, 29 * 5 + 4), "the last item is laid, the others are guesses of 4 rows");
    let (place, before) = (laid.place_of(20 * 5 + 1), laid.work());
    assert!(laid.settle(5..12, &items), "the rows moved");
    assert_eq!(laid.work().laid - before.laid, 2, "the items 1 and 2 of the window");
    assert_eq!((laid.first(1), laid.first(2), laid.first(3)), (5, 9, 13), "the rows above stay, the rows below move");
    assert_eq!((laid.rows(), laid.row_of(place)), (29 * 5 + 4 - 2, 20 * 5 + 1 - 2));
    assert_eq!(text(&laid, 9).as_deref(), Some("...i200000"));
    assert!(!laid.settle(5..12, &items), "nothing moves again");
    assert!(laid.sure(1) && !laid.sure(0) && laid.rows_of(0).is_none());
}

// MODEL-7, VIEW-4 (review W45-7): a place in the rows of an item that has fewer rows than its guess
// is the empty row after the item, not a row of the next item.
#[test]
fn a_place_past_the_rows_of_its_item_is_the_row_after_it() {
    let items: Items = [block("a", 1), block("b", 2), block("c", 3)].into_iter().collect();
    let mut laid = laid(&items, 0);
    assert_eq!((laid.first(1), laid.first(2)), (3, 7), "guesses of 2 and 3 rows");
    let (deep, next) = (laid.place_of(3 + 2), laid.place_of(7));
    assert!(laid.settle(3..4, &items));
    assert_eq!((laid.row_of(deep), text(&laid, laid.row_of(deep)).as_deref()), (5, Some("")), "the empty row after item b");
    assert_eq!(text(&laid, laid.row_of(next)).as_deref(), Some("....c00000"));
}

// MODEL-7, CLAUDE-6, VIEW-4, BUDGET-1: an item that goes before the first one is laid and the
// others keep their rows and their sums: a place keeps its row of its item.
#[test]
fn a_place_follows_an_item_that_goes_in_front() {
    let mut items: Items = (0..20).map(|i| block(&format!("i{i}"), 2)).collect();
    let mut laid = laid(&items, 0);
    laid.settle(0..6, &items);
    let (place, before) = (laid.place_of(4), laid.work());
    assert_eq!(text(&laid, 4).as_deref(), Some("...i100001"));
    items.insert(0, Item::Info("resumed".into()));
    laid.follow(W, &items);
    assert_eq!((laid.work().laid - before.laid, laid.work().visited - before.visited), (1, 1), "only the new item");
    assert_eq!((laid.len(), laid.row_of(place)), (21, 6));
    assert_eq!((text(&laid, 0).as_deref(), text(&laid, 6).as_deref()), (Some("resumed"), Some("...i100001")));
}

// MODEL-7, BUDGET-1 (plan W4.5, review W45-7): a cycle counts a bounded part of the guessed items,
// from the end of the thread up, the same for a thread of 600 items and of 3,000; a cycle that
// got many new items counts none besides; the counts go on to the first item, also after an item
// went before it, and then no guess is left.
#[test]
fn a_cycle_counts_a_bounded_part_of_the_thread() {
    let part = |n: usize| {
        let mut items: Items = (0..n).map(|i| Item::Agent(format!("message {i}"))).collect();
        let mut laid = laid(&items, COUNT_BYTES);
        assert_eq!((laid.work().laid, laid.work().counted), (1, 0), "the first cycle of {n} items lays the last one and counts none");
        let before = laid.work();
        laid.fit(W, &items);
        let (counted, visited) = (laid.work().counted - before.counted, laid.work().visited - before.visited);
        assert!(laid.sure(n - 2) && !laid.sure(0) && laid.counts_left());
        items.insert(0, Item::Info("resumed".into()));
        let mut cycles = 0;
        while laid.counts_left() {
            laid.fit(W, &items);
            cycles += 1;
        }
        assert!((0..=n).all(|i| laid.sure(i)), "each item of {n} is counted");
        assert_eq!(laid.rows(), (0..=n).map(|i| item_inked(&items[i], W).rows.len() + 1).sum::<usize>());
        (counted, visited, cycles)
    };
    let (short, long) = (part(600), part(3000));
    assert_eq!((short.0, short.1), (long.0, long.1), "the work of a cycle does not grow with the thread");
    assert!((1..=COUNT_BYTES / 64).contains(&short.0) && short.1 <= COUNT_BYTES / 64, "a cycle counts {} items and visits {}", short.0, short.1);
    assert!(long.2 > short.2 && long.2 <= 3000 * 64 / COUNT_BYTES + 3, "the counts of 3,000 items arrive in {} cycles", long.2);
}

// MODEL-7, VIEW-6, BUDGET-1: over the limit, the rows used longest ago go first, whatever the order
// in which the items were laid: an item that was laid first and that the last cycles used keeps
// its rows, and an item whose rows went keeps their count.
#[test]
fn the_limit_drops_the_rows_used_longest_ago_first() {
    let items: Items = ["first", "secnd", "third", "last"].into_iter().map(|name| block(name, 8)).collect();
    let mut laid = laid(&items, 0);
    laid.memory.spare = 10;
    for i in [0, 1, 2, 0, 0, 0] {
        cycle(&mut laid, i, &items);
    }
    assert!(laid.rows_of(0).is_some() && laid.rows_of(1).is_none() && laid.rows_of(2).is_none(), "the items used longest ago gave their rows");
    assert_eq!((laid.count_at(1), laid.rows(), laid.held()), (8, 4 * 9, 8), "the counts stay");
    let before = laid.work().laid;
    cycle(&mut laid, 0, &items);
    assert_eq!(laid.work().laid, before, "the item of the last cycles kept its rows");
    cycle(&mut laid, 1, &items);
    assert_eq!((laid.work().laid - before, text(&laid, 9).as_deref()), (1, Some("secnd00000")), "an item whose rows went is laid again");
}

// MODEL-7, BUDGET-1, VIEW-6 (plan W4.5, concern C7; review W45-7): the rows over the limit go in
// parts: one trim drops about `DROP_ROWS` rows, so that no message pays for all of them; an item
// that the cycles use keeps its rows; and the rows over twice the limit go at once, so the
// memory has a bound.
#[test]
fn the_rows_over_the_limit_go_in_parts() {
    let items: Items = (0..200).map(|i| block(&format!("{i}"), 100)).collect();
    let mut laid = laid(&items, 0);
    laid.memory.spare = 4 * DROP_ROWS;
    // 60 items in one cycle: they stay while that cycle and the next one are the last.
    laid.settle(laid.first(140)..laid.rows(), &items);
    cycle(&mut laid, 199, &items);
    assert_eq!(laid.held(), 6000);
    let mut trims = 0;
    while laid.held() > 2 * DROP_ROWS + 200 {
        let before = laid.held();
        cycle(&mut laid, 199, &items);
        cycle(&mut laid, 170, &items);
        trims += 2;
        assert!(before - laid.held() <= 2 * (DROP_ROWS + 100), "a trim drops a part: {} rows", before - laid.held());
        assert!(trims < 12, "the rows go: {} held", laid.held());
    }
    assert!(trims >= 4, "the rows over half of the limit went in {trims} trims");
    assert!(laid.rows_of(199).is_some() && laid.rows_of(170).is_some() && laid.rows_of(140).is_none() && laid.rows_of(171).is_none(), "the rows of the last cycles stay");
    // More rows than twice the limit: what is over that goes with the first trim.
    laid.settle(0..laid.rows(), &items);
    assert_eq!(laid.held(), 20_000);
    cycle(&mut laid, 199, &items);
    cycle(&mut laid, 199, &items);
    assert!(laid.held() <= 8 * DROP_ROWS + 100, "the memory has a bound: {} rows held", laid.held());
    assert_eq!(laid.rows(), 200 * 101, "the counts stay");
}

const KEY: &str = "(chat)";

fn tool(id: &str, state: crate::agent::ToolState) -> ToolUse {
    ToolUse { id: id.into(), title: format!("Read {id}.md"), kind: "read".into(), state, ..Default::default() }
}

/// The work on the laid rows of the thread during the event `msg`.
fn work(threads: &mut Threads, msg: Msg) -> Work {
    let before = threads[KEY].laid().work();
    update(threads, msg);
    let after = threads[KEY].laid().work();
    Work { laid: after.laid - before.laid, counted: after.counted - before.counted, visited: after.visited - before.visited }
}

// MODEL-7, BUDGET-1, VIEW-1: `update` keeps the laid rows of a thread current, and each event of
// the agent lays and visits a bounded number of items, the same for a thread of 300 items and of
// 2,000: a streamed chunk, a tool call and its result, the end of the turn, a resumed session that
// goes before the first item, a replay before the question that waits, a fold of a step. After
// the events, the rows of each item are its layout at the width of the pane.
#[test]
fn an_event_lays_a_bounded_number_of_items() {
    let events = |n: usize| {
        let now = std::time::Instant::now();
        let at = crate::core::shared::At { instant: now, local: chrono::Local::now() };
        let key = || KEY.to_string();
        let mut threads = Threads::default();
        update(&mut threads, Msg::Fit { key: key(), width: 60 });
        for i in 0..n {
            update(&mut threads, Msg::Item { key: key(), item: Item::Agent(format!("message {i} of the agent")), now });
        }
        update(&mut threads, Msg::Fit { key: key(), width: 60 });
        let msgs = vec![
            Msg::Send { key: key(), out: crate::core::shared::Outgoing { question: "why?".into(), text: "why?".into(), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false }, known: None, now },
            Msg::Text { key: key(), text: "An answer ".into(), now },
            Msg::Text { key: key(), text: "that **streams**.".into(), now },
            Msg::Tool { key: key(), tool: tool("t1", crate::agent::ToolState::Running), now },
            Msg::Tool { key: key(), tool: tool("t1", crate::agent::ToolState::Done), now },
            Msg::Step { key: key(), item: n + 2, step: Some(0) },
            Msg::Session { key: key(), id: "s".into(), resumed: true },
            Msg::Replay { key: key(), user: false, text: "An earlier answer.".into() },
            Msg::TurnEnd { key: key(), stop: "end_turn".into(), held: false, now: at },
            Msg::Fit { key: key(), width: 60 },
        ];
        let works: Vec<Work> = msgs.into_iter().map(|msg| work(&mut threads, msg)).collect();
        update(&mut threads, Msg::Settle { key: key(), rows: 0..usize::MAX });
        let th = &threads[KEY];
        assert_eq!(th.laid().len(), th.items.len());
        for i in 0..th.items.len() {
            assert_eq!(th.laid().rows_of(i).map(|r| &**r), Some(&item_inked(&th.items[i], 60)), "item {i} of {n}");
        }
        works
    };
    let (short, long) = (events(300), events(2000));
    assert_eq!(short, long, "the work of an event does not grow with the thread");
    assert!(short[..9].iter().all(|w| w.laid <= 1 && w.counted == 0 && w.visited <= 4), "each event lays its item: {short:?}");
    assert!(short[9].laid == 0 && short[9].visited <= COUNT_BYTES / 64, "a cycle counts a bounded part: {short:?}");
    assert!(short[1].laid == 1 && short[2].laid == 1, "a streamed chunk lays its message: {short:?}");
}

// MODEL-7: before the chat pane told its width, the model lays no rows; another width lays the
// items again, and the thread of another key keeps its rows until its next event or cycle.
#[test]
fn the_rows_follow_the_width_of_the_pane() {
    let now = std::time::Instant::now();
    let item = |key: &str, text: &str| Msg::Item { key: key.into(), item: Item::Error(text.into()), now };
    let rows = |w: usize| item_inked(&Item::Error("a text of some words that wraps".into()), w).rows.len() + 1;
    let mut threads = Threads::default();
    update(&mut threads, item(KEY, "a text of some words that wraps"));
    assert_eq!((threads[KEY].laid().width(), threads[KEY].laid().len()), (0, 0));
    update(&mut threads, Msg::Fit { key: KEY.into(), width: 40 });
    assert_eq!((threads[KEY].laid().width(), threads[KEY].laid().rows()), (40, rows(40)));
    update(&mut threads, item("other", "a text of some words that wraps"));
    assert_eq!(threads["other"].laid().rows(), rows(40), "a new thread has the width of the pane");
    update(&mut threads, Msg::Fit { key: KEY.into(), width: 10 });
    assert!(rows(10) > rows(40));
    assert_eq!((threads[KEY].laid().rows(), threads["other"].laid().width()), (rows(10), 40));
    update(&mut threads, item("other", "more"));
    assert_eq!((threads["other"].laid().width(), threads["other"].laid().len()), (10, 2));
}
