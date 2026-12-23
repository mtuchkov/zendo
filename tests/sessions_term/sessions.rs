//! Claude Code sessions in terminals that zendo owns (docs/zendo/sessions.md), with the mock command
//! line `zendo-mock-cli` in the place of `claude`.
use crate::common;
use crate::common::session_key;
use common::waits::{over, tick_until_told, within_three_runs};
use common::{ctrl, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{fs, process};
use zendo::core::agent::transcript;
use zendo::core::app;
use zendo::core::app::query;
use zendo::core::app::{Focus, info};
use zendo::core::shared::session::{Command, State};
use zendo::procs;
use zendo::runtime::platform::Driver as App;

fn mock() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

/// An app with the mock command line, and agent sessions 1 and 2 with session IDs.
fn app_with_cli(name: &str) -> (PathBuf, App) {
    app_of(name, None, Some(mock()))
}

/// The app of `app_with_cli`, with the agent `agent` (the mock agent when none) and the program
/// `handoff` of its Claude Code sessions (the one of the profile when none).
fn app_of(name: &str, agent: Option<&str>, handoff: Option<Command>) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n\n- one\n")]);
    let config = common::config(&root);
    let agent = agent.map_or(config.agent.clone(), str::to_string);
    let mut a = App::new(app::Config {
        agent,
        programs: app::Programs {
            handoff,
            ..Default::default()
        },
        ..config
    })
    .unwrap();
    a.transcript(transcript::Msg::Session {
        key: session_key(0),
        id: "s1".into(),
        resumed: false,
    });
    a.transcript(transcript::Msg::Session {
        key: session_key(1),
        id: "s2".into(),
        resumed: false,
    });
    a.open_panel();
    (root, a)
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows session 1.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| a.terminal_printed(0));
}

/// The last counter on the screen of Claude Code session `n`.
fn counter(a: &App, n: usize) -> u64 {
    a.terminal_text(n)
        .lines()
        .filter_map(|l| l.trim().strip_prefix("tick ")?.parse().ok())
        .max()
        .unwrap_or(0)
}

fn leave(a: &mut App) {
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
}

/// The chat, focused, on agent session `n`.
fn chat_on(a: &mut App, n: usize) {
    a.switch_session(n);
    a.focus_on(Focus::Claude);
}

// SESSIONS-1, SESSIONS-2, SESSIONS-3, SESSIONS-7, SESSIONS-8, SESSIONS-10: two Claude Code sessions
// keep running when the user leaves them, in terminals that zendo owns.
#[tokio::test(flavor = "multi_thread")]
async fn left_sessions_keep_running() {
    let (root, mut a) = app_with_cli("sessions-run");
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(0),
        "ctrl-o shows the Claude Code session"
    );
    wait(&mut a, "session 1 counts", |a| counter(a, 0) >= 2);
    assert!(
        a.terminal_printed(0).contains("--resume s1"),
        "started with the session ID: {}",
        a.terminal_printed(0)
    );
    leave(&mut a);
    assert_eq!(
        query::agent(&a).full_screen(),
        None,
        "alt-q goes back to zendo"
    );
    chat_on(&mut a, 1);
    ctrl(&mut a, 'o');
    assert_eq!(query::agent(&a).full_screen(), Some(1));
    wait(&mut a, "session 2 counts", |a| counter(a, 1) >= 2);
    leave(&mut a);
    let (c0, c1) = (counter(&a, 0), counter(&a, 1));
    wait(&mut a, "both ran while the user was away", |a| {
        counter(a, 0) > c0 && counter(a, 1) > c1
    });
    assert!(query::agent(&a).slot_runs(0) && query::agent(&a).slot_runs(1));
    assert_ne!(
        query::agent(&a).slot_pid(0),
        query::agent(&a).slot_pid(1),
        "two processes"
    );
    for n in 0..2 {
        let pid = query::agent(&a).slot_pid(n).unwrap();
        let ppid = procs::list()
            .into_iter()
            .find(|p| p.pid == pid)
            .map(|p| p.ppid);
        assert_eq!(
            ppid,
            Some(process::id()),
            "zendo itself runs the process, no multiplexer"
        );
    }
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    let last = counter(&a, 0);
    let screen = draw(&mut a, 80, 24).join("\n");
    assert!(
        screen.contains(&format!("tick {last}")),
        "the view shows the screen as it is now:\n{screen}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-4: while a Claude Code session runs, its chat sends the question to Claude Code, not to
// the agent.
#[tokio::test(flavor = "multi_thread")]
async fn chat_of_an_open_session_goes_to_claude_code() {
    let (root, mut a) = app_with_cli("sessions-one-writer");
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    leave(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Enter);
    let t = &query::agent(&a).threads()[&session_key(0)];
    assert!(t.busy.is_none(), "no prompt went to the agent");
    wait(&mut a, "the question in Claude Code", |a| {
        a.terminal_printed(0).contains("got: hello")
    });
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-59, CLAUDE-60: in the chat of a running Claude Code session, a text chip goes at its
// place as `⟦` its text `⟧`, and a file chip as `@` and the path of the file.
#[tokio::test(flavor = "multi_thread")]
async fn claude_code_gets_the_chips_at_their_places() {
    let (root, mut a) = app_with_cli("sessions-chips");
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    leave(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "see ");
    a.on_paste("one\ntwo\n".into());
    a.on_paste(
        root.join("docs/notes/2026-11-12-a.md")
            .display()
            .to_string(),
    );
    typ(&mut a, "now");
    key(&mut a, KeyCode::Enter);
    wait(&mut a, "the text in Claude Code", |a| {
        a.terminal_printed(0).contains("now")
    });
    let got = a.terminal_printed(0);
    assert!(got.contains("see ⟦Text that the user pasted:"), "{got}");
    assert!(
        got.contains("> two⟧ @docs/notes/2026-11-12-a.md now"),
        "{got}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-20: the chat of an agent session shows the state of its Claude Code session.
#[tokio::test(flavor = "multi_thread")]
async fn chat_shows_the_state_of_its_claude_code_session() {
    // CODEXCLI-4: the texts name Claude Code when Claude is the agent; the mock agent is another one.
    let (root, mut a) = app_of("sessions-chat-state", Some("claude"), Some(mock()));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    leave(&mut a);
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("Claude Code works"), "{screen}");
    ctrl(&mut a, 'o');
    typ(&mut a, "w");
    leave(&mut a);
    wait(&mut a, "the state waits", |a| {
        query::agent(a).slot_state(0) == Some(State::Waits)
    });
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("Claude Code waits for you"), "{screen}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-14: the button of a session that works or is idle has only its name, without a dot.
#[tokio::test(flavor = "multi_thread")]
async fn a_button_has_no_dot_while_its_session_works_or_is_idle() {
    let (root, mut a) = app_with_cli("sessions-no-dot");
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    leave(&mut a);
    assert!(
        matches!(
            query::agent(&a).slot_state(0),
            Some(State::Works | State::Idle)
        ),
        "{:?}",
        query::agent(&a).slot_state(0)
    );
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(
        screen.contains("F6") && !screen.contains("F6•") && !screen.contains("F6·"),
        "{screen}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-5, SESSIONS-14: a new state shows on the session button within 1 s: a bound on the
// time, so at most three runs, and the first within it counts.
#[tokio::test(flavor = "multi_thread")]
async fn state_shows_within_a_second() {
    let mut run = 0;
    within_three_runs(|| {
        run += 1;
        state_shows(run)
    });
}

/// One run of `state_shows_within_a_second`: the time from the hook of *waits* to the state.
fn state_shows(run: usize) -> Result<(), String> {
    let (root, mut a) = app_with_cli(&format!("sessions-state-{run}"));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    typ(&mut a, "w");
    leave(&mut a);
    let from = Instant::now();
    wait(&mut a, "the state waits", |a| {
        query::agent(a).slot_state(0) == Some(State::Waits)
    });
    let took = from.elapsed();
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(
        screen.contains("F6!"),
        "the button of session 1 shows waits:\n{screen}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    over("the state showed", took, Duration::from_secs(1))
}

// SESSIONS-6, SESSIONS-19: quit asks first while sessions run; quit again stops them.
#[tokio::test(flavor = "multi_thread")]
async fn quit_asks_while_sessions_run() {
    // CODEXCLI-4: the texts name Claude Code when Claude is the agent; the mock agent is another one.
    let (root, mut a) = app_of("sessions-quit", Some("claude"), Some(mock()));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    leave(&mut a);
    ctrl(&mut a, 'q');
    assert!(!a.settle_quit(), "the first quit asks");
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|s| s.contains("Claude Code")),
        "{:?}",
        query::status(&a).view().said
    );
    assert!(query::agent(&a).slot_runs(0), "the session runs");
    ctrl(&mut a, 'q');
    assert!(a.settle_quit(), "the second quit quits");
    assert!(!query::agent(&a).slot_runs(0), "the session stopped");
    let _ = fs::remove_dir_all(&root);
}

/// The mock command line in the place of `codex resume`: a tool without the hooks of Claude Code.
fn codex_mock() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["resume".into()],
        claude: false,
        codex: None,
    }
}

// CODEXCLI-1, CODEXCLI-2: ctrl-o in a Codex session starts `codex resume <thread id>`, without
// the options of Claude Code.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_o_resumes_the_codex_thread() {
    let (root, mut a) = app_of("sessions-codex-profile", Some("codex"), None);
    let cmd = info::handoff_cli(&a).expect("Codex has a hand-off");
    assert_eq!(
        (cmd.program.as_str(), cmd.args, cmd.claude),
        ("codex", vec!["resume".to_string()], false)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = app_of("sessions-codex", Some("codex"), Some(codex_mock()));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(0),
        "ctrl-o shows the session"
    );
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    let text = a.terminal_printed(0);
    assert!(
        text.lines().any(|l| l.trim_end() == "mock cli: resume s1"),
        "the thread ID after `resume`: {text}"
    );
    assert!(
        !text.contains("--settings") && !text.contains("--mcp-config"),
        "no options of Claude Code: {text}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-3: a session without hooks takes its state from the activity of its terminal.
#[tokio::test(flavor = "multi_thread")]
async fn a_session_without_hooks_takes_its_state_from_its_terminal() {
    let (root, mut a) = app_of("sessions-no-hooks", None, Some(codex_mock()));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    // `w` would report *waits* through a hook; this session has none. The mock prints the line
    // after it took the `w`.
    typ(&mut a, "w");
    key(&mut a, KeyCode::Enter);
    wait(&mut a, "the line of the `w`", |a| {
        a.terminal_printed(0).contains("got: w")
    });
    wait(&mut a, "it prints, so it works", |a| {
        query::agent(a).slot_state(0) == Some(State::Works)
    });
    // The line `hush`: the mock stops printing.
    typ(&mut a, "hush");
    key(&mut a, KeyCode::Enter);
    leave(&mut a);
    wait(&mut a, "the state idle", |a| {
        query::agent(a).slot_state(0) == Some(State::Idle)
    });
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-4: with Codex as the agent, the text of the UI names Codex, not Claude Code.
#[tokio::test(flavor = "multi_thread")]
async fn the_ui_names_codex_when_codex_is_the_agent() {
    let (root, mut a) = app_of("sessions-codex-names", Some("codex"), Some(codex_mock()));
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    leave(&mut a);
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("Codex works"), "{screen}");
    assert!(!screen.contains("Claude"), "{screen}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-12, SESSIONS-13: when Claude Code exits, zendo goes back and opens the agent session again.
#[tokio::test(flavor = "multi_thread")]
async fn exit_goes_back_and_opens_the_agent_session_again() {
    let (root, mut a) = app_with_cli("sessions-exit");
    chat_on(&mut a, 0);
    ctrl(&mut a, 'o');
    wait(&mut a, "the first tick of session 1", |a| {
        counter(a, 0) >= 1
    });
    typ(&mut a, "q");
    wait(&mut a, "the view goes back to zendo", |a| {
        query::agent(a).full_screen().is_none()
    });
    assert!(!query::agent(&a).slot_runs(0));
    assert!(
        query::agent(&a)
            .threads()
            .get(&session_key(0))
            .is_none_or(|t| t.opened && t.items.is_empty()),
        "the thread opens again"
    );
    let _ = fs::remove_dir_all(&root);
}
