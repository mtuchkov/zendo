//! The history of the messages of the user: per zendo session, the common history after `ctrl-n`,
//! and `up` and `down` in the chat input (docs/zendo/chat-history.md).

use crate::common;
use crate::common::session_key;
use crate::start_instructions;
use common::{app, ctrl, key, repo, typ, until};
use std::fs;
use std::path::Path;
use zendo::core::app::query;
use zendo::core::app::{Focus, Item, info};
use zendo::core::shared::session;
use zendo::core::{agent, app as core_app};
use zendo::keys::KeyCode;
use zendo::runtime::Driver as App;

const A: &str = "docs/notes/2026-11-18-a.md";

/// Send a message from the chat input and wait until the agent is idle again.
async fn send(a: &mut App, q: &str) {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of each turn", |a| {
        query::agent(a)
            .threads()
            .values()
            .all(|t| t.busy().is_none())
    })
    .await;
}

fn input(a: &App) -> String {
    common::input::text(a)
}

// HISTORY-1, HISTORY-5, HISTORY-6: `up` brings back the messages of the session, newest first;
// `down` goes forward and then brings back the draft.
#[tokio::test]
async fn up_and_down_go_through_the_messages_of_the_session() {
    let root = repo("history-arrows", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.open_panel();
    send(&mut a, "first question").await;
    send(&mut a, "second question").await;
    typ(&mut a, "draft");
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "second question");
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "first question");
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "first question", "nothing before the oldest");
    key(&mut a, KeyCode::Down);
    assert_eq!(input(&a), "second question");
    key(&mut a, KeyCode::Down);
    assert_eq!(input(&a), "draft");
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-2, HISTORY-4: `ctrl-n` merges the messages of a session into the common history, by
// time. A thread that started before the merge does not see them; its next new thread does.
#[tokio::test]
async fn ctrl_n_merges_the_session_into_the_common_history_by_time() {
    let root = repo("history-merge", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.switch_session(0);
    send(&mut a, "a one").await;
    a.switch_session(1);
    send(&mut a, "b two").await;
    a.switch_session(0);
    send(&mut a, "a three").await;
    ctrl(&mut a, 'n');
    a.switch_session(1);
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "b two");
    key(&mut a, KeyCode::Up);
    assert_eq!(
        input(&a),
        "b two",
        "the thread of session 2 started before the merge"
    );
    key(&mut a, KeyCode::Down);
    ctrl(&mut a, 'n');
    let mut seen = Vec::new();
    for _ in 0..3 {
        key(&mut a, KeyCode::Up);
        seen.push(input(&a));
    }
    assert_eq!(
        seen,
        ["a three", "b two", "a one"],
        "the new thread sees the common history, by time"
    );
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-3: the histories stay in `.zendo/db.json` and come back after a restart.
#[tokio::test]
async fn the_history_comes_back_after_a_restart() {
    let root = repo("history-restart", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.switch_session(2);
    send(&mut a, "kept for later").await;
    drop(a);
    assert!(
        fs::read_to_string(root.join(".zendo/db.json"))
            .unwrap()
            .contains("kept for later")
    );
    let mut b = app(&root);
    b.open_panel();
    b.focus_on(Focus::Claude);
    key(&mut b, KeyCode::Up);
    assert_eq!(input(&b), "kept for later");
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-7, HISTORY-5: a pasted text chip goes into the history; `up` brings it back as a chip
// with its text, and the text goes again as context.
#[tokio::test]
async fn up_brings_a_text_chip_back_as_a_chip() {
    let root = repo("history-chips", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "why ");
    a.on_paste("fn main() {\n    panic!(\"no\");\n}\n".into());
    let label = common::input::chips(&a)[0].clone();
    send(&mut a, "now").await;
    assert!(common::input::chips(&a).is_empty());
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), format!("why {label} now"));
    let chips = common::input::chips(&a);
    assert_eq!(chips.len(), 1, "the chip is a chip again");
    assert!(
        common::input::chip_text(&a, &chips[0]).is_some_and(|c| c.contains("    panic!(\"no\");")),
        "{chips:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-2: `/clear` starts a new conversation, as `ctrl-n` does: the history of the session goes
// into the common history.
#[tokio::test]
async fn clear_merges_the_session_into_the_common_history() {
    let root = repo("history-clear", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.switch_session(0);
    send(&mut a, "before clear").await;
    send(&mut a, "/clear").await;
    a.switch_session(1);
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "/clear");
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "before clear");
    let _ = fs::remove_dir_all(&root);
}

/// The questions that zendo sent to the agent, each with its session ID, from the agent log. The
/// questions of the name model have no `Question:` line, and can come at any time.
fn prompts(root: &Path) -> Vec<(String, String)> {
    let text = fs::read_to_string(root.join(".zendo/agent.log")).unwrap_or_default();
    let sent = text
        .lines()
        .filter_map(|l| l.split_once(" Stdin "))
        .filter_map(|(_, json)| serde_json::from_str::<serde_json::Value>(json).ok());
    sent.filter(|m| m["method"] == "session/prompt")
        .map(|m| {
            let blocks = m["params"]["prompt"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let text: Vec<String> = blocks
                .iter()
                .filter_map(|b| b["text"].as_str().map(str::to_string))
                .collect();
            (
                m["params"]["sessionId"].as_str().unwrap_or("").to_string(),
                text.join("\n"),
            )
        })
        .filter(|(_, text)| text.contains("Question: "))
        .collect()
}

/// The session ID of the thread of the active agent session.
fn session_id(a: &App) -> Option<String> {
    query::agent(a)
        .threads()
        .get(&info::key(a))
        .and_then(|t| t.session().map(String::from))
}

// HISTORY-8, HISTORY-9: `/new <text>` starts a new thread and sends the text to it with the context
// of the chat input; `/new` alone starts a new thread and sends nothing. zendo does `/new` itself.
#[tokio::test]
async fn new_starts_a_thread_and_sends_its_text() {
    let root = repo("history-new", &[(A, "# A\n")]);
    let mut a = app(&root);
    a.open_panel();
    send(&mut a, "first question").await;
    let old = session_id(&a).expect("a session after the first question");
    a.composer(|n| agent::Msg::input_context(n, "CONTEXT OF THE TASK".into()));
    send(&mut a, "/new second question").await;
    let new = session_id(&a).expect("a session for the new thread");
    assert_ne!(old, new, "a new thread");
    let p = prompts(&root);
    let last = p.last().expect("a prompt");
    assert_eq!(last.0, new);
    assert!(
        last.1.ends_with("Question: second question") && last.1.contains("CONTEXT OF THE TASK"),
        "{}",
        last.1
    );
    assert!(
        !p.iter().any(|(_, t)| t.contains("/new")),
        "zendo does `/new` itself: {p:?}"
    );
    let before = prompts(&root).len();
    send(&mut a, "/new").await;
    assert_eq!(prompts(&root).len(), before, "`/new` alone sends nothing");
    assert_ne!(
        session_id(&a),
        Some(new),
        "`/new` alone starts a new thread"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-10: `/new` while the session answers waits for the end of the turn, then starts the new
// thread; the turn that runs keeps its thread.
#[tokio::test]
async fn new_waits_for_the_turn_end() {
    let root = repo("history-new-queue", &[(A, "# A\n")]);
    let mut a = app(&root);
    answering(&mut a);
    typ(&mut a, "/new after the turn");
    key(&mut a, KeyCode::Enter);
    let kept = query::agent(&a)
        .threads()
        .get(&info::key(&a))
        .is_some_and(|t| {
            t.busy().is_some()
                && t.queue().len() == 1
                && t.items()
                    .iter()
                    .any(|i| matches!(i, Item::User(q) if q == "first question"))
        });
    assert!(kept, "the turn keeps its thread, and `/new` waits");
    until(&mut a, "the end of each turn and queue", |a| {
        query::agent(a)
            .threads()
            .values()
            .all(|t| t.busy().is_none() && t.queue().is_empty())
    })
    .await;
    let p = prompts(&root);
    let (first, last) = (&p[0], p.last().unwrap());
    assert!(last.1.ends_with("Question: after the turn"), "{}", last.1);
    assert_ne!(last.0, first.0, "the queued text goes to the new thread");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// The chat answers a question. The events of the agent reach the app only in `until`, so the
/// turn runs for the app until the test calls it: no slow turn of the mock agent is needed.
fn answering(a: &mut App) {
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(a, "first question");
    key(a, KeyCode::Enter);
    assert!(
        query::agent(a)
            .threads()
            .get(&info::key(a))
            .is_some_and(|t| t.busy().is_some()),
        "the turn runs"
    );
}

// HISTORY-10, CLAUDE-9: a question in the queue behind `/new` is the first question of the new
// thread: its session starts with the start instructions of the repository, as the session of the
// old thread did, and the question does not carry them.
#[tokio::test]
async fn a_question_behind_a_queued_new_is_the_first_of_the_new_thread() {
    let root = repo("history-new-then-question", &[(A, "# A\n")]);
    let file = root.join(".zendo/instructions_on_session_start.md");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "The start instructions of this repository.\n").unwrap();
    let mut a = app(&root);
    a.look();
    a.open_file(root.join(A));
    answering(&mut a);
    typ(&mut a, "/new");
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "what next?");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of each turn and queue", |a| {
        query::agent(a)
            .threads()
            .values()
            .all(|t| t.busy().is_none() && t.queue().is_empty())
    })
    .await;
    let p = prompts(&root);
    let (first, last) = (&p[0], p.last().unwrap());
    assert!(last.1.ends_with("Question: what next?"), "{}", last.1);
    assert_ne!(last.0, first.0, "the question goes to the new thread");
    let starts = start_instructions::starts(&root.join(".zendo/agent.log"));
    let rules = "The start instructions of this repository.\n";
    for (session, _) in [first, last] {
        let start = starts.iter().find(|s| s.session == *session);
        let text = start.and_then(|s| s.text.as_deref());
        assert_eq!(
            text,
            Some(rules),
            "each thread starts with the file: {starts:?}"
        );
    }
    assert!(
        p.iter().all(|(_, t)| !t.contains("The start instructions")),
        "no question carries the file: {p:?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// HISTORY-10, CLAUDE-34: `/new` in the queue shows as the user typed it, and `esc` puts it back
// into the chat input with `/new`.
#[tokio::test]
async fn a_queued_new_goes_back_into_the_input_as_new() {
    let root = repo("history-new-back", &[(A, "# A\n")]);
    let mut a = app(&root);
    answering(&mut a);
    typ(&mut a, "/new after the turn");
    key(&mut a, KeyCode::Enter);
    let queued: Vec<String> = query::agent(&a)
        .threads()
        .get(&info::key(&a))
        .map_or(Vec::new(), |t| {
            t.queue().iter().map(|o| o.question.clone()).collect()
        });
    assert_eq!(
        queued,
        ["/new after the turn"],
        "the queue shows the command"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(input(&a), "/new after the turn");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-28, HISTORY-11, SESSIONS-4: while Claude Code runs in the session, zendo cannot start a new
// thread: `/new` stays in the chat input, does not go to Claude Code, and zendo says why.
#[tokio::test]
async fn new_does_not_go_to_claude_code() {
    let root = repo("history-new-cli", &[(A, "# A\n")]);
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            handoff: Some(session::Command {
                program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
                args: vec![],
                claude: true,
                codex: None,
            }),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.agent_msg(agent::Msg::thread_session(
        session_key(0),
        "s1".into(),
        false,
    ));
    a.open_panel();
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    until(&mut a, "Claude Code runs", |a| query::agent(a).slot_runs(0)).await;
    a.agent_msg(agent::Msg::term_view(None));
    a.focus_on(Focus::Claude);
    typ(&mut a, "/new a task");
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        input(&a),
        "/new a task",
        "the command stays in the chat input"
    );
    // CODEXCLI-4: the mock agent is another agent: the text names the program of its hand-off.
    let said = query::agent(&a)
        .threads()
        .get(&session_key(0))
        .is_some_and(|t| {
            t.items()
                .iter()
                .any(|i| matches!(i, Item::Info(s) if s.contains("open in zendo-mock-cli")))
        });
    assert!(said, "zendo says why");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
