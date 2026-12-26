//! The question for the name of an agent session: the first message and the last ones of the
//! conversation, from a walk of its first and its last items only (NAMES-1, NAMES-4, BUDGET-1).
use super::{MESSAGE_CHARS, MESSAGES, content, conversation};
use crate::core::shared::items;
use crate::core::shared::{Item, Items, ToolUse};
use zendo_test_support::testing;

fn tools(titles: &[&str]) -> Item {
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

// NAMES-1: the question for a name has the first message and the last ones, with tool calls.
#[test]
fn the_conversation_has_the_first_and_the_last_messages() {
    let mut items = vec![Item::User("first".into())];
    items.extend((0..20).map(|i| Item::Agent(format!("a{i}"))));
    items.push(tools(&["Read a.rs", "Edit b.rs"]));
    let text = conversation(&items.into_iter().collect());
    assert!(text.starts_with("user: first\n\n"), "{text}");
    assert!(
        !text.contains("agent: a13\n")
            && text.contains("agent: a14\n")
            && text.ends_with("tools: Read a.rs; Edit b.rs"),
        "{text}"
    );
    assert_eq!(text.matches("\n\n").count(), MESSAGES - 1);
}

/// The conversation as a walk of all its items gives it: the first message and the last ones.
fn walked_conversation(items: &[Item]) -> String {
    let all: Vec<String> = items
        .iter()
        .filter_map(content)
        .map(|(k, s)| format!("{k}: {}", s.chars().take(MESSAGE_CHARS).collect::<String>()))
        .collect();
    let last = all.len().saturating_sub(MESSAGES - 1).max(1);
    all.iter()
        .take(1)
        .chain(all.iter().skip(last))
        .cloned()
        .collect::<Vec<_>>()
        .join("\n\n")
}

// NAMES-1, NAMES-4, BUDGET-1: the conversation for a name, from a walk of its first and its last
// items, is the one of a walk of all items of the Claude session now, for short and long threads
// with items that are no messages; it does not walk the middle of a long thread.
#[test]
fn the_conversation_is_the_one_of_a_walk_of_all_items() {
    let item = |i: usize| match i % 5 {
        0 => Item::User(format!("q{i}")),
        1 => Item::Info(format!("i{i}")),
        2 => tools(&["Read a.rs", "Edit b.rs"]),
        3 => Item::Error(format!("e{i}")),
        _ => Item::Agent("ü".repeat(i * 40)),
    };
    for n in 0..30 {
        for clear in [None, Some(n / 2)] {
            let mut items = Items::default();
            (0..n).for_each(|i| {
                if clear == Some(i) {
                    items.new_conversation();
                }
                items.push(item(i));
            });
            let from = items.name_from();
            assert_eq!(
                conversation(&items),
                walked_conversation(&items.to_vec()[from..]),
                "{n} items, the conversation from {from}"
            );
        }
    }
    let items: Items = (0..4000).map(item).collect();
    let before = items::items_walked();
    conversation(&items);
    assert!(
        items::items_walked() - before < 40,
        "the first and the last items only"
    );
}
