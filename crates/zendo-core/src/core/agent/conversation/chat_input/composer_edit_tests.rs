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

// COMP-4, CLAUDE-71: the first char typed over the default question of an action takes its place,
// also a char that puts marks around a selection; `delete` takes the question away.
#[test]
fn a_typed_char_or_delete_takes_the_place_of_the_default_question() {
    let mut c = Composer::default();
    c.set_default("What changed?".into(), "the changes");
    assert_eq!(c.input().selected_text().as_deref(), Some("What changed?"));
    update(&mut c, ty('*'), times::now());
    assert_eq!(c.input().text(), "*", "the char in place of the question");
    update(&mut c, ty('x'), times::now());
    assert_eq!(c.input().text(), "*x");
    let mut c = Composer::default();
    c.add_chip("sel".into(), Some("text".into()), None, false);
    c.set_default("Why?".into(), "the selection");
    assert_eq!(c.input().text(), "⟦sel⟧ Why?");
    let delete = EditMsg::Act {
        act: ChatAct::Delete,
        width: 40,
        history: Vec::new(),
    };
    update(&mut c, delete, times::now());
    assert_eq!(
        (c.input().text(), c.chips().len()),
        ("⟦sel⟧ ".into(), 1),
        "delete takes only the question"
    );
}
