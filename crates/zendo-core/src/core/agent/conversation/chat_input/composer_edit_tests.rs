//! The chat input alone (COMP-4).
use super::{ChatAct, Composer, DateFormat, EditMsg, EditOut, Sent, update};
use crate::core::shared::At;
use crate::core::times;
use zendo_test_support::testing;

/// The time of an update at noon of `day` of December 2026.
fn noon(day: u32) -> At {
    times::noon(chrono::NaiveDate::from_ymd_opt(2026, 12, day).expect("a date"))
}

fn ty(c: char) -> EditMsg {
    EditMsg::Type {
        c,
        dates: DateFormat::default(),
    }
}

// COMP-4, TEXT-1, HISTORY-5: the chat input alone: it types, deletes, and on its first row `up`
// takes the message before; the clipboard goes to the parent.
#[test]
fn the_chat_input_runs_alone() {
    let mut c = Composer::default();
    for ch in "hi".chars() {
        update(&mut c, ty(ch), times::now());
    }
    let act = |act, history| EditMsg::Act {
        act,
        width: 40,
        history,
    };
    update(&mut c, act(ChatAct::Backspace, Vec::new()), times::now());
    assert_eq!(c.input().text(), "h");
    let before = Sent {
        text: "old".into(),
        at: testing::clock().1,
        chips: Vec::new(),
        merged: None,
    };
    update(&mut c, act(ChatAct::Up, vec![before]), times::now());
    assert_eq!(c.input().text(), "old", "the message before");
    let pasted = update(&mut c, act(ChatAct::Paste, Vec::new()), times::now());
    assert_eq!(pasted, [EditOut::Paste]);
}

// COMP-4, TEXT-15, MSG-3 (#360): `//` at the start of a word becomes the date of the time that
// `update` gets, not a date of the message.
#[test]
fn the_chat_input_types_the_date_of_the_update() {
    let typed = |day| {
        let mut c = Composer::default();
        for ch in "a //".chars() {
            update(&mut c, ty(ch), noon(day));
        }
        c.input().text()
    };
    let first = typed(1);
    assert!(
        first.starts_with("a 2026-12-01"),
        "the date of the update: {first}"
    );
    let second = typed(2);
    assert!(
        second.starts_with("a 2026-12-02"),
        "the date of another update: {second}"
    );
}

// INTER-14, HISTORY-5, HISTORY-6 (C-6 of #132): each `up` and `down` in the history tells which
// message it brings into the input and which one it leaves, so the thread takes back only the
// message that shows and gives back each one that the browse passed.
#[test]
fn the_history_tells_the_message_that_it_brings_and_the_one_that_it_leaves() {
    let mut c = Composer::default();
    let sent = |t: &str| Sent {
        text: t.into(),
        at: testing::clock().1,
        chips: Vec::new(),
        merged: None,
    };
    let history = vec![sent("a"), sent("b")];
    let mut key = |act| {
        let msg = EditMsg::Act {
            act,
            width: 40,
            history: history.clone(),
        };
        update(&mut c, msg, times::now())
    };
    let brought = |t: &str| EditOut::Recalled(t.into());
    let left = |t: &str| EditOut::Unrecalled(t.into());
    assert_eq!(key(ChatAct::Up), [brought("b")]);
    assert_eq!(key(ChatAct::Up), [left("b"), brought("a")]);
    assert_eq!(key(ChatAct::Down), [left("a"), brought("b")]);
    assert_eq!(key(ChatAct::Down), [left("b")], "back to the draft");
}
