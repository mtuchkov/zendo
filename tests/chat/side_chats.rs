//! Side chats at the agent level: a copy of a session over ACP (`session/fork`), its read-only mode,
//! and the *no* to each of its permission requests, against the mock agent.
use crate::common;
use crate::common::session_key;

use common::waits::WITHIN;
use common::{config, ctrl, draw, key, repo, select_open_document, typ};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;
use zendo::agent::{self, AgentHandle};
use zendo::core::agent::Msg as AgentMsg;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, Target, info, input};
use zendo::core::shared::agent::{Cmd, Event};
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;

/// A folder of its own for each test, with `.zendo` for the records of the mock agent.
fn tmpdir(name: &str) -> PathBuf {
    let d = env::temp_dir().join(format!("zendo-test-side-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join(".zendo")).unwrap();
    d
}

async fn next(rx: &mut UnboundedReceiver<Event>) -> Event {
    time::timeout(WITHIN, rx.recv())
        .await
        .expect("not within WITHIN: the next event of the agent")
        .expect("closed")
}

/// The events up to the first that `done` takes, that one last.
async fn until(rx: &mut UnboundedReceiver<Event>, done: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut seen = Vec::new();
    loop {
        let e = next(rx).await;
        let stop = done(&e);
        seen.push(e);
        if stop {
            return seen;
        }
    }
}

/// The mock agent in `dir` with the environment `env`, and whether it can copy a session.
async fn start(dir: &Path, env: &[(&str, &str)]) -> (AgentHandle, UnboundedReceiver<Event>, bool) {
    let env: BTreeMap<String, String> = env
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let (h, mut rx) = agent::spawn(
        env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        env,
        dir.to_path_buf(),
        None,
    );
    let Event::Ready { can_fork, .. } = next(&mut rx).await else {
        panic!("the agent is not ready")
    };
    (h, rx, can_fork)
}

/// Open the session of the thread `key` and return its id.
async fn open(h: &AgentHandle, rx: &mut UnboundedReceiver<Event>, key: &str) -> String {
    h.send(Cmd::Open {
        key: key.into(),
        known: None,
    });
    match until(
        rx,
        |e| matches!(e, Event::Session { key: k, .. } if k == key),
    )
    .await
    .pop()
    {
        Some(Event::Session { id, .. }) => id,
        e => panic!("no session: {e:?}"),
    }
}

/// A record of the mock agent in `.zendo`, or an empty list.
fn record(dir: &Path, name: &str) -> Vec<Value> {
    fs::read_to_string(dir.join(".zendo").join(name))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

// ASIDE-1: a copy is a new session of the agent with the history of the thread; the thread gets no
// prompt, and a prompt of the copy goes to the copy. The copy keeps the MCP servers of its thread
// (ADR 0032).
#[tokio::test]
async fn a_copy_is_a_new_session_of_the_agent() {
    let dir = tmpdir("copy");
    let (h, mut rx, can_fork) = start(&dir, &[("ZENDO_MOCK_RECORD_PROMPTS", "1")]).await;
    assert!(can_fork, "the mock agent can copy a session");
    let thread = session_key(1);
    let parent = open(&h, &mut rx, &thread).await;
    let side = format!("{thread} side 1");
    h.send(Cmd::Fork {
        key: side.clone(),
        from: parent.clone(),
        servers_of: thread.clone(),
        read_only: false,
        ticket: 7,
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if *key == side)).await;
    let Some(Event::Forked {
        id, ticket, from, ..
    }) = seen.last()
    else {
        panic!("no copy: {seen:?}")
    };
    // FORK-25, TICKET-1: the answer names the ask and the session that the agent copied.
    assert_eq!((*ticket, from), (7, &parent), "the answer names its ask");
    assert_ne!(id, &parent, "the copy is a new session");
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["parent"], parent.as_str());
    assert_eq!(forks[0]["id"], id.as_str());
    assert_eq!(
        forks[0]["mcp_servers"][0]["args"],
        serde_json::json!(["mcp", "--session", "1"])
    );

    h.send(Cmd::Prompt {
        key: side.clone(),
        known: None,
        text: "Question: what does the parser do?".into(),
        attach: vec![],
        reads: vec![],
    });
    until(
        &mut rx,
        |e| matches!(e, Event::TurnEnd { key, .. } if *key == side),
    )
    .await;
    let prompts = record(&dir, "mock-prompts.json");
    assert_eq!(prompts.len(), 1, "only the copy gets a prompt: {prompts:?}");
    assert_eq!(prompts[0]["session"], id.as_str());
    let _ = fs::remove_dir_all(&dir);
}

// ASIDE-2, ASIDE-17: a read-only copy is in the read-only mode of the agent before its first
// question, and zendo answers no to its permission request at once: the app gets no question, the
// chat of the copy shows what was blocked, and the file does not change.
#[tokio::test]
async fn a_read_only_copy_answers_no_to_each_permission() {
    let dir = tmpdir("read-only");
    let note = dir.join("2026-12-03-x.md");
    fs::write(&note, "# X\n\n- a\n").unwrap();
    let (h, mut rx, _) = start(&dir, &[("ZENDO_MOCK_RECORD_PROMPTS", "1")]).await;
    let parent = open(&h, &mut rx, "x").await;
    h.send(Cmd::Fork {
        key: "x side".into(),
        from: parent,
        servers_of: "x".into(),
        read_only: true,
        ticket: 8,
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if key == "x side")).await;
    let Some(Event::Forked { id, .. }) = seen.last() else {
        panic!("no copy: {seen:?}")
    };
    let id = id.clone();

    let text = format!("Note file: {}\nQuestion: add a line", note.display());
    h.send(Cmd::Prompt {
        key: "x side".into(),
        known: None,
        text,
        attach: vec![],
        reads: vec![],
    });
    let seen = until(
        &mut rx,
        |e| matches!(e, Event::TurnEnd { key, .. } if key == "x side"),
    )
    .await;
    assert!(
        !seen.iter().any(|e| matches!(e, Event::Permission { .. })),
        "no question reaches the app: {seen:?}"
    );
    assert!(seen.iter().any(|e| matches!(e, Event::Blocked { key, title } if key == "x side" && title.contains("Edit"))), "{seen:?}");
    assert_eq!(fs::read_to_string(&note).unwrap(), "# X\n\n- a\n");
    let prompts = record(&dir, "mock-prompts.json");
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert_eq!(prompts[0]["session"], id.as_str());
    assert_eq!(
        prompts[0]["mode"], "read-only",
        "the mode is set before the question"
    );
    let _ = fs::remove_dir_all(&dir);
}

// ASIDE-6: an agent that cannot copy a session, or that has no read-only mode, gives no copy, and
// zendo says why; a copy without a read-only mode is closed at once.
#[tokio::test]
async fn an_agent_without_a_copy_or_a_read_only_mode_says_so() {
    let dir = tmpdir("no-fork");
    let (h, mut rx, can_fork) = start(&dir, &[("ZENDO_MOCK_NO_FORK", "1")]).await;
    assert!(!can_fork);
    let parent = open(&h, &mut rx, "y").await;
    h.send(Cmd::Fork {
        key: "y side".into(),
        from: parent,
        servers_of: "y".into(),
        read_only: true,
        ticket: 9,
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if key == "y side")).await;
    assert!(
        matches!(seen.last(), Some(Event::Refused { text, .. }) if text.contains("cannot copy")),
        "{seen:?}"
    );
    assert!(record(&dir, "mock-forks.json").is_empty());
    let _ = fs::remove_dir_all(&dir);

    let dir = tmpdir("no-modes");
    let (h, mut rx, can_fork) = start(&dir, &[("ZENDO_MOCK_NO_MODES", "1")]).await;
    assert!(can_fork);
    let parent = open(&h, &mut rx, "z").await;
    h.send(Cmd::Fork {
        key: "z side".into(),
        from: parent,
        servers_of: "z".into(),
        read_only: true,
        ticket: 10,
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if key == "z side")).await;
    assert!(
        matches!(seen.last(), Some(Event::Refused { text, .. }) if text.contains("no read-only mode")),
        "{seen:?}"
    );
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["closed"], true, "the copy is closed: {forks:?}");
    let _ = fs::remove_dir_all(&dir);
}

// ASIDE-6, ASIDE-17: an agent that refuses the read-only mode gives no side chat; its fork is
// closed at once.
#[tokio::test]
async fn an_agent_that_refuses_the_read_only_mode_gives_no_side_chat() {
    let dir = tmpdir("refuse");
    let (h, mut rx, _) = start(&dir, &[("ZENDO_MOCK_REFUSE_MODE", "1")]).await;
    let parent = open(&h, &mut rx, "r").await;
    h.send(Cmd::Fork {
        key: "r side".into(),
        from: parent,
        servers_of: "r".into(),
        read_only: true,
        ticket: 11,
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if key == "r side")).await;
    assert!(
        matches!(seen.last(), Some(Event::Refused { text, .. }) if text.contains("read-only mode")),
        "{seen:?}"
    );
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks[0]["closed"], true, "{forks:?}");
    let _ = fs::remove_dir_all(&dir);
}

// ASIDE-2, ASIDE-4: a closed side chat ends its fork, and a later question for it opens no new
// session that could change files.
#[tokio::test]
async fn a_closed_side_chat_does_not_come_back_as_a_session() {
    let dir = tmpdir("closed");
    let (h, mut rx, _) = start(&dir, &[]).await;
    let parent = open(&h, &mut rx, "c").await;
    h.send(Cmd::Fork {
        key: "c side".into(),
        from: parent,
        servers_of: "c".into(),
        read_only: true,
        ticket: 12,
    });
    until(
        &mut rx,
        |e| matches!(e, Event::Forked { key, .. } if key == "c side"),
    )
    .await;
    h.send(Cmd::Forget {
        key: "c side".into(),
    });
    h.send(Cmd::Prompt {
        key: "c side".into(),
        known: None,
        text: "again".into(),
        attach: vec![],
        reads: vec![],
    });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Forked { key, .. } | Event::Error { key: Some(key), .. } | Event::Refused { key, .. } if key == "c side")).await;
    assert!(
        matches!(seen.last(), Some(Event::Error { text, .. }) if text.contains("open a new one")),
        "{seen:?}"
    );
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["closed"], true, "{forks:?}");
    let _ = fs::remove_dir_all(&dir);
}

// ---- The side chats of the app (ASIDE, side-chats.md and side-chats-tabs.md) ----

const NOTE: &str = "docs/notes/2026-12-03-parser.md";

/// A repository with one note, and an app whose mock agent records its prompts and has `env`.
fn side_app(name: &str, env: &[(&str, &str)]) -> (PathBuf, App) {
    let root = repo(name, &[(NOTE, "# Parser\n\n- reads tabs\n")]);
    let mut cfg = config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_RECORD_PROMPTS".into(), "1".into());
    for (k, v) in env {
        cfg.agent_env.vars.insert(k.to_string(), v.to_string());
    }
    fs::create_dir_all(root.join(".zendo")).unwrap();
    (root, App::new(cfg).unwrap())
}

/// The status line that shows.
fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

/// Type `q` into the chat input and send it.
fn send(a: &mut App, q: &str) {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
}

/// The thread `key` answered.
fn answered(a: &App, key: &str) -> bool {
    query::agent(a).threads().get(key).is_some_and(|t| {
        t.busy().is_none() && t.items().iter().any(|i| matches!(i, Item::Agent(_)))
    })
}

/// Ask `q` in the thread of session 0 and wait for the answer.
async fn ask_thread(a: &mut App, q: &str) {
    send(a, q);
    common::until(a, "the answer of the chat", |a| answered(a, CHAT_KEY)).await;
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn click(a: &mut App, target: Target) {
    let r = a
        .place_of(&target)
        .unwrap_or_else(|| panic!("{target:?} is on the screen"));
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: r.x,
            row: r.y,
            modifiers: KeyModifiers::NONE,
        });
    }
}

// ASIDE-1, ASIDE-3, ASIDE-7: `/side` forks the session of the thread and asks there with the
// boundary; the thread gets no prompt and its chat does not change.
#[tokio::test]
async fn a_side_chat_copies_the_thread_and_leaves_it() {
    let (root, mut a) = side_app("side-copy", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    ask_thread(&mut a, "second").await;
    let before = query::agent(&a)
        .threads()
        .get(CHAT_KEY)
        .unwrap()
        .items()
        .len();
    let parent = query::agent(&a)
        .threads()
        .get(CHAT_KEY)
        .unwrap()
        .session()
        .map(String::from)
        .unwrap();
    send(&mut a, "/side what does the parser do?");
    let side = info::key(&a);
    assert_ne!(side, CHAT_KEY, "the side chat shows");
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    let forks = record(&root, "mock-forks.json");
    assert_eq!(forks[0]["parent"], parent.as_str(), "{forks:?}");
    let prompts = record(&root, "mock-prompts.json");
    let last = prompts.last().unwrap();
    assert_eq!(last["session"], forks[0]["id"], "{prompts:?}");
    assert!(
        last["text"]
            .as_str()
            .unwrap()
            .starts_with("This is a side conversation"),
        "{last:?}"
    );
    assert!(
        last["text"]
            .as_str()
            .unwrap()
            .contains("what does the parser do?")
    );
    assert_eq!(
        prompts
            .iter()
            .filter(|p| p["session"] == parent.as_str())
            .count(),
        2,
        "the thread got only its own questions"
    );
    assert_eq!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .unwrap()
            .items()
            .len(),
        before,
        "the chat of the thread does not change"
    );
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-2, ASIDE-17: an edit that the agent of a side chat asks for gets no; the file stays.
// TOOLS-13: the open document that the user selected in the main input goes with `/side`.
#[tokio::test]
async fn a_side_chat_answers_no_to_each_permission() {
    let (root, mut a) = side_app("side-no", &[]);
    a.open_file(root.join(NOTE));
    a.open_panel();
    select_open_document(&mut a);
    ask_thread(&mut a, "first").await;
    let text = fs::read_to_string(root.join(NOTE)).unwrap();
    send(&mut a, "/side add a line");
    let side = info::key(&a);
    common::until(&mut a, "the blocked step and the end of the turn", |a| {
        query::agent(a).threads().get(&side).is_some_and(|t| {
            t.busy().is_none() && t.items().iter().any(|i| matches!(i, Item::Blocked(_)))
        })
    })
    .await;
    assert_eq!(
        fs::read_to_string(root.join(NOTE)).unwrap(),
        text,
        "the file does not change"
    );
    let prompts = record(&root, "mock-prompts.json");
    assert_eq!(prompts.last().unwrap()["mode"], "read-only", "{prompts:?}");
    let note = root.join(NOTE).display().to_string();
    assert!(
        prompts.last().unwrap()["text"]
            .as_str()
            .is_some_and(|t| t.contains(&format!("Note file: {note}"))),
        "the side question names the selected document: {prompts:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// TOOLS-3, TOOLS-13: a side question from an input where the user did not select the open
// document goes without it.
#[tokio::test]
async fn a_side_question_goes_without_the_document_that_is_not_selected() {
    let (root, mut a) = side_app("side-no-doc", &[]);
    a.open_file(root.join(NOTE));
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/btw what is it?");
    let side = info::key(&a);
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    let prompts = record(&root, "mock-prompts.json");
    let text = prompts
        .last()
        .and_then(|p| p["text"].as_str())
        .unwrap_or_default()
        .to_string();
    assert!(
        text.contains("what is it?") && !text.contains("Note file:"),
        "{prompts:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-4, ASIDE-19: closing the tab of a side chat ends its fork and shows the thread.
#[tokio::test]
async fn closing_a_side_chat_ends_its_session() {
    let (root, mut a) = side_app("side-close", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/btw why?");
    let side = info::key(&a);
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    alt(&mut a, 'k');
    assert_eq!(info::key(&a), CHAT_KEY);
    assert!(query::agent(&a).side_tabs(0).is_empty());
    common::until(&mut a, "the closed fork in the record of the mock", |_| {
        record(&root, "mock-forks.json")
            .first()
            .is_some_and(|f| f["closed"] == true)
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-4, ASIDE-11, ASIDE-19: the keys of the second row work also with the focus in the
// transcript of the chat (issue #92).
#[tokio::test]
async fn the_tab_keys_work_in_the_transcript() {
    let (root, mut a) = side_app("side-transcript", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/btw why?");
    let side = info::key(&a);
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    key(&mut a, KeyCode::Tab);
    assert_eq!(
        input::key_pane(&a),
        Pane::Transcript,
        "the focus is in the transcript"
    );
    alt(&mut a, 'h');
    assert_eq!(info::key(&a), CHAT_KEY, "chat.side_prev shows the thread");
    alt(&mut a, 'l');
    assert_eq!(info::key(&a), side, "chat.side_next shows the side chat");
    alt(&mut a, 'k');
    assert_eq!(info::key(&a), CHAT_KEY, "chat.side_close shows the thread");
    assert!(
        query::agent(&a).side_tabs(0).is_empty(),
        "the side chat is closed"
    );
    common::until(&mut a, "the closed fork in the record of the mock", |_| {
        record(&root, "mock-forks.json")
            .first()
            .is_some_and(|f| f["closed"] == true)
    })
    .await;
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-5, ASIDE-9: the second row shows the thread, the side chats and the forks of the active
// session only.
#[tokio::test]
async fn side_chats_stand_in_a_second_row() {
    let (root, mut a) = side_app("side-row", &[]);
    a.open_panel();
    alt(&mut a, 'j');
    alt(&mut a, 'j');
    a.on_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::ALT));
    let screen = draw(&mut a, 240, 40);
    let row = screen
        .iter()
        .find(|r| r.contains("side 1"))
        .unwrap_or_else(|| panic!("{screen:#?}"));
    assert!(
        row.contains("side 2") && row.contains("0-0") && row.contains("thre"),
        "the thread, two side chats and the fork: {row}"
    );
    a.switch_session(1);
    let screen = draw(&mut a, 120, 40);
    assert!(!screen.iter().any(|r| r.contains("side 1")), "{screen:#?}");
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-5, ASIDE-10, ASIDE-11, ASIDE-19: a click chooses a tab, and `×` closes the side chat.
#[tokio::test]
async fn the_second_row_chooses_and_closes() {
    let (root, mut a) = side_app("side-click", &[]);
    a.open_panel();
    alt(&mut a, 'j');
    let side = info::key(&a);
    draw(&mut a, 120, 40);
    let tab = |key: Option<&str>, close: bool| Target::SideTab(key.map(str::to_string), close);
    click(&mut a, tab(None, false));
    assert_eq!(info::key(&a), CHAT_KEY, "the thread tab");
    draw(&mut a, 120, 40);
    click(&mut a, tab(Some(&side), false));
    assert_eq!(info::key(&a), side, "the side tab");
    draw(&mut a, 120, 40);
    click(&mut a, tab(Some(&side), true));
    assert_eq!(info::key(&a), CHAT_KEY);
    let screen = draw(&mut a, 120, 40);
    assert!(
        !screen.iter().any(|r| r.contains("side 1")),
        "the second row is gone: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-6: an agent that cannot fork a session gets no side chat, and the chat says why.
#[tokio::test]
async fn an_agent_without_a_copy_gets_no_side_chat() {
    let (root, mut a) = side_app("side-nofork", &[("ZENDO_MOCK_NO_FORK", "1")]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/btw why?");
    common::until(&mut a, "the error of no side chats", |a| {
        query::agent(a).threads().get(CHAT_KEY).is_some_and(|t| {
            t.items()
                .iter()
                .any(|i| matches!(i, Item::Error(e) if e.contains("no side chats")))
        })
    })
    .await;
    assert!(query::agent(&a).side_tabs(0).is_empty());
    assert_eq!(info::key(&a), CHAT_KEY);
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-20: a question of the agent of a side chat marks its tab and the button of its session.
#[tokio::test]
async fn a_question_in_a_side_chat_marks_its_tab_and_session() {
    let (root, mut a) = side_app("side-asks", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/side ask me");
    let side = info::key(&a);
    common::until(&mut a, "a question of the side chat", |a| {
        query::agent(a)
            .threads()
            .get(&side)
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    let screen = draw(&mut a, 200, 40);
    let row = screen
        .iter()
        .find(|r| r.contains("side 1"))
        .unwrap_or_else(|| panic!("{screen:#?}"));
    assert!(row.contains("side 1 ask me!"), "{row}");
    assert!(
        screen.iter().any(|r| r.contains("F6") && r.contains('!')),
        "{screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-2, ASIDE-24: when the agent stops, a side chat stays; its next question goes to a new
// read-only fork of its own session.
#[tokio::test]
async fn a_stopped_agent_keeps_the_side_chats_read_only() {
    let (root, mut a) = side_app("side-exit", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/side why");
    let side = info::key(&a);
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    let old = query::agent(&a)
        .threads()
        .get(&side)
        .unwrap()
        .session()
        .map(String::from)
        .unwrap();
    // The process stops for real: an exit that the test fakes while it runs comes a second time
    // when the next question starts a new agent and so ends the old process, and that late exit
    // takes the new fork of the side chat away.
    a.stop_agent();
    common::until(&mut a, "the exit of the agent", |a| {
        query::agent(a).agent_down().is_some()
    })
    .await;
    assert_eq!(
        query::agent(&a).side_tabs(0).len(),
        1,
        "the side chat stays"
    );
    assert_eq!(info::key(&a), side);
    send(&mut a, "and now");
    let asked = |a: &App| {
        query::agent(a).threads().get(&side).is_some_and(|t| {
            t.items()
                .iter()
                .any(|i| matches!(i, Item::User(q) if q == "and now"))
        })
    };
    common::until(
        &mut a,
        "the answer of the new session of the side chat",
        |a| {
            asked(a)
                && answered(a, &side)
                && query::agent(a).threads().get(&side).is_some_and(|t| {
                    t.session().is_some_and(|s| s != old)
                        && matches!(t.items().iter().last(), Some(Item::Agent(_)))
                })
        },
    )
    .await;
    assert!(
        query::agent(&a).agent_running(),
        "the new agent runs: {:?}",
        query::agent(&a).agent_down()
    );
    assert!(
        common::input::empty(&a),
        "the question went: {:?}",
        common::input::text(&a)
    );
    the_question_goes_to_a_read_only_fork(&root, &old, "and now");
    let _ = fs::remove_dir_all(&root);
}

/// The records of the mock agent in `root`: the side chat forked its own session `old`, and the
/// question `q` went to the new fork, read-only.
fn the_question_goes_to_a_read_only_fork(root: &Path, old: &str, q: &str) {
    let forks = record(root, "mock-forks.json");
    assert_eq!(
        forks.last().unwrap()["parent"],
        old,
        "the side chat forks its own session: {forks:?}"
    );
    let prompts = record(root, "mock-prompts.json");
    let last = prompts.last().unwrap();
    assert!(
        last["text"].as_str().is_some_and(|t| t.ends_with(q)),
        "the question goes to the new fork: {prompts:?}"
    );
    assert_eq!(last["mode"], "read-only", "{prompts:?}");
}

// ASIDE-24: a new thread ends the side chats of the old one.
#[tokio::test]
async fn a_new_thread_closes_its_side_chats() {
    let (root, mut a) = side_app("side-new", &[]);
    a.open_panel();
    alt(&mut a, 'j');
    alt(&mut a, 'h');
    assert_eq!(query::agent(&a).side_tabs(0).len(), 1);
    ctrl(&mut a, 'n');
    assert!(query::agent(&a).side_tabs(0).is_empty());
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-18: a fork that fails shows the error in the side chat and keeps its question in its input.
#[tokio::test]
async fn a_failed_fork_keeps_the_question() {
    let (root, mut a) = side_app("side-fail", &[("ZENDO_MOCK_FAIL_FORK", "1")]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/side why");
    let side = info::key(&a);
    common::until(&mut a, "the error and the end of the turn", |a| {
        query::agent(a).threads().get(&side).is_some_and(|t| {
            t.busy().is_none() && t.items().iter().any(|i| matches!(i, Item::Error(_)))
        })
    })
    .await;
    assert_eq!(info::key(&a), side, "the side chat stays");
    assert_eq!(common::input::text(&a), "why");
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-12, ASIDE-15, ASIDE-22: a side chat has its own input, no terminal and no new thread, and a
// session has at most 5 of them.
#[tokio::test]
async fn a_side_chat_has_its_own_input_and_its_limits() {
    let (root, mut a) = side_app("side-limits", &[]);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "for the thread");
    alt(&mut a, 'j');
    assert!(common::input::empty(&a), "the side chat has its own input");
    typ(&mut a, "for the side");
    alt(&mut a, 'h');
    assert_eq!(common::input::text(&a), "for the thread");
    alt(&mut a, 'l');
    assert_eq!(common::input::text(&a), "for the side");
    ctrl(&mut a, 'o');
    assert!(flash(&a).contains("stays in zendo"), "{}", flash(&a));
    ctrl(&mut a, 'n');
    assert!(flash(&a).contains("no new thread"), "{}", flash(&a));
    (0..4).for_each(|_| alt(&mut a, 'j'));
    assert_eq!(query::agent(&a).side_tabs(0).len(), 5);
    alt(&mut a, 'h');
    while info::key(&a) != CHAT_KEY {
        alt(&mut a, 'h');
    }
    a.composer(AgentMsg::input_clear);
    send(&mut a, "/side one more");
    assert_eq!(query::agent(&a).side_tabs(0).len(), 5);
    assert_eq!(
        common::input::text(&a),
        "/side one more",
        "what the user sent stays in the input"
    );
    assert!(flash(&a).contains("5 side chats"), "{}", flash(&a));
    let _ = fs::remove_dir_all(&root);
}

// ASIDE-3, ASIDE-18: an error of no thread does not take the first question of a side chat, which
// goes with the boundary.
#[tokio::test]
async fn other_errors_while_the_fork_is_made() {
    let (root, mut a) = side_app("side-err", &[]);
    a.open_panel();
    ask_thread(&mut a, "first").await;
    send(&mut a, "/side why now");
    let side = info::key(&a);
    a.on_agent(Event::Error {
        key: None,
        text: "something else".into(),
    });
    common::until(&mut a, "the answer of the side chat", |a| {
        answered(a, &side)
    })
    .await;
    let prompts = record(&root, "mock-prompts.json");
    let to_side: Vec<&Value> = prompts
        .iter()
        .filter(|p| p["text"].as_str().is_some_and(|t| t.contains("why now")))
        .collect();
    assert_eq!(to_side.len(), 1, "{prompts:?}");
    assert!(
        to_side[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("This is a side conversation"),
        "{prompts:?}"
    );
    let _ = fs::remove_dir_all(&root);
}
