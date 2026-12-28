//! `ctrl-o` while the chat answers (docs/zendo/handoff.md): the waiting session view, the stop, and
//! the start of Claude Code, with the mock agent and the mock command line `zendo-mock-cli`.
use crate::common;
use crate::common::session_key;
use common::waits::{tick_until, wait_until};
use common::{ctrl, draw, key, repo, typ, until};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::app;
use zendo::core::app::Msg;
use zendo::core::app::query;
use zendo::core::app::{Focus, Item};
use zendo::core::shared::session::Command;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;

fn mock() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

/// The chat on agent session 1, with a question that the mock agent answers. The agent events do
/// not go to the app until a test calls `until`: the turn runs until then.
async fn asking(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("README.txt", "no notes\n")]);
    let mut a = App::new(app::Config {
        programs: app::Programs {
            handoff: Some(mock()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the session of the thread", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.session().is_some())
    })
    .await;
    assert!(answering(&a), "the turn runs");
    (root, a)
}

fn answering(a: &App) -> bool {
    query::agent(a)
        .threads()
        .get(&session_key(0))
        .is_some_and(|t| t.busy().is_some())
}

/// The arguments that the mock command line printed first, with no whitespace: the screen wraps
/// them at its width, and a space at the end of a row is lost there, so a test compares the words
/// with no space between them (`said`). The width of the folder of the test moves the wrap. The
/// text ends at the first line of a tick, which starts a row, so a wrap cannot split its mark, and
/// a path that holds `tick` does not end it.
fn args(a: &App) -> String {
    let raw = a.terminal_printed(0);
    raw.split_once("mock cli:")
        .map(|(_, rest)| {
            let printed = rest.split("\ntick ").next().unwrap_or(rest);
            printed.split_whitespace().collect()
        })
        .unwrap_or_default()
}

/// Whether the arguments `args` hold the words `words`, wherever the screen wrapped them.
fn said(args: &str, words: &str) -> bool {
    args.contains(&words.split_whitespace().collect::<String>())
}

/// Give the app the agent events of the turn that zendo ended, up to its end: the late messages
/// of the turn. The end of the turn takes the mark of the dropped turn away.
async fn late_events(a: &mut App) {
    until(a, "the end of the dropped turn", |a| {
        !query::agent(a).threads()[&session_key(0)].dropped()
    })
    .await;
}

fn screen(a: &mut App) -> String {
    draw(a, 160, 30).join("\n")
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
}

// HANDOFF-1, HANDOFF-2, HANDOFF-3, HANDOFF-7: ctrl-o while the chat answers shows the session view
// at once, and Claude Code starts when the turn ends, without a first prompt.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_o_during_a_turn_waits_for_its_end() {
    let (root, mut a) = asking("handoff-wait").await;
    ctrl(&mut a, 'o');
    assert!(query::agent(&a).hold().is_some(), "the session view waits");
    assert!(
        !query::agent(&a).slot_runs(0),
        "Claude Code does not start while the turn runs"
    );
    let s = screen(&mut a);
    // CODEXCLI-4: the mock agent is another agent: the text names the program of its hand-off.
    assert!(
        s.contains("zendo-mock-cli starts when the turn ends"),
        "the bottom line says why:\n{s}"
    );
    assert!(
        s.contains("again: stop the turn"),
        "the bottom line shows the stop:\n{s}"
    );
    until(&mut a, "Claude Code runs", |a| query::agent(a).slot_runs(0)).await;
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(0),
        "Claude Code shows in the session view"
    );
    assert!(query::agent(&a).hold().is_none());
    assert!(!answering(&a), "Claude Code started after the turn ended");
    until(&mut a, "the arguments of Claude Code", |a| {
        !args(a).is_empty()
    })
    .await;
    assert!(
        !said(&args(&a), "Continue"),
        "no first prompt: {}",
        args(&a)
    );
    done(&root, &mut a);
}

// HANDOFF-4, HANDOFF-5, HANDOFF-8: ctrl-o twice stops the turn; Claude Code starts with the prompt
// to continue after the turn ends.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_o_again_stops_the_turn_and_continues_in_claude_code() {
    let (root, mut a) = asking("handoff-stop").await;
    ctrl(&mut a, 'o');
    ctrl(&mut a, 'o');
    assert!(
        query::agent(&a)
            .hold()
            .as_ref()
            .is_some_and(|h| h.stopped.is_some()),
        "the turn stops"
    );
    assert!(
        !query::agent(&a).slot_runs(0),
        "Claude Code waits for the end of the turn"
    );
    let s = screen(&mut a);
    assert!(
        s.contains("stopping the turn"),
        "the bottom line shows the stop:\n{s}"
    );
    until(&mut a, "Claude Code runs", |a| query::agent(a).slot_runs(0)).await;
    until(&mut a, "the arguments of Claude Code", |a| {
        !args(a).is_empty()
    })
    .await;
    assert!(
        said(&args(&a), "The last turn was stopped. Continue it."),
        "the prompt to continue: {}",
        args(&a)
    );
    done(&root, &mut a);
}

// HANDOFF-6: if the stopped turn does not end within 5 s, the turn ends in the chat, Claude Code
// starts anyway, and zendo says so; the late messages of the turn do not show.
#[tokio::test(flavor = "multi_thread")]
async fn claude_code_starts_if_the_turn_does_not_stop() {
    let (root, mut a) = asking("handoff-late").await;
    ctrl(&mut a, 'o');
    ctrl(&mut a, 'o');
    // No agent event goes to the app: for zendo, the turn does not end. The 5 s pass on the clock
    // of the driver.
    let again = query::agent(&a)
        .hold_again_at()
        .expect("the time of the stop");
    a.send_at(Msg::Tick, clock::at(again));
    assert!(!query::agent(&a).slot_runs(0), "zendo waited for the turn");
    a.send_at(Msg::Tick, clock::at(again + Duration::from_millis(1)));
    tick_until(&mut a, "Claude Code starts", |a| {
        query::agent(a).slot_runs(0)
    });
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|s| s.contains("did not stop")),
        "{:?}",
        query::status(&a).view().said
    );
    assert!(
        !answering(&a),
        "the turn ended in the chat: its timer stops"
    );
    let items = |a: &App| query::agent(a).threads()[&session_key(0)].items().clone();
    let stopped = items(&a)
        .iter()
        .rposition(|i| matches!(i, Item::Info(s) if s == "stopped"));
    assert!(
        stopped.is_some(),
        "the chat says that the turn stopped: {:?}",
        items(&a)
    );
    late_events(&mut a).await;
    assert!(
        !answering(&a),
        "a late message of the turn does not start the timer again"
    );
    assert_eq!(
        items(&a).len(),
        stopped.unwrap() + 1,
        "the late messages do not show: {:?}",
        items(&a)
    );
    let s = screen(&mut a);
    assert!(s.contains("did not stop"), "the bottom line says so:\n{s}");
    wait_until("the arguments of Claude Code", || {
        a.poll_terminals();
        !args(&a).is_empty()
    });
    assert!(
        said(&args(&a), "Continue it."),
        "the prompt to continue: {}",
        args(&a)
    );
    done(&root, &mut a);
}

// HANDOFF-9, HANDOFF-10: the waiting view ignores other keys; alt-q leaves it, and then Claude
// Code does not start when the turn ends.
#[tokio::test(flavor = "multi_thread")]
async fn keys_in_the_waiting_view() {
    let (root, mut a) = asking("handoff-keys").await;
    ctrl(&mut a, 'o');
    typ(&mut a, "xyz");
    a.on_paste("pasted".into());
    assert_eq!(
        common::input::text(&a),
        "",
        "no key and no paste goes to the chat input"
    );
    assert!(query::agent(&a).hold().is_some());
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    assert!(
        query::agent(&a).hold().is_none(),
        "alt-q leaves the waiting view"
    );
    until(&mut a, "the end of the turn", |a| !answering(a)).await;
    a.tick();
    assert!(
        !query::agent(&a).slot_runs(0),
        "Claude Code does not start after the user left"
    );
    done(&root, &mut a);
}

// HANDOFF-11: the queued questions of the chat go to the input, not to the agent, when the turn
// ends while the session view waits.
#[tokio::test(flavor = "multi_thread")]
async fn queued_questions_go_to_the_input() {
    let (root, mut a) = asking("handoff-queue").await;
    typ(&mut a, "second");
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::agent(&a).threads()[&session_key(0)]
            .waiting_messages()
            .len(),
        1,
        "the second question waits in the queue"
    );
    ctrl(&mut a, 'o');
    until(&mut a, "Claude Code runs", |a| query::agent(a).slot_runs(0)).await;
    assert!(
        query::agent(&a).threads()[&session_key(0)]
            .waiting_messages()
            .is_empty()
    );
    assert!(
        !answering(&a),
        "the queued question did not go to the agent"
    );
    assert_eq!(
        common::input::text(&a),
        "second",
        "the queued question is in the chat input"
    );
    done(&root, &mut a);
}
