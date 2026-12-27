//! The laid rows of the threads through the messages of the transcript (MODEL-7, VIEW-1, BUDGET-1;
//! review W52X): an event of the agent lays nothing and costs the same in a long thread and in a
//! long message; the cycle of the thread that the pane shows lays the items of its window.
use super::super::{COUNT_BYTES, Work, around, settles};
use crate::core::agent::conversation::transcript::lay::{ItemInks, item_inked};
use crate::core::agent::conversation::transcript::{Msg, Threads, update};
use crate::core::shared::agent::ToolState;
use crate::core::shared::{At, Item, Outgoing, ToolUse};
use crate::core::times;

const KEY: &str = "(chat)";
const H: usize = 20;

fn key() -> String {
    KEY.to_string()
}

fn tool(id: &str, state: ToolState) -> ToolUse {
    ToolUse {
        id: id.into(),
        title: format!("Read {id}.md"),
        kind: "read".into(),
        state,
        ..Default::default()
    }
}

fn question() -> Outgoing {
    Outgoing {
        question: "why?".into(),
        text: "why?".into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    }
}

/// The work on the laid rows of the thread `key` during `msgs`, which come at the time `at`.
fn work_in(threads: &mut Threads, key: &str, msgs: impl IntoIterator<Item = Msg>, at: At) -> Work {
    let before = threads
        .get(key)
        .map(|t| t.laid().work())
        .unwrap_or_default();
    msgs.into_iter()
        .for_each(|msg| drop(update(threads, msg, at)));
    less(threads[key].laid().work(), before)
}

fn work(threads: &mut Threads, msg: Msg, at: At) -> Work {
    work_in(threads, KEY, [msg], at)
}

fn less(after: Work, before: Work) -> Work {
    Work {
        laid: after.laid - before.laid,
        bytes: after.bytes - before.bytes,
        counted: after.counted - before.counted,
        visited: after.visited - before.visited,
        miscounted: after.miscounted - before.miscounted,
    }
}

/// A cycle of the pane, 60 wide, that shows the end of the thread: the fit, then the window and
/// a screen around it until no row moves.
fn cycle(threads: &mut Threads) -> Work {
    let before = threads[KEY].laid().work();
    update(
        threads,
        Msg::Fit {
            key: key(),
            width: 60,
        },
        times::now(),
    );
    for _ in 0..settles(H) {
        let (rows, moves) = (threads[KEY].laid().rows(), threads[KEY].laid().moves());
        update(
            threads,
            Msg::Settle {
                key: key(),
                rows: around(rows.saturating_sub(H), H),
            },
            times::now(),
        );
        if threads[KEY].laid().moves() == moves {
            break;
        }
    }
    less(threads[KEY].laid().work(), before)
}

/// A thread of `n` short messages of the agent, with the width of the pane told.
fn thread(n: usize) -> Threads {
    let mut threads = Threads::default();
    update(
        &mut threads,
        Msg::Fit {
            key: key(),
            width: 60,
        },
        times::now(),
    );
    for i in 0..n {
        update(
            &mut threads,
            Msg::Item {
                key: key(),
                item: Item::Agent(format!("message {i} of the agent")),
            },
            times::now(),
        );
    }
    threads
}

// MODEL-7, BUDGET-1 (review W52X-1): a message that grows to 100 KB in 1,000 chunks with no cycle
// lays no item and no byte, and the last chunk costs what the first one costs; the cycle after
// them lays the message once, and a cycle with no change lays nothing. A thread that the pane
// does not show lays nothing, also while the cycles of the other thread run.
#[test]
fn a_burst_of_chunks_lays_its_message_once_in_the_next_cycle() {
    let (mut threads, at) = (thread(50), times::now());
    cycle(&mut threads);
    let chunk = |key: &str| {
        Msg::Text { key: key.to_string(), text: "A line of the answer of about one hundred bytes, which the agent streams in a chunk of its own.\n\n".into() }
    };
    let first = work(&mut threads, chunk(KEY), at);
    let burst = work_in(&mut threads, KEY, (0..998).map(|_| chunk(KEY)), at);
    let last = work(&mut threads, chunk(KEY), at);
    assert_eq!(
        (
            first.laid,
            first.bytes,
            burst.laid,
            burst.bytes,
            burst.counted
        ),
        (0, 0, 0, 0, 0),
        "an event lays nothing"
    );
    assert_eq!(
        (first, first.visited),
        (last, 1),
        "the cost of a chunk does not grow with its message"
    );
    assert!(
        threads[KEY].laid().rows_of(49).is_none(),
        "the changed message holds no rows"
    );
    let next = cycle(&mut threads);
    let size = if let Item::Agent(s) = &threads[KEY].items[49] {
        s.len()
    } else {
        0
    };
    assert!(
        size > 97_000 && (next.laid, next.bytes) == (1, size),
        "the cycle lays the message once: {next:?}"
    );
    assert_eq!(
        threads[KEY].laid().rows_of(49),
        Some(&item_inked(&threads[KEY].items[49], 60))
    );
    assert_eq!(
        cycle(&mut threads).laid,
        0,
        "a cycle with no change lays nothing"
    );
    a_thread_in_the_background_lays_nothing(&mut threads, chunk, at);
}

/// A thread in the background lays nothing, with the cycles of the thread of the pane between its
/// chunks.
fn a_thread_in_the_background_lays_nothing(
    threads: &mut Threads,
    chunk: impl Fn(&str) -> Msg,
    at: At,
) {
    let other = work_in(
        threads,
        "other",
        (0..300).flat_map(|i| {
            [
                chunk("other"),
                if i % 50 == 0 {
                    Msg::Fit {
                        key: key(),
                        width: 60,
                    }
                } else {
                    chunk("other")
                },
            ]
        }),
        at,
    );
    assert_eq!(
        (
            other.laid,
            other.bytes,
            other.counted,
            threads["other"].laid().held()
        ),
        (0, 0, 0, 0),
        "a thread that does not show lays nothing"
    );
}

// MODEL-7, BUDGET-1 (reviews W52X-1 and W52X-2): a replay of 5,000 messages before the question
// that waits lays nothing and holds no rows until a cycle; the cycle lays the items of its window
// and counts a part, and the rows held stay those of the window.
#[test]
fn a_replay_lays_nothing_until_a_cycle() {
    let (mut threads, at) = (thread(0), times::now());
    update(
        &mut threads,
        Msg::Send {
            key: key(),
            out: question(),
            known: None,
        },
        at,
    );
    let replay = |i: usize| Msg::Replay {
        key: key(),
        user: i.is_multiple_of(2),
        text: format!(
            "An earlier message {i} of the conversation, of a row or two at the width of the pane."
        ),
    };
    let replayed = work_in(&mut threads, KEY, (0..5000).map(replay), at);
    assert_eq!(
        (
            replayed.laid,
            replayed.bytes,
            replayed.counted,
            threads[KEY].laid().held()
        ),
        (0, 0, 0, 0),
        "a replay lays nothing"
    );
    assert!(
        replayed.visited <= 5000 * 3,
        "each replayed message visits its item and the question: {}",
        replayed.visited
    );
    assert_eq!(threads[KEY].laid().len(), 5001);
    let cycled = cycle(&mut threads);
    let laid = threads[KEY].laid();
    let window = laid.items_in(around(laid.rows() - H, H));
    assert!(
        window.len() > 10 && window.clone().all(|i| laid.rows_of(i).is_some()),
        "the items of the window are laid"
    );
    assert!(
        cycled.laid <= window.len() + COUNT_BYTES / 64
            && laid.held() <= 3 * (window.len() + COUNT_BYTES / 64),
        "the cycle lays its window and the part that it counts: {} items, {} rows",
        cycled.laid,
        laid.held()
    );
}

/// A thread of `n` items, two of them tool runs, laid and counted.
fn counted_thread(n: usize) -> (Threads, At) {
    let (mut threads, at) = (thread(0), times::now());
    let run = |i: usize| Msg::Tool {
        key: key(),
        tool: tool(&format!("t{i}"), ToolState::Done),
    };
    work_in(
        &mut threads,
        KEY,
        [
            run(0),
            Msg::Item {
                key: key(),
                item: Item::Agent("An answer.".into()),
            },
        ],
        at,
    );
    work_in(
        &mut threads,
        KEY,
        (2..n / 2)
            .map(|i| Msg::Item {
                key: key(),
                item: Item::Agent(format!("message {i}")),
            })
            .chain([run(1)]),
        at,
    );
    work_in(
        &mut threads,
        KEY,
        (n / 2 + 1..n).map(|i| Msg::Item {
            key: key(),
            item: Item::Agent(format!("message {i}")),
        }),
        at,
    );
    while threads[KEY].laid().counts_left() {
        cycle(&mut threads);
    }
    (threads, at)
}

/// Ten events of the thread `KEY` of `n` items: steps, a question, an answer that streams, a tool
/// run, a session, a replay and the end of the turn.
fn events_of(n: usize) -> Vec<Msg> {
    vec![
        Msg::Step {
            key: key(),
            item: 0,
            step: Some(0),
        },
        Msg::Step {
            key: key(),
            item: n / 2,
            step: Some(0),
        },
        Msg::Send {
            key: key(),
            out: question(),
            known: None,
        },
        Msg::Text {
            key: key(),
            text: "An answer ".into(),
        },
        Msg::Text {
            key: key(),
            text: "that **streams**.".into(),
        },
        Msg::Tool {
            key: key(),
            tool: tool("t2", ToolState::Running),
        },
        Msg::Tool {
            key: key(),
            tool: tool("t2", ToolState::Done),
        },
        Msg::Session {
            key: key(),
            id: "s".into(),
            resumed: true,
        },
        Msg::Replay {
            key: key(),
            user: false,
            text: "An earlier answer.".into(),
        },
        Msg::TurnEnd {
            key: key(),
            stop: "end_turn".into(),
            held: false,
        },
    ]
}

/// The work of each of ten events on a thread of `n` items, and of the cycle after them; the rows
/// that the cycle lays are the rows of the items.
fn event_works(n: usize) -> Vec<Work> {
    let (mut threads, at) = counted_thread(n);
    let msgs = events_of(n);
    let mut works: Vec<Work> = msgs
        .into_iter()
        .map(|msg| work(&mut threads, msg, at))
        .collect();
    assert!(threads[KEY].laid().counts_left());
    works.push(Work {
        bytes: 0,
        ..cycle(&mut threads)
    });
    assert!(
        !threads[KEY].laid().counts_left(),
        "one cycle counts the changed items"
    );
    update(
        &mut threads,
        Msg::Settle {
            key: key(),
            rows: 0..usize::MAX,
        },
        at,
    );
    let th = &threads[KEY];
    assert_eq!(th.laid().len(), th.items.len());
    for i in 0..th.items.len() {
        assert_eq!(
            th.laid().rows_of(i),
            Some(&item_inked(&th.items[i], 60)),
            "item {i} of {n}"
        );
    }
    works
}

// MODEL-7, BUDGET-1, VIEW-1 (reviews W52X-3 and W52X-5): each event of the agent lays no item and
// visits a bounded number of entries, the same for a thread of 300 items and of 3,000: a streamed
// chunk, a tool call and its result, a fold of a step at the start and in the middle of the
// thread, the end of the turn, a resumed session that goes before the first item, a replay before
// the question that waits. After a change in the middle, the next cycle counts only its item, and
// then no item waits. After the events and a window of all rows, the rows of each item are its
// layout at the width of the pane.
#[test]
fn an_event_lays_nothing_and_visits_a_bounded_number_of_items() {
    let events = event_works;
    let (short, long) = (events(300), events(3000));
    assert_eq!(
        short, long,
        "the work of an event does not grow with the thread"
    );
    assert!(
        short[..10]
            .iter()
            .all(|w| w.laid == 0 && w.counted == 0 && w.visited <= 5),
        "an event lays nothing: {short:?}"
    );
    assert!(
        short[10].visited <= 16 && short[10].laid + short[10].counted <= 12,
        "the cycle after the events counts their items only: {short:?}"
    );
}

// MODEL-7: before the chat pane told its width, the model lays no rows; another width lays the
// items again, and the thread of another key keeps its width until its next event or cycle.
#[test]
fn the_rows_follow_the_width_of_the_pane() {
    let item = |key: &str, text: &str| Msg::Item {
        key: key.into(),
        item: Item::Error(text.into()),
    };
    let rows = |w: usize| {
        item_inked(&Item::Error("a text of some words that wraps".into()), w)
            .rows
            .len()
            + 1
    };
    let (mut threads, at) = (Threads::default(), times::now());
    update(
        &mut threads,
        item(KEY, "a text of some words that wraps"),
        at,
    );
    assert_eq!(
        (threads[KEY].laid().width(), threads[KEY].laid().len()),
        (0, 0)
    );
    update(
        &mut threads,
        Msg::Fit {
            key: key(),
            width: 40,
        },
        at,
    );
    assert_eq!(
        (
            threads[KEY].laid().width(),
            threads[KEY].laid().rows(),
            threads[KEY].laid().held()
        ),
        (40, rows(40), rows(40) - 1)
    );
    update(
        &mut threads,
        item("other", "a text of some words that wraps"),
        at,
    );
    assert_eq!(
        (
            threads["other"].laid().width(),
            threads["other"].laid().len()
        ),
        (40, 1),
        "a new thread has the width of the pane"
    );
    a_narrower_pane_lays_more_rows(&mut threads, item, rows, at);
}

/// A narrower pane lays the rows of the thread of the pane again, and a thread in the background at
/// its next item.
fn a_narrower_pane_lays_more_rows(
    threads: &mut Threads,
    item: impl Fn(&str, &str) -> Msg,
    rows: impl Fn(usize) -> usize,
    at: At,
) {
    update(
        threads,
        Msg::Fit {
            key: key(),
            width: 10,
        },
        at,
    );
    assert!(rows(10) > rows(40));
    assert_eq!(
        (
            threads[KEY].laid().rows(),
            threads[KEY].laid().held(),
            threads["other"].laid().width()
        ),
        (rows(10), rows(10) - 1, 40)
    );
    update(threads, item("other", "more"), at);
    assert_eq!(
        (
            threads["other"].laid().width(),
            threads["other"].laid().len()
        ),
        (10, 2)
    );
}

/// The question `text` goes to the thread `key` now, or with `hold`, waits for the fork of the
/// thread (FORK-13).
fn asked(text: &str, key: &str, hold: bool) -> Msg {
    let out = Outgoing {
        question: text.into(),
        text: text.into(),
        ..question()
    };
    match hold {
        true => Msg::Hold {
            key: key.into(),
            out,
        },
        false => Msg::Send {
            key: key.into(),
            out,
            known: None,
        },
    }
}

/// A cycle of the pane, 60 wide, that shows the thread `key` and lays all its items; for each item,
/// whether its laid rows are the rows of the item now.
fn laid_as_now(threads: &mut Threads, key: &str) -> Vec<bool> {
    let at = times::now();
    let fit = Msg::Fit {
        key: key.into(),
        width: 60,
    };
    update(threads, fit, at);
    for _ in 0..settles(H) {
        let rows = 0..threads[key].laid().rows();
        update(
            threads,
            Msg::Settle {
                key: key.into(),
                rows,
            },
            at,
        );
    }
    let t = &threads[key];
    let text = |inks: &ItemInks| -> Vec<String> {
        inks.rows
            .iter()
            .map(|r| r.text.trim_end().to_string())
            .collect()
    };
    (0..t.items().len())
        .map(|i| {
            let now = item_inked(&t.items()[i], 60);
            t.laid().rows_of(i).is_some_and(|r| text(r) == text(&now))
        })
        .collect()
}

// MODEL-7, FORK-1, FORK-13 (review of #132, B-1): a fork made while its thread answers shows the
// turns that ended; its first question waits for the turn. The copy at the end of the turn takes
// the place of the first one in a new list of items, and the tab lays the rows of the new items,
// not the rows that it laid for the items of the old list at the same places.
#[test]
fn a_new_copy_of_the_thread_lays_the_rows_of_its_items() {
    let (mut th, at) = (Threads::default(), times::now());
    let text = |t: &str| Msg::Text {
        key: "k".into(),
        text: t.into(),
    };
    let end = Msg::TurnEnd {
        key: "k".into(),
        stop: "end_turn".into(),
        held: false,
    };
    let copy = || Msg::Copy {
        from: "k".into(),
        to: "f".into(),
    };
    for msg in [asked("first", "k", false), text("one"), end.clone()] {
        update(&mut th, msg, at);
    }
    for msg in [asked("second", "k", false), text("tw"), copy()] {
        update(&mut th, msg, at);
    }
    assert!(laid_as_now(&mut th, "f").iter().all(|ok| *ok));
    let waits = Msg::Item {
        key: "f".into(),
        item: Item::Info("waits for the end of the turn".into()),
    };
    for msg in [asked("go", "f", true), waits] {
        update(&mut th, msg, at);
    }
    assert!(laid_as_now(&mut th, "f").iter().all(|ok| *ok));
    for msg in [text("o"), end, copy()] {
        update(&mut th, msg, at);
    }
    let items = format!("{:?}", th["f"].items().to_vec());
    assert_eq!(
        items,
        r#"[User("first"), Agent("one"), User("second"), Agent("two"), User("go"), Info("waits for the end of the turn")]"#
    );
    assert_eq!(laid_as_now(&mut th, "f"), vec![true; 6], "{items}");
}
