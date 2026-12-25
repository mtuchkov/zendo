use super::{
    Asked, Item, Items, MESSAGE_CHARS, MESSAGES, Msg, Names, Out, STEP_TIME, Told, content,
    conversation, due, pick, told,
};
use crate::core::app::ToolUse;
use crate::core::shared::items;
use std::time::Duration;
use zendo_test_support::testing;

fn taken(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

// NAMES-1, NAMES-2: the first free word of one to 12 letters, in lower case.
#[test]
fn pick_takes_the_first_free_word() {
    assert_eq!(
        pick("Parser, lexer, tokens", &[]).as_deref(),
        Some("parser")
    );
    assert_eq!(
        pick("parser lexer tokens", &taken(&["parser"])).as_deref(),
        Some("lexer")
    );
    assert_eq!(
        pick("Here are the names:\nhooks, x, layout", &[]).as_deref(),
        Some("hooks"),
        "the last line"
    );
    assert_eq!(
        pick("averyveryverylongword short", &[]).as_deref(),
        Some("short")
    );
    assert_eq!(pick("mock", &taken(&["mock"])), None, "no free word");
    assert_eq!(pick("", &[]), None);
}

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

// NAMES-1: a question and one complete agent message, also while the turn runs; a message that is
// still streaming at the end of a running turn does not count yet.
#[test]
fn told_needs_a_question_and_a_complete_agent_message() {
    let q = Item::User("fix the parser".into());
    let m = Item::Agent("I look at the lexer.".into());
    assert_eq!(
        told(Items::from_iter([q.clone()]).told(true)),
        None,
        "no agent message"
    );
    assert_eq!(
        told(Items::from_iter([m.clone()]).told(false)),
        None,
        "no question"
    );
    assert_eq!(
        told(Items::from_iter([q.clone(), m.clone()]).told(true)),
        None,
        "the message still streams"
    );
    assert_eq!(
        told(Items::from_iter([q.clone(), m.clone()]).told(false)),
        Some(34),
        "the turn ended"
    );
    assert_eq!(
        told(Items::from_iter([q.clone(), m.clone(), tools(&["Read a.rs"])]).told(true)),
        Some(43),
        "a tool call ends the message; its title counts"
    );
}

// NAMES-1, NAMES-10: the first question comes at once; the next one after 200 more characters or
// 30 s more of a running turn with something new.
#[test]
fn due_after_200_characters_or_30_seconds() {
    let t0 = testing::now();
    let s = |n| Duration::from_secs(n);
    assert!(due(10, None, None, t0), "first question");
    let last = Asked { size: 100, at: t0 };
    assert!(
        !due(299, None, Some(&last), t0 + s(99)),
        "199 more characters, no turn"
    );
    assert!(due(300, None, Some(&last), t0), "200 more characters");
    assert!(
        !due(101, Some(t0), Some(&last), t0 + s(29)),
        "29 s of the turn"
    );
    assert!(
        due(101, Some(t0), Some(&last), t0 + s(30)),
        "30 s of the turn"
    );
    assert!(!due(100, Some(t0), Some(&last), t0 + s(60)), "nothing new");
    assert!(
        !due(101, Some(t0 + s(20)), Some(&last), t0 + s(40)),
        "the turn runs 20 s only"
    );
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

// COMP-4, NAMES-1: the component asks no name for a conversation with no question of the user, or
// with no complete agent message yet, and keeps nothing of it.
#[test]
fn the_names_ask_only_for_a_told_conversation() {
    let (t0, mut names) = (testing::now(), Names::default());
    let check = |asked, complete| Msg::Check {
        n: 1,
        id: "s".into(),
        told: Told {
            asked,
            complete,
            size: 50,
        },
        busy: None,
        now: t0,
    };
    assert_eq!(names.update(check(false, true)), [], "no question");
    assert_eq!(names.update(check(true, false)), [], "no complete message");
    assert_eq!(names.asked_size("s"), None, "nothing is kept");
}

// COMP-4, NAMES-10: the component alone asks once for a conversation, and again only when it is
// due; the time of the next question follows the last one.
#[test]
fn the_names_ask_when_a_question_is_due() {
    let (t0, mut names) = (testing::now(), Names::default());
    let check = |size, now| Msg::Check {
        n: 1,
        id: "s".into(),
        told: Told {
            asked: true,
            complete: true,
            size,
        },
        busy: Some(t0),
        now,
    };
    assert_eq!(names.next_at("s", t0), None, "no question yet");
    assert_eq!(
        names.update(check(50, t0)),
        [Out::Ask {
            n: 1,
            id: "s".into()
        }]
    );
    assert_eq!(
        names.asked_size("s"),
        Some(50),
        "the size of the conversation at the question is kept; `next_at` tells its time"
    );
    assert_eq!(names.next_at("s", t0), Some(t0 + STEP_TIME));
    assert_eq!(
        names.update(check(60, t0 + Duration::from_secs(10))),
        [],
        "not due yet"
    );
    assert_eq!(
        names.update(check(60, t0 + STEP_TIME)),
        [Out::Ask {
            n: 1,
            id: "s".into()
        }],
        "the turn ran 30 s"
    );
}

// COMP-4, NAMES-2, NAMES-17: an answer names the session with its first free word, and only while
// the session is still open for a name.
#[test]
fn an_answer_names_the_session_while_it_is_open() {
    let mut names = Names::default();
    let answer = |open| Msg::Answer {
        id: "s".into(),
        open,
        taken: taken(&["parser"]),
        answer: "parser lexer".into(),
    };
    assert_eq!(
        names.update(answer(true)),
        [Out::Named {
            id: "s".into(),
            name: "lexer".into()
        }]
    );
    assert_eq!(
        names.update(answer(false)),
        [],
        "the session changed or has a name"
    );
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
