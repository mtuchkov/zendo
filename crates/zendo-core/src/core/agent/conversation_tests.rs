//! The conversation alone (COMP-4): its model and a message, then its outs and its facts, with no
//! other component.
use super::chat_input::Msg as ChatMsg;
use super::transcript::Msg as T;
use super::{Conversation, Msg, Out};

use crate::core::shared::agent::{self, session_key};
use crate::core::shared::state::{DraftChip, InputDraft};
use crate::core::shared::{At, Item, Outgoing};
use crate::core::times;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

fn at() -> At {
    times::now()
}

fn question(q: &str) -> Outgoing {
    Outgoing {
        question: q.into(),
        text: q.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
        instructions: None,
    }
}

// COMP-3, COMP-7, ADR 0008: the prompt of a question goes up as a command for the agent, as plain
// data; the agent group sends it through the connection.
#[test]
fn the_prompt_of_a_question_goes_up_as_a_command_for_the_agent() {
    let mut c = Conversation::default();
    let send = Msg::thread_send(session_key(0), question("why"), None);
    let outs = c.update(send, at());
    let prompt =
        |o: &Out| matches!(o, Out::Send(agent::Cmd::Prompt { text, .. }) if text.contains("why"));
    assert!(outs.iter().any(prompt), "{outs:?}");
    assert!(c.answers(), "the thread answers");
}

// CLAUDE-47, COMP-7: the questions of the queue of an agent session go back into its chat input in
// the group; those of another thread go up to the root.
#[test]
fn the_queue_of_a_session_goes_back_into_its_input_in_the_group() {
    let mut c = Conversation::default();
    let key = session_key(1);
    c.update(Msg::thread_send(key.clone(), question("first"), None), at());
    c.update(Msg::thread_ask(key.clone(), question("second")), at());
    let outs = c.update(Msg::thread_take_queue(key), at());
    assert!(
        !outs.iter().any(|o| matches!(o, Out::Queued { .. })),
        "{outs:?}"
    );
    assert!(c.input_text(1).contains("second"), "{:?}", c.input_text(1));
    c.update(Msg::thread_send("other".into(), question("a"), None), at());
    c.update(Msg::thread_ask("other".into(), question("b")), at());
    let outs = c.update(Msg::thread_take_queue("other".into()), at());
    let queued =
        |o: &Out| matches!(o, Out::Queued { key, parts } if key == "other" && parts == &["b"]);
    assert!(outs.iter().any(queued), "{outs:?}");
}

// HANDOFF-1, HANDOFF-6, COMP-3: the session view that waits tells the agent group its slots, which
// it maps to their threads; a turn that does not stop in time says so after the start.
#[test]
fn the_waiting_view_tells_its_slots_and_a_late_stop_after_the_start() {
    let (mut c, t0) = (Conversation::default(), times::now().instant);
    assert!(c.update(Msg::hold_start(2, t0), at()).is_empty());
    assert_eq!(c.hold().map(|h| h.n), Some(2));
    let outs = c.update(Msg::hold_again(t0), at());
    assert!(matches!(&outs[..], [Out::HoldCancel(2)]), "{outs:?}");
    let outs = c.update(Msg::hold_tick(t0 + Duration::from_secs(6)), at());
    assert!(
        matches!(
            &outs[..],
            [
                Out::HoldLate(2),
                Out::HoldStart {
                    n: 2,
                    stopped: true
                },
                Out::Flash(_)
            ]
        ),
        "{outs:?}"
    );
}

// CLAUDE-37, CLAUDE-38, COMP-7: the question for the name of a pasted image goes up with its
// words, and its answer goes to the chip of the image in the group.
#[test]
fn the_question_for_the_name_of_an_image_goes_up_with_its_words() {
    let (mut c, path) = (Conversation::default(), PathBuf::from("/tmp/a.png"));
    let chip = DraftChip {
        label: "⟦Image #1⟧".into(),
        file: Some(path.clone()),
        image: true,
        ..DraftChip::default()
    };
    let draft = InputDraft {
        text: "⟦Image #1⟧ ".into(),
        chips: vec![chip],
        ..InputDraft::default()
    };
    c.update(Msg::chat_load(BTreeMap::from([(1, draft)])), at());
    let outs = c.update(Msg::image_pasted(path.clone()), at());
    assert!(
        matches!(&outs[..], [Out::ImageAskApi { path: p, prompt }] if *p == path && !prompt.is_empty()),
        "{outs:?}"
    );
    let outs = c.update(Msg::image_answer(path, "red car".into()), at());
    assert!(
        outs.is_empty(),
        "the name goes to its chip in the group: {outs:?}"
    );
    assert_eq!(c.chip_labels(1), ["⟦Image: red car⟧"]);
}

// CLAUDE-47, COMP-7: the questions of a queue go back into the chat input of their session.
#[test]
fn the_questions_of_a_queue_go_back_into_the_input_of_their_session() {
    let mut c = Conversation::default();
    let back = Msg::Chat(ChatMsg::put_back(
        1,
        &["first".to_string(), "second".to_string()],
    ));
    assert!(c.update(back, at()).is_empty());
    assert_eq!(c.input_text(1), "first\nsecond");
    assert!(c.input_empty(0), "another session keeps its input");
}

// ASIDE-12, COMP-3: the input of a tab goes with the tab; the drafts of the inputs go up as plain
// data.
#[test]
fn the_input_of_a_tab_goes_and_the_drafts_go_up() {
    let mut c = Conversation::default();
    c.update(Msg::Chat(ChatMsg::put_back(7, &["tab".to_string()])), at());
    assert_eq!(c.input_text(7), "tab");
    c.update(Msg::chat_forget(7), at());
    assert!(c.input_empty(7), "{:?}", c.input_text(7));
    let outs = c.update(Msg::chat_save(), at());
    assert!(matches!(&outs[..], [Out::Drafts(_)]), "{outs:?}");
}

// COMP-3: an item of a thread changes the thread and tells nothing up.
#[test]
fn an_item_changes_its_thread_and_tells_nothing() {
    let mut c = Conversation::default();
    let item = T::Item {
        key: "k".into(),
        item: Item::Info("hi".into()),
    };
    assert!(c.update(Msg::Transcript(item), at()).is_empty());
    assert_eq!(c.threads().get("k").map(|t| t.items.len()), Some(1));
}
