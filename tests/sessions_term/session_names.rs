//! The names of the agent sessions (docs/zendo/session-names/session-names.md), with the mock agent,
//! which names each conversation `mock`, `stub` or `fake`, and the mock command line
//! `zendo-mock-cli`.
use crate::common;
use crate::common::session_key;
use common::claude::{mock_claude, mock_claude_with};
use common::waits::{looked_again, over, tick_until, within_three_runs_async};
use common::{app, ctrl, draw, key, repo, typ, until};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::agent::{LinkCmd, LinkNews};
use zendo::core::app::query;
#[cfg(unix)]
use zendo::core::app::work::names;
use zendo::core::app::{Cmd, Focus, Item, PasteInto, info};
use zendo::core::shared::session::Command;
use zendo::core::{agent, app as core_app};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::platform::Driver as App;

/// Ask in the chat of agent session `n` and wait until the turn ends.
async fn ask(a: &mut App, n: usize, q: &str) {
    if query::state(a).session != n || !query::agent(a).chat_shown() {
        a.switch_session(n);
    }
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    let key = session_key(n);
    until(a, "the end of the turn with an answer", |a| {
        query::agent(a).threads().get(&key).is_some_and(|t| {
            t.busy.is_none() && t.items.iter().any(|i| matches!(i, Item::Agent(_)))
        })
    })
    .await;
}

/// One question in agent session `n`, and the name that comes after its answer.
async fn named(a: &mut App, n: usize) -> String {
    ask(a, n, "first question").await;
    until(a, "the name of the session", |a| {
        names::session_name(a, n).is_some()
    })
    .await;
    names::session_name(a, n).unwrap()
}

/// The rows of the buttons of the agent sessions on the screen: from the row of `F6` to the header
/// of the chat.
fn buttons(a: &mut App, w: u16) -> String {
    let screen = draw(a, w, 30);
    let first = screen
        .iter()
        .position(|r| r.contains(" F6"))
        .unwrap_or_else(|| panic!("no buttons: {screen:#?}"));
    let header = screen
        .iter()
        .position(|r| r.contains("CLAUDE") || r.contains("AGENT"))
        .unwrap_or_else(|| panic!("no header: {screen:#?}"));
    assert!(
        first < header,
        "the buttons are above the header: {screen:#?}"
    );
    screen[first..header].join("\n")
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
}

// NAMES-1, NAMES-5, NAMES-6, NAMES-9, CLAUDE-32: the first agent message names the session while
// the turn still runs; the name stands after the key in the row of buttons above the header of the
// chat; the terminal has none. The mock agent writes one message and then works for seconds on a
// "slow" question.
#[tokio::test(flavor = "multi_thread")]
async fn the_first_agent_message_names_the_session() {
    let root = repo("names-first", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    assert!(!buttons(&mut a, 220).contains("F6 mock"));
    typ(&mut a, "a slow question");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the name of the session", |a| {
        names::session_name(a, 0).is_some()
    })
    .await;
    assert_eq!(names::session_name(&a, 0).as_deref(), Some("mock"));
    let t = &query::agent(&a).threads()[&session_key(0)];
    assert!(t.busy.is_some(), "the turn still runs");
    assert!(
        t.items.iter().any(|i| matches!(i, Item::Agent(_))),
        "after the first agent message"
    );
    let screen = draw(&mut a, 220, 30);
    let row = screen
        .iter()
        .position(|r| r.contains("F6 mock"))
        .unwrap_or_else(|| panic!("{screen:#?}"));
    assert!(
        screen[row].contains("F7") && screen[row].contains("F10"),
        "one row: {}",
        screen[row]
    );
    assert!(
        screen[row + 1].contains("CLAUDE") || screen[row + 1].contains("AGENT"),
        "above the header: {screen:#?}"
    );
    assert!(
        screen.iter().any(|r| r.trim_end().ends_with("F5")),
        "the F5 button has no name: {screen:#?}"
    );
    let users: Vec<&Item> = query::agent(&a).threads()[&session_key(0)]
        .items
        .iter()
        .filter(|i| matches!(i, Item::User(_)))
        .collect();
    assert_eq!(
        users.len(),
        1,
        "the question for the name is not in the thread: {users:?}"
    );
    done(&root, &mut a);
}

// NAMES-3, NAMES-17: a name does not change while its Claude session lasts: after the first name,
// zendo asks no more questions for it, however much the conversation grows.
#[tokio::test(flavor = "multi_thread")]
async fn a_named_session_keeps_its_name() {
    let root = repo("names-keep", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    assert_eq!(named(&mut a, 0).await, "mock");
    let id = query::agent(&a).threads()[&session_key(0)]
        .session
        .clone()
        .unwrap();
    let first = query::agent(&a).names().asked(&id).map(|c| c.size);
    ask(&mut a, 0, &"more about the topic ".repeat(15)).await;
    ask(&mut a, 0, &"a new topic ".repeat(30)).await;
    // The questions for a name are due at a tick: after more characters, or after more time of
    // a turn.
    a.tick();
    let now = a.now().instant;
    let due = query::agent(&a).names().next_at(&id, now);
    a.pass(due.expect("the name was asked") - now);
    assert_eq!(
        query::agent(&a).names().asked(&id).map(|c| c.size),
        first,
        "no more questions for a name"
    );
    assert_eq!(names::session_name(&a, 0).as_deref(), Some("mock"));
    assert!(buttons(&mut a, 220).contains("F6 mock"));
    done(&root, &mut a);
}

// NAMES-2: two agent sessions never get the same name.
#[tokio::test(flavor = "multi_thread")]
async fn two_sessions_get_two_names() {
    let root = repo("names-two", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    assert_eq!(named(&mut a, 0).await, "mock");
    assert_eq!(named(&mut a, 1).await, "stub");
    let row = buttons(&mut a, 220);
    assert!(row.contains("F6 mock") && row.contains("F7 stub"), "{row}");
    done(&root, &mut a);
}

// NAMES-3: the name stays with its Claude session after zendo starts again.
#[tokio::test(flavor = "multi_thread")]
async fn the_name_stays_after_a_restart() {
    let root = repo("names-restart", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    named(&mut a, 0).await;
    drop(a);
    let mut b = app(&root);
    assert_eq!(names::session_name(&b, 0).as_deref(), Some("mock"));
    b.open_panel();
    assert!(buttons(&mut b, 220).contains("F6 mock"));
    done(&root, &mut b);
}

// NAMES-4: a new thread in the chat is a new Claude session: the name goes away.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_thread_clears_the_name() {
    let root = repo("names-thread", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    named(&mut a, 0).await;
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert_eq!(names::session_name(&a, 0), None);
    assert!(!buttons(&mut a, 220).contains("F6 mock"));
    done(&root, &mut a);
}

fn mock_cli() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

/// Agent session 1 with a name, and its Claude Code session running on the full screen.
async fn named_in_claude_code(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("README.txt", "no notes\n")]);
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            handoff: Some(mock_cli()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    named(&mut a, 0).await;
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    tick_until(&mut a, "the first tick of Claude Code", |a| {
        a.terminal_printed(0)
            .lines()
            .any(|line| line.trim_end() == "tick 1")
    });
    (root, a)
}

// NAMES-4: `/clear` in Claude Code starts a new Claude session: within 1 s the name goes away. A
// bound on the time: at most three runs, and the first within it counts.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_claude_session_clears_the_name() {
    let mut run = 0;
    within_three_runs_async(|| {
        run += 1;
        clears_the_name(run)
    })
    .await;
}

/// One run of `a_new_claude_session_clears_the_name`: the time from `/clear` to the end of the
/// name.
async fn clears_the_name(run: usize) -> Result<(), String> {
    let (root, mut a) = named_in_claude_code(&format!("names-clear-{run}")).await;
    // ctrl-l: the mock command line reports the start of a session after `/clear`.
    let from = Instant::now();
    a.on_key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL));
    tick_until(&mut a, "the name goes away", |a| {
        names::session_name(a, 0).is_none()
    });
    let took = from.elapsed();
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    assert!(!buttons(&mut a, 220).contains("F6 mock"));
    done(&root, &mut a);
    over("the name went", took, Duration::from_secs(1))
}

// NAMES-6, NAMES-7: Claude Code continues the session: the name stays, and the bottom line of the
// session view shows it after the key.
#[tokio::test(flavor = "multi_thread")]
async fn the_bottom_line_shows_the_name() {
    let (root, mut a) = named_in_claude_code("names-bottom").await;
    // The mock wrote the start of the resumed session before its first tick: zendo took it.
    looked_again(&mut a, &root, 0);
    assert_eq!(names::session_name(&a, 0).as_deref(), Some("mock"));
    let screen = draw(&mut a, 160, 30);
    assert!(screen[29].contains("F6 mock"), "{}", screen[29]);
    done(&root, &mut a);
}

/// True when the buttons of the agent sessions stand on the right edge, one under the other, with
/// their keys alone, as the terminal buttons.
fn on_the_side(screen: &[String]) -> bool {
    let row = |k: &str| {
        screen
            .iter()
            .position(|r| r.trim_end().ends_with(&format!(" {k}")))
    };
    matches!((row("F6"), row("F10")), (Some(a), Some(b)) if b == a + 8)
}

// NAMES-8, CLAUDE-32: in a narrow chat the names get shorter; when the row does not fit even then,
// the buttons stand on the right edge, one under the other, with their keys alone.
#[tokio::test(flavor = "multi_thread")]
async fn narrow_chats_shorten_the_names_and_then_put_the_buttons_on_the_side() {
    let root = repo("names-narrow", &[("README.txt", "no notes\n")]);
    let agent = common::config(&root).agent;
    common::saved(&root, |s| {
        for n in 0..5 {
            s.set_session(&agent, &session_key(n), format!("id-{n}"));
            s.names.insert(format!("id-{n}"), format!("abcdefghijk{n}"));
        }
    });
    // The width of the chat that the user gave it in an earlier run, as the next start reads it.
    let with_chat = |width: u16| {
        common::saved(&root, |s| {
            s.widths.insert("chat".into(), width);
        });
        let mut a = app(&root);
        a.switch_session(0);
        a
    };
    let mut a = with_chat(100);
    let wide = buttons(&mut a, 220);
    assert!(
        !wide.contains('\n')
            && wide.contains("F6 abcdefghijk0")
            && wide.contains("F10 abcdefghijk4"),
        "one row: {wide}"
    );
    a.stop_all();
    let mut a = with_chat(60);
    let narrow = buttons(&mut a, 160);
    assert!(
        narrow.contains("F6 abc") && !narrow.contains("abcdefghijk0") && narrow.contains("F10 abc"),
        "shorter: {narrow}"
    );
    a.stop_all();
    let mut a = with_chat(40);
    let screen = draw(&mut a, 160, 30);
    assert!(
        on_the_side(&screen) && !screen.join("\n").contains("F6 abc"),
        "on the side: {screen:#?}"
    );
    done(&root, &mut a);
}

// NAMES-8, CLAUDE-32, TERM-14: only the width of the chat puts the buttons on the side; while a
// terminal shows in the chat pane, they stay in the row above it, and the terminal buttons start
// at the top of the right edge, with no line.
#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_in_the_chat_pane_keeps_the_buttons_in_the_row() {
    let root = repo("names-terminal", &[("README.txt", "no notes\n")]);
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.open_panel();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    assert!(
        query::agent(&a).pane_slot().is_some(),
        "the terminal is in the chat pane"
    );
    let screen = draw(&mut a, 160, 30);
    assert!(!on_the_side(&screen), "not on the side: {screen:#?}");
    let row = screen
        .iter()
        .position(|r| r.contains(" F6 ") && r.contains(" F10 "));
    let head = screen.iter().position(|r| r.contains("full screen"));
    assert!(
        matches!((row, head), (Some(r), Some(h)) if r < h),
        "one row above the terminal: {screen:#?}"
    );
    let f5 = screen
        .iter()
        .position(|r| r.trim_end().ends_with(" F5"))
        .unwrap();
    assert!(
        !screen[..f5].iter().any(|r| r.trim_end().ends_with("────")),
        "no line above the terminal buttons: {screen:#?}"
    );
    done(&root, &mut a);
}

/// The background of the first cell of the button `key` (` F6`, ` F5`) in one frame: the last one on
/// the screen, as the header of a terminal names `F5` too.
fn button_bg(a: &mut App, key: &str) -> Color {
    let mut term = Terminal::new(TestBackend::new(160, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer();
    let at = (0..30u16).rev().find_map(|y| {
        let row: String = (0..160u16)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect();
        row.rfind(&format!(" {key}"))
            .map(|i| (row[..i].chars().count() as u16, y))
    });
    let (x, y) = at.unwrap_or_else(|| panic!("no button {key}"));
    buf[(x, y)].bg
}

// CLAUDE-32, TERM-15: while a terminal shows in the chat pane, its button is the active one, in the
// accent color, and no agent button is; when the user leaves the terminal, the agent session is the
// active one again.
#[tokio::test(flavor = "multi_thread")]
async fn the_terminal_in_the_chat_pane_is_the_active_button() {
    let root = repo("names-active-terminal", &[("README.txt", "no notes\n")]);
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.open_panel();
    a.focus_on(Focus::Note);
    let t = *info::theme(&a);
    assert_eq!(
        button_bg(&mut a, "F6"),
        t.acc3,
        "session 0 is active: still the third accent"
    );
    assert_eq!(button_bg(&mut a, "F5"), t.fg, "the terminal is not");
    key(&mut a, KeyCode::F(5));
    assert!(
        query::agent(&a).pane_slot().is_some(),
        "the terminal is in the chat pane"
    );
    assert_eq!(button_bg(&mut a, "F5"), t.acc, "the terminal is active");
    assert_eq!(
        button_bg(&mut a, "F6"),
        t.acc3,
        "session 0 has the third accent"
    );
    for k in ["F7", "F8", "F9", "F10"] {
        assert_eq!(button_bg(&mut a, k), t.acc2, "{k} is not active");
    }
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    assert!(
        query::agent(&a).pane_slot().is_none(),
        "the terminal left the chat pane"
    );
    assert_eq!(
        button_bg(&mut a, "F6"),
        t.acc3,
        "session 0 is active again: still the third accent"
    );
    assert_eq!(button_bg(&mut a, "F5"), t.fg, "the terminal is not");
    done(&root, &mut a);
}

// NAMES-12, NAMES-13: the model of the config names the session; a model that the agent does not
// have leaves the default model. The mock agent names with its model `mock-light` "light".
#[tokio::test(flavor = "multi_thread")]
async fn a_light_model_names_the_session() {
    let root = repo("names-model", &[("README.txt", "no notes\n")]);
    let mut a = app(&root);
    a.agent_msg(agent::Msg::name_model(Some("light".into())));
    assert_eq!(named(&mut a, 0).await, "light");
    a.agent_msg(agent::Msg::name_model(Some("no-such-model".into())));
    assert_eq!(named(&mut a, 1).await, "mock");
    done(&root, &mut a);
}

// NAMES-15, NAMES-18, NAMES-21: a Claude agent names its sessions through `claude -p`: one question
// with the model of the config and the conversation; the mock agent, which would say `mock`, gets no
// question for the name.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn claude_p_names_a_claude_session() {
    let root = repo("names-claude-p", &[("README.txt", "no notes\n")]);
    let cli = mock_claude(&root.join(".claude-mock"), "hooks, layout");
    let mut a = app(&root);
    a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
        cli.api("haiku"),
    ))));
    assert_eq!(named(&mut a, 0).await, "hooks");
    let asked = cli.asked();
    assert_eq!(asked.len(), 1, "{asked:#?}");
    assert!(
        asked[0].args.contains("--model claude-haiku-5-5"),
        "{}",
        asked[0].args
    );
    let prompt = asked[0].prompt();
    assert!(
        prompt.starts_with("Name this conversation") && prompt.contains("first question"),
        "{prompt}"
    );
    assert!(buttons(&mut a, 220).contains("F6 hooks"));
    done(&root, &mut a);
}

// NAMES-15, CLAUDE-37, CLAUDE-38: a pasted image goes to `claude -p` in base64, and its answer
// labels the chip.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_pasted_image_gets_its_name_from_the_light_model() {
    let root = repo("names-image-api", &[("README.txt", "no notes\n")]);
    let cli = mock_claude(&root.join(".claude-mock"), "Login form");
    let mut a = app(&root);
    a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
        cli.api("haiku"),
    ))));
    a.open_panel();
    a.focus_on(Focus::Claude);
    let png = root.join("paste.png");
    fs::write(&png, [0x89, b'P', b'N', b'G']).unwrap();
    a.send_waiting(core_app::Msg::Clipboard {
        into: PasteInto::Chat,
        image: Some(png),
        text: None,
        files: None,
    });
    let throwaway = a
        .waiting()
        .iter()
        .any(|c| matches!(c, Cmd::Agent(agent::Cmd::Link(LinkCmd::Agent(_)))));
    until(&mut a, "the text in the chat input", |a| {
        common::input::text(a).contains("login form")
    })
    .await;
    assert_eq!(common::input::text(&a), "⟦Image: login form⟧ ");
    let asked = cli.asked();
    let source = &asked[0].message["message"]["content"][0]["source"];
    assert_eq!(
        (source["media_type"].as_str(), source["data"].as_str()),
        (Some("image/png"), Some("iVBORw=="))
    );
    assert!(!throwaway, "no throwaway session");
    done(&root, &mut a);
}

// NAMES-19: an error of `claude -p` shows once in the flash line; the session has no name, and zendo
// asks again after 200 more characters (NAMES-10).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn an_error_of_the_light_model_shows_once() {
    let root = repo("names-api-error", &[("README.txt", "no notes\n")]);
    let cli = mock_claude_with(&root.join(".claude-mock"), Err("Not logged in"));
    let mut a = app(&root);
    a.agent_msg(agent::Msg::from(LinkNews::ApiChecked(Some(
        cli.api("haiku"),
    ))));
    ask(&mut a, 0, "first question").await;
    until(&mut a, "the error of the light model", |a| {
        query::status(a)
            .view()
            .said
            .is_some_and(|f| f.contains("claude: Not logged in"))
    })
    .await;
    assert_eq!(names::session_name(&a, 0), None);
    // An hour passes: the message of the status bar is over.
    a.pass(Duration::from_secs(3600));
    assert!(
        query::status(&a).view().said.is_none(),
        "the flash is over, and no other waits"
    );
    ask(&mut a, 0, &"more about the topic ".repeat(15)).await;
    // The second question got its answer, an error again.
    until(&mut a, "the answer of the second question", |a| {
        cli.asked().len() >= 2 && !query::agent(a).asks_light_model()
    })
    .await;
    assert!(
        query::status(&a).view().said.is_none(),
        "the error shows once: {:?}",
        query::status(&a).view().said
    );
    done(&root, &mut a);
}
