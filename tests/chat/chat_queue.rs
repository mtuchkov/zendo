//! The queue of the chat: a question while the agent answers waits, and goes when the turn ends.

use crate::common;
use common::{app, draw, key, repo, typ, until};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item};
use zendo::keys::KeyCode;
use zendo::runtime::Driver as App;

fn users(a: &App) -> usize {
    query::agent(a).threads().get(CHAT_KEY).map_or(0, |t| {
        t.items()
            .iter()
            .filter(|i| matches!(i, Item::User(_)))
            .count()
    })
}

/// A chat with no note open: the mock agent answers and proposes no edit.
fn chat(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    (root, a)
}

// CLAUDE-66: a question while the agent answers goes to the queue, shows there, and goes to the agent
// when the turn ends.
#[tokio::test]
async fn a_question_while_the_agent_answers_waits_in_the_queue() {
    let (root, mut a) = chat("queue-waits");
    typ(&mut a, "first");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "second");
    key(&mut a, KeyCode::Enter);
    assert_eq!(users(&a), 1, "the second question waits");
    assert_eq!(
        query::agent(&a).threads()[CHAT_KEY]
            .waiting_messages()
            .len(),
        1
    );
    assert_eq!(
        common::input::text(&a),
        "",
        "the input is free for the next one"
    );
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(
        screen.contains("queued") && screen.contains("second"),
        "the queue shows:\n{screen}"
    );
    until(&mut a, "the second question in the chat", |a| users(a) == 2).await;
    until(&mut a, "the end of the turn", |a| {
        query::agent(a).threads()[CHAT_KEY].busy().is_none()
    })
    .await;
    assert!(
        query::agent(&a).threads()[CHAT_KEY]
            .waiting_messages()
            .is_empty()
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-34: esc stops the answer and puts the queued questions back into the input.
#[tokio::test]
async fn esc_stops_and_puts_the_queue_back_in_the_input() {
    let (root, mut a) = chat("queue-esc");
    typ(&mut a, "first");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "second");
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    // The end of the stopped turn puts back what the agent did not read (CLAUDE-34).
    until(&mut a, "the queued question back in the input", |a| {
        common::input::text(a) == "second"
    })
    .await;
    assert!(
        query::agent(&a).threads()[CHAT_KEY]
            .waiting_messages()
            .is_empty()
    );
    until(&mut a, "the end of the turn", |a| {
        query::agent(a).threads()[CHAT_KEY].busy().is_none()
    })
    .await;
    assert_eq!(users(&a), 1, "nothing more went");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-34, CLAUDE-68: a pasted text sent alone while the agent answers waits in the queue; esc
// puts it back into the input as the chip only, with no question of zendo after it (issue #78).
#[tokio::test]
async fn a_queued_paste_comes_back_into_the_input_as_its_chip_only() {
    let (root, mut a) = chat("queue-paste-back");
    typ(&mut a, "first");
    key(&mut a, KeyCode::Enter);
    a.on_paste("one\ntwo\n".into());
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::agent(&a).threads()[CHAT_KEY]
            .waiting_messages()
            .len(),
        1,
        "the paste waits in the queue"
    );
    key(&mut a, KeyCode::Esc);
    // The end of the stopped turn puts back what the agent did not read (CLAUDE-34).
    until(&mut a, "the paste back in the input", |a| {
        !common::input::text(a).is_empty()
    })
    .await;
    let text = common::input::text(&a);
    assert_eq!(
        text.trim_end(),
        "⟦one two · 2 lines⟧",
        "only the chip is back in the input"
    );
    until(&mut a, "the end of the turn", |a| {
        query::agent(a).threads()[CHAT_KEY].busy().is_none()
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}
