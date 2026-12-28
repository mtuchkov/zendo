use super::{CHANGES, Instant, Item, Items, told_size};
use crate::core::shared;
use crate::core::shared::ToolUse;
use crate::core::shared::agent as crate_agent;
use crate::core::shared::agent::ToolState;
use proptest::collection;
use proptest::prelude::{
    Just, ProptestConfig, Strategy, any, prop_assert_eq, prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use std::rc::Rc;
use std::time::Duration;
use zendo_test_support::testing;

fn agent(s: &str) -> Item {
    Item::Agent(s.into())
}

// VIEW-6, BUDGET-1: each item has a stamp that a change of it raises; a change of one item leaves
// the stamps of the others as they were.
#[test]
fn a_change_of_an_item_raises_only_its_stamp() {
    let mut items = Items::default();
    items.push(agent("a"));
    items.push(agent("b"));
    let before = items.stamps();
    assert!(before[0] != before[1] && before[0] != 0, "{before:?}");
    items.change_last(
        |_| true,
        |it| {
            if let Item::Agent(s) = it {
                s.push('c')
            }
        },
    );
    assert_eq!(
        items.stamps()[0],
        before[0],
        "the first item did not change"
    );
    assert!(items.stamps()[1] > before[1], "the last item changed");
    assert!(matches!(&items[1], Item::Agent(s) if s == "bc"));
}

// VIEW-6: an item that the test does not take keeps its stamp.
#[test]
fn an_item_that_is_not_taken_keeps_its_stamp() {
    let mut items = Items::default();
    items.push(agent("a"));
    let before = items.stamp(0);
    assert!(
        items
            .change_last(|it| matches!(it, Item::User(_)), |_| ())
            .is_none()
    );
    assert!(
        items
            .change(0, |it| matches!(it, Item::User(_)), |_| ())
            .is_none()
    );
    assert_eq!(items.stamp(0), before);
    assert!(
        items
            .change(0, |it| matches!(it, Item::Agent(_)), |_| ())
            .is_some()
    );
    assert!(items.stamp(0) > before);
}

// VIEW-6, BUDGET-1: the changes since a stamp name the first item that they changed; an insert
// changes the places of the items after it.
#[test]
fn the_changes_since_a_stamp_name_their_first_item() {
    let mut items = Items::default();
    (0..5).for_each(|i| items.push(agent(&i.to_string())));
    let seen = items.last_change();
    assert_eq!(items.changed_since(seen), None, "nothing changed");
    assert!(items.change(3, |_| true, |_| ()).is_some());
    assert_eq!(items.changed_since(seen), Some(3));
    items.push(agent("5"));
    assert_eq!(items.changed_since(seen), Some(3));
    let seen = items.last_change();
    items.insert(1, agent("x"));
    assert_eq!(items.changed_since(seen), Some(1));
    assert_eq!(items.len(), 7);
    assert_eq!(items.stamps().len(), 7);
}

// BUDGET-1, VIEW-6: the log of the changes is bounded; a stamp older than the log gets all items as
// changed, also when the change of an early item left the log.
#[test]
fn a_stamp_older_than_the_log_gets_all_items() {
    let mut items = Items::default();
    items.push(agent("a"));
    let seen = items.last_change();
    (0..CHANGES + 1).for_each(|_| assert!(items.change_last(|_| true, |_| ()).is_some()));
    assert_eq!(items.changed_since(seen), Some(0));
    assert_eq!(items.changed_since(items.last_change()), None);
    let mut items = Items::default();
    ["a", "b", "c"]
        .into_iter()
        .for_each(|s| items.push(agent(s)));
    let seen = items.last_change();
    assert!(items.change(1, |_| true, |_| ()).is_some());
    (0..CHANGES).for_each(|i| items.push(agent(&i.to_string())));
    assert!(
        items.changed_since(seen).is_some_and(|i| i <= 1),
        "the change of item 1 left the log: {:?}",
        items.changed_since(seen)
    );
}

// VIEW-6: text appended to a message raises its stamp only; another item takes none.
#[test]
fn an_append_raises_the_stamp_of_its_message() {
    let mut items = Items::new(7);
    ["a", "b"].into_iter().for_each(|s| items.push(agent(s)));
    items.push(Item::Info("i".into()));
    let before = items.stamps();
    assert!(items.append(1, |_| true, "!"));
    assert!(!items.append(2, |_| true, "!"), "no message");
    assert!(
        !items.append(0, |it| matches!(it, Item::User(_)), "!"),
        "the test does not take it"
    );
    assert!(items.stamps()[1] > before[1]);
    assert_eq!(
        (items.stamps()[0], items.stamps()[2]),
        (before[0], before[2])
    );
    assert!(matches!(&items[1], Item::Agent(s) if s == "b!"));
    assert_eq!(items.number(), 7);
}

// VIEW-6, BUDGET-1: an item that goes before the first one keeps the places, the stamps and the
// log of the others; the list counts it in `fronts`.
#[test]
fn an_item_before_the_first_keeps_the_others() {
    let mut items = Items::default();
    ["a", "b", "c"]
        .into_iter()
        .for_each(|s| items.push(agent(s)));
    let (stamps, seen) = (items.stamps(), items.last_change());
    items.change(1, |_| true, |_| ());
    items.insert(0, Item::Info("resumed".into()));
    assert_eq!(items.fronts(), 1);
    assert_eq!(
        items.changed_since(seen),
        Some(2),
        "the change of `b`, now the item 2"
    );
    assert_eq!(
        (items.stamps()[1], items.stamps()[3]),
        (stamps[0], stamps[2]),
        "the others keep their stamps"
    );
    assert!(
        items.stamps()[0] > stamps[2],
        "the new item has a new stamp"
    );
    let seen = items.last_change();
    items.insert(0, Item::Info("again".into()));
    assert_eq!(
        items.changed_since(seen),
        None,
        "an item before the first is no change of the others"
    );
    assert!(
        matches!(&items.to_vec()[..], [Item::Info(a), Item::Info(r), Item::Agent(_), Item::Agent(_), Item::Agent(_)] if a == "again" && r == "resumed")
    );
}

/// A change of a list of items in the property test.
#[derive(Clone, Debug)]
enum Op {
    Push(u8, u8),
    Insert(usize, u8, u8),
    Tool(usize, u8, u8),
    Close(usize),
    Answer(usize),
    Append(usize, bool),
    Mark,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        4 => (0u8..5, 0u8..8).prop_map(|(k, id)| Op::Push(k, id)),
        2 => (0usize..64, 0u8..5, 0u8..8).prop_map(|(at, k, id)| Op::Insert(at, k, id)),
        3 => (0usize..64, 0u8..8, 0u8..4).prop_map(|(at, id, c)| Op::Tool(at, id, c)),
        1 => (0usize..64).prop_map(Op::Close),
        1 => (0usize..64).prop_map(Op::Answer),
        2 => (0usize..64, any::<bool>()).prop_map(|(at, blank)| Op::Append(at, blank)),
        1 => Just(Op::Mark),
    ]
}

fn tool_use(id: u8, t0: Instant) -> ToolUse {
    let kind = if id.is_multiple_of(2) {
        "execute"
    } else {
        "read"
    };
    ToolUse {
        id: format!("t{}", id % 5),
        title: format!("T{id}"),
        kind: kind.into(),
        state: ToolState::Running,
        started: Some(t0 + Duration::from_secs(id.into())),
        ..Default::default()
    }
}

fn item(kind: u8, id: u8, t0: Instant) -> Item {
    let ask = || {
        shared::Ask::new(
            1,
            vec![crate_agent::Question {
                field: "f".into(),
                text: "Which?".into(),
                choices: vec![],
                many: false,
                other: None,
            }],
        )
    };
    match kind {
        0 => Item::User(format!("u{id}")),
        1 => Item::Agent(if id.is_multiple_of(3) {
            " ".into()
        } else {
            format!("a{id}")
        }),
        2 => Item::Tools {
            uses: vec![tool_use(id, t0)],
            started: t0,
            took: None,
        },
        3 => Item::Question(Box::new(ask())),
        _ => Item::Info(format!("i{id}")),
    }
}

/// `op` on `items`, and on `from`, the first item of the conversation as `Items` keeps it.
fn apply(items: &mut Items, from: &mut Option<usize>, op: &Op, t0: Instant) {
    let at = |i: usize| i % items.len().max(1);
    match *op {
        Op::Push(k, id) => items.push(item(k, id, t0)),
        Op::Insert(i, k, id) => {
            // An item before the first item of the conversation moves it; one at its place is in it.
            let i = i % (items.len() + 1);
            *from = from.map(|f| if i < f { f + 1 } else { f });
            items.insert(i, item(k, id, t0));
        }
        Op::Tool(i, id, c) => drop(items.change(
            at(i),
            |it| matches!(it, Item::Tools { .. }),
            |it| {
                let Item::Tools { uses, .. } = it else { return };
                match c {
                    0 => uses.push(tool_use(id, t0)),
                    1 => uses[0].state = ToolState::Done,
                    2 => {
                        uses[0].kind = if uses[0].kind == "execute" {
                            "read".into()
                        } else {
                            "execute".into()
                        }
                    }
                    _ => uses[0].title.push('ü'),
                }
            },
        )),
        Op::Close(i) => drop(items.change(
            at(i),
            |_| true,
            |it| {
                if let Item::Tools { took, .. } = it {
                    *took = Some(Duration::from_secs(1))
                }
            },
        )),
        Op::Answer(i) => drop(items.change(
            at(i),
            |_| true,
            |it| {
                if let Item::Question(a) = it {
                    a.done = true
                }
            },
        )),
        Op::Append(i, blank) => drop(items.append(at(i), |_| true, if blank { " " } else { "ö" })),
        Op::Mark => {
            items.new_conversation();
            *from = Some(items.len());
        }
    }
}

/// The answers of `items` as a walk of all items gives them.
fn walk_answers(items: &[Item], from: usize, t0: Instant) -> String {
    let tool = |id: &str| {
        items.iter().rposition(
            |it| matches!(it, Item::Tools { uses, .. } if uses.iter().any(|u| u.id == id)),
        )
    };
    let open: Vec<usize> = (0..items.len())
        .filter(|&i| matches!(items[i], Item::Tools { took: None, .. }))
        .collect();
    let question = items.iter().rposition(|it| matches!(it, Item::Question(_)));
    let user = items.iter().rposition(|it| matches!(it, Item::User(_)));
    let stepping =
        |it: &Item| matches!(it, Item::Tools { uses, .. } if uses.iter().any(|u| !u.state.ended()));
    let running = items
        .iter()
        .rposition(stepping)
        .filter(|i| user.is_none_or(|u| u < *i));
    let uses = || {
        items
            .iter()
            .filter_map(|it| {
                if let Item::Tools { uses, .. } = it {
                    Some(uses)
                } else {
                    None
                }
            })
            .flatten()
    };
    let command = |at: Instant, running: bool| {
        uses()
            .filter(|u| u.kind == "execute" && !(running && u.state.ended()))
            .filter_map(|u| u.started)
            .filter(|s| *s <= at)
            .max()
    };
    let told = |busy: bool| {
        let part = &items[from.min(items.len())..];
        let complete = |(k, i): (usize, &Item)| {
            matches!(i, Item::Agent(s) if !s.trim().is_empty())
                && (!busy || from + k + 1 < items.len())
        };
        (
            part.iter().any(|i| matches!(i, Item::User(_))),
            part.iter().enumerate().any(complete),
            part.iter().map(told_size).sum::<usize>(),
        )
    };
    let commands: Vec<_> = (0..10)
        .map(|s| {
            (
                command(t0 + Duration::from_secs(s), false),
                command(t0 + Duration::from_secs(s), true),
            )
        })
        .collect();
    format!(
        "{:?} {open:?} {question:?} {user:?} {running:?} {commands:?} {:?} {:?} {from}",
        (0..5).map(|i| tool(&format!("t{i}"))).collect::<Vec<_>>(),
        told(false),
        told(true)
    )
}

/// The same answers from the index of `items`.
fn index_answers(items: &Items, t0: Instant) -> String {
    let commands: Vec<_> = (0..10)
        .map(|s| {
            (
                items.command_before(t0 + Duration::from_secs(s), false),
                items.command_before(t0 + Duration::from_secs(s), true),
            )
        })
        .collect();
    let told = |busy| {
        let t = items.told(busy);
        (t.asked, t.complete, t.size)
    };
    let tools: Vec<_> = (0..5).map(|i| items.tool(&format!("t{i}"))).collect();
    format!(
        "{tools:?} {:?} {:?} {:?} {:?} {commands:?} {:?} {:?} {}",
        items.open_tools(),
        items.last_question(),
        items.last_user(),
        items.running_run(),
        told(false),
        told(true),
        items.name_from()
    )
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
        ..ProptestConfig::default()
    })]

    // BUDGET-1, ACT-1, ACT-4, BG-1, NAMES-1, NAMES-4: for any changes of a list of items, the index
    // gives after each change what a walk of all items gives: the last item of each tool call, the
    // runs that run, the last question of the agent and of the user, the newest command before a
    // time, and the conversation for a name from its first item.
    #[test]
    fn the_index_answers_as_a_walk_of_the_items(ops in collection::vec(op(), 1..60)) {
        let (mut items, mut from, t0) = (Items::default(), None, testing::now());
        for op in &ops {
            apply(&mut items, &mut from, op, t0);
            prop_assert_eq!(index_answers(&items, t0), walk_answers(&items.to_vec(), from.unwrap_or(0), t0), "{:?}", ops);
        }
    }
}

// VIEW-6, BUDGET-1 (plan W4.5): the view shares an item with the list, with no copy of its text; a
// change of the item leaves the view the item as it was, and the list has the change.
#[test]
fn a_shared_item_is_no_copy_and_keeps_its_text_through_a_change() {
    let mut items: Items = [Item::Agent("one".into()), Item::User("two".into())]
        .into_iter()
        .collect();
    let (a, b) = (
        items.shared(0).expect("an item"),
        items.shared(0).expect("an item"),
    );
    assert!(Rc::ptr_eq(&a, &b), "the same item, not a copy");
    assert!(items.shared(2).is_none());
    assert!(items.append(0, |_| true, " more"));
    assert!(
        matches!((&*a, &items[0]), (Item::Agent(old), Item::Agent(new)) if old == "one" && new == "one more")
    );
}

fn tool_calls(titles: &[&str]) -> Item {
    let uses = titles
        .iter()
        .map(|t| ToolUse {
            id: t.to_string(),
            title: t.to_string(),
            kind: "read".into(),
            ..Default::default()
        })
        .collect();
    Item::Tools {
        uses,
        started: testing::now(),
        took: None,
    }
}

// NAMES-1: a question and one complete agent message, also while the turn runs; a message that is
// still streaming at the end of a running turn does not count yet.
#[test]
fn the_size_needs_a_question_and_a_complete_agent_message() {
    let q = Item::User("fix the parser".into());
    let m = Item::Agent("I look at the lexer.".into());
    assert_eq!(
        (Items::from_iter([q.clone()]).told(true)).size_to_name(),
        None,
        "no agent message"
    );
    assert_eq!(
        (Items::from_iter([m.clone()]).told(false)).size_to_name(),
        None,
        "no question"
    );
    assert_eq!(
        (Items::from_iter([q.clone(), m.clone()]).told(true)).size_to_name(),
        None,
        "the message still streams"
    );
    assert_eq!(
        (Items::from_iter([q.clone(), m.clone()]).told(false)).size_to_name(),
        Some(34),
        "the turn ended"
    );
    assert_eq!(
        (Items::from_iter([q.clone(), m.clone(), tool_calls(&["Read a.rs"])]).told(true))
            .size_to_name(),
        Some(43),
        "a tool call ends the message; its title counts"
    );
}

// FORK-24: an item that a fork shares is the item of its thread, with no copy; a change of it in
// the fork changes a copy, and the thread keeps its item.
#[test]
fn a_shared_item_is_no_copy_until_it_changes() {
    let mut thread = Items::default();
    thread.push(Item::Agent("one".into()));
    let mut fork = Items::new(1);
    fork.push_shared(thread.shared(0).unwrap());
    assert!(Rc::ptr_eq(
        &thread.shared(0).unwrap(),
        &fork.shared(0).unwrap()
    ));
    assert_eq!(
        fork.told(false).size,
        thread.told(false).size,
        "it counts as its own"
    );
    assert!(fork.append(0, |_| true, " two"));
    let texts = format!("{:?} {:?}", thread[0], fork[0]);
    assert_eq!(texts, r#"Agent("one") Agent("one two")"#);
}
