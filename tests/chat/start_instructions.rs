//! The start instructions of the repository, `.zendo/instructions_on_session_start.md`: each agent
//! session of a thread gets them at its start as its system prompt (ACP `systemPrompt`, mode
//! `append`), and no question carries them (docs/zendo/claude.md, CLAUDE-9, CLAUDE-83 to
//! CLAUDE-85). The tests read what zendo sent in the log of the agent.
use crate::common;

use common::waits::WITHIN;
use common::{config, key, repo, typ, until};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;
use zendo::agent::{self, AgentHandle};
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, info};
use zendo::core::shared::agent::{Cmd, Event};
use zendo::keys::KeyCode;
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-12-27-start.md";
const FILE: &str = ".zendo/instructions_on_session_start.md";
const RENAME: &str = "rename .zendo/prompt.md to .zendo/instructions_on_session_start.md: zendo reads only the new name";
const NONE_TAKEN: &str = "this agent takes no start instructions, so it did not get .zendo/instructions_on_session_start.md";

/// A session start that zendo asked the agent for: how (`session/new`, `session/load` or
/// `session/fork`), the session, the text of its system prompt and its mode.
#[derive(Debug)]
pub(crate) struct Start {
    pub how: String,
    pub session: String,
    pub text: Option<String>,
    pub mode: Option<String>,
}

/// The messages of the log of the agent in one direction (`Stdin`: what zendo sent).
fn frames(log: &Path, dir: &str) -> Vec<Value> {
    let text = fs::read_to_string(log).unwrap_or_default();
    let mark = format!(" {dir} ");
    text.lines()
        .filter_map(|l| l.split_once(&mark))
        .filter_map(|(_, json)| serde_json::from_str::<Value>(json).ok())
        .collect()
}

/// The session starts that zendo asked for, in order, with the session of each from its answer
/// (a new session and a fork) or from the request (a load).
pub(crate) fn starts(log: &Path) -> Vec<Start> {
    let answers: HashMap<String, String> = frames(log, "Stdout")
        .into_iter()
        .filter_map(|m| {
            Some((
                m["id"].to_string(),
                m["result"]["sessionId"].as_str()?.into(),
            ))
        })
        .collect();
    let methods = ["session/new", "session/load", "session/fork"];
    let asked = frames(log, "Stdin").into_iter();
    asked
        .filter(|m| methods.contains(&m["method"].as_str().unwrap_or("")))
        .map(|m| {
            let p = &m["params"];
            let given = p["sessionId"]
                .as_str()
                .filter(|_| m["method"] == "session/load");
            let session = given.map(str::to_string);
            let session = session.or_else(|| answers.get(&m["id"].to_string()).cloned());
            let text = p["systemPrompt"]["content"].as_array().map(|blocks| {
                let texts = blocks.iter().filter_map(|b| b["text"].as_str());
                texts.collect::<String>()
            });
            Start {
                how: m["method"].as_str().unwrap_or("").into(),
                session: session.unwrap_or_default(),
                text,
                mode: p["systemPrompt"]["mode"].as_str().map(str::to_string),
            }
        })
        .collect()
}

/// The prompts that zendo sent, each with its session and its text.
pub(crate) fn prompts(log: &Path) -> Vec<(String, String)> {
    let sent = frames(log, "Stdin").into_iter();
    sent.filter(|m| m["method"] == "session/prompt")
        .map(|m| {
            let blocks = m["params"]["prompt"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let text: Vec<&str> = blocks.iter().filter_map(|b| b["text"].as_str()).collect();
            let session = m["params"]["sessionId"].as_str().unwrap_or("");
            (session.to_string(), text.join("\n"))
        })
        .collect()
}

/// The start of the session `session`.
fn start_of<'a>(starts: &'a [Start], session: &str) -> &'a Start {
    let found = starts.iter().find(|s| s.session == session);
    found.unwrap_or_else(|| panic!("no start of {session}: {starts:?}"))
}

/// The prompt that asked `question`.
fn prompt_of<'a>(prompts: &'a [(String, String)], question: &str) -> &'a (String, String) {
    let end = format!("Question: {question}");
    let found = prompts.iter().find(|(_, text)| text.ends_with(&end));
    found.unwrap_or_else(|| panic!("no prompt of {question}: {prompts:?}"))
}

// ---- The connection to the agent ----

async fn next(rx: &mut UnboundedReceiver<Event>) -> Event {
    time::timeout(WITHIN, rx.recv())
        .await
        .expect("not within WITHIN: the next event of the agent")
        .expect("closed")
}

/// The events up to the first that `done` takes, that one last.
async fn events_until(
    rx: &mut UnboundedReceiver<Event>,
    done: impl Fn(&Event) -> bool,
) -> Vec<Event> {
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

/// A folder of its own for the test, with `.zendo` for the log of the agent; what an earlier run
/// left is gone first.
fn folder(name: &str) -> PathBuf {
    let d = env::temp_dir().join(format!("zendo-test-start-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join(".zendo")).unwrap();
    d
}

/// The mock agent in `dir` with the environment `env`, which logs into `.zendo/agent.log`, and
/// whether it takes start instructions.
async fn start(dir: &Path, env: &[(&str, &str)]) -> (AgentHandle, UnboundedReceiver<Event>, bool) {
    let env: BTreeMap<String, String> = env
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let log = Some(dir.join(".zendo/agent.log"));
    let command = env!("CARGO_BIN_EXE_zendo-mock-agent").to_string();
    let (h, mut rx) = agent::spawn(command, env, dir.to_path_buf(), log);
    let Event::Ready {
        can_instructions, ..
    } = next(&mut rx).await
    else {
        panic!("the agent is not ready")
    };
    (h, rx, can_instructions)
}

/// The session that the thread `key` got.
async fn session_of(rx: &mut UnboundedReceiver<Event>, key: &str) -> String {
    let seen = events_until(
        rx,
        |e| matches!(e, Event::Session { key: k, .. } if k == key),
    )
    .await;
    match seen.last() {
        Some(Event::Session { id, .. }) => id.clone(),
        e => panic!("no session: {e:?}"),
    }
}

// CLAUDE-9: each start of a session of a thread gets the start instructions as its system prompt
// in the mode `append`: a new session that an open or a first question starts, the resume of an
// earlier session and a fork; no question carries them.
#[tokio::test]
async fn each_session_start_of_a_thread_gets_the_start_instructions() {
    let dir = folder("each");
    let (h, mut rx, takes) = start(&dir, &[]).await;
    assert!(takes, "the mock agent takes start instructions");
    let rules = || Some("end with KIWI".to_string());
    let open = |key: &str, known: Option<String>| Cmd::Open {
        key: key.into(),
        known,
        instructions: rules(),
    };
    h.send(open("(chat)", None));
    let first = session_of(&mut rx, "(chat)").await;
    h.send(Cmd::Prompt {
        key: "(chat 2)".into(),
        known: None,
        text: "Question: why?".into(),
        attach: vec![],
        reads: vec![],
        instructions: rules(),
    });
    let asked = session_of(&mut rx, "(chat 2)").await;
    events_until(
        &mut rx,
        |e| matches!(e, Event::TurnEnd { key, .. } if key == "(chat 2)"),
    )
    .await;
    h.send(open("(chat 3)", Some(first.clone())));
    let resumed = session_of(&mut rx, "(chat 3)").await;
    h.send(Cmd::Fork {
        key: "(side 0.1)".into(),
        from: first.clone(),
        servers_of: "(chat)".into(),
        read_only: false,
        instructions: rules(),
    });
    let fork = session_of(&mut rx, "(side 0.1)").await;
    let log = dir.join(".zendo/agent.log");
    let starts = starts(&log);
    for (how, session) in [
        ("new", &first),
        ("new", &asked),
        ("load", &resumed),
        ("fork", &fork),
    ] {
        let how = format!("session/{how}");
        let s = starts
            .iter()
            .find(|s| s.session == *session && s.how == how);
        let s = s.unwrap_or_else(|| panic!("no {how} of {session}: {starts:?}"));
        assert_eq!(
            s.text.as_deref(),
            Some("end with KIWI"),
            "{how}: {starts:?}"
        );
        assert_eq!(s.mode.as_deref(), Some("append"), "{how}: {starts:?}");
    }
    let prompts = prompts(&log);
    assert!(
        prompts.iter().all(|(_, t)| !t.contains("KIWI")),
        "{prompts:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// CLAUDE-84: an agent that does not advertise start instructions says so when it is ready, and
// its sessions get no system prompt.
#[tokio::test]
async fn an_agent_without_start_instructions_gets_none_and_says_so_when_ready() {
    let dir = folder("none");
    let env = [("ZENDO_MOCK_NO_SYSTEM_PROMPT", "1")];
    let (h, mut rx, takes) = start(&dir, &env).await;
    assert!(!takes, "the agent takes no start instructions");
    h.send(Cmd::Open {
        key: "(chat)".into(),
        known: None,
        instructions: Some("end with KIWI".into()),
    });
    let id = session_of(&mut rx, "(chat)").await;
    let starts = starts(&dir.join(".zendo/agent.log"));
    assert_eq!(start_of(&starts, &id).text, None, "{starts:?}");
    let _ = fs::remove_dir_all(&dir);
}

// ---- The app ----

/// A repository with one note and the files `files`, and an app whose mock agent has `env`.
fn app_with(name: &str, files: &[(&str, &str)], env: &[(&str, &str)]) -> (PathBuf, App) {
    let mut all = vec![(NOTE, "# Start\n")];
    all.extend_from_slice(files);
    let root = repo(name, &all);
    let a = app_in(&root, env);
    (root, a)
}

/// An app in `root` whose mock agent has `env`.
fn app_in(root: &Path, env: &[(&str, &str)]) -> App {
    let mut cfg = config(root);
    for (k, v) in env {
        cfg.agent_env.vars.insert(k.to_string(), v.to_string());
    }
    let mut a = App::new(cfg).unwrap();
    // The library knows the files of the repository before the first session starts.
    a.look();
    a
}

/// Send `q` from the chat input of the thread of session 0, and wait for the end of each turn and
/// queue.
async fn ask(a: &mut App, q: &str) {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of each turn and queue", |a| {
        let threads = query::agent(a).threads();
        threads
            .values()
            .all(|t| t.busy().is_none() && t.queue().is_empty())
    })
    .await;
}

/// The lines of zendo in the thread of session 0 that are `line`.
fn lines(a: &App, line: &str) -> usize {
    let thread = query::agent(a).threads().get(CHAT_KEY);
    let items = thread.map(|t| t.items().to_vec()).unwrap_or_default();
    items
        .iter()
        .filter(|i| matches!(i, Item::Info(t) if t == line))
        .count()
}

// CLAUDE-9, CLAUDE-83: a new thread starts with the file as it is then; an edit does not go into
// the session that runs, and `/new` starts with the edited text. No question carries the file.
#[tokio::test]
async fn a_new_thread_and_new_start_with_the_file_as_it_is_then() {
    let (root, mut a) = app_with("start-edit", &[(FILE, "end with KIWI\n")], &[]);
    a.open_panel();
    ask(&mut a, "first?").await;
    // CLAUDE-84: an agent that takes start instructions got them: no line says otherwise.
    assert_eq!(lines(&a, NONE_TAKEN), 0, "the agent got the file");
    fs::write(root.join(FILE), "end with LEMON\n").unwrap();
    a.look();
    ask(&mut a, "second?").await;
    ask(&mut a, "/new third?").await;
    let log = root.join(".zendo/agent.log");
    let (starts, prompts) = (starts(&log), prompts(&log));
    let (first, second, third) = (
        prompt_of(&prompts, "first?"),
        prompt_of(&prompts, "second?"),
        prompt_of(&prompts, "third?"),
    );
    let text = |p: &(String, String)| start_of(&starts, &p.0).text.clone();
    assert_eq!(
        text(first).as_deref(),
        Some("end with KIWI\n"),
        "{starts:?}"
    );
    assert_eq!(second.0, first.0, "the edit does not start a new session");
    assert_ne!(third.0, first.0, "`/new` starts a new session");
    assert_eq!(
        text(third).as_deref(),
        Some("end with LEMON\n"),
        "{starts:?}"
    );
    let carried = prompts
        .iter()
        .any(|(_, t)| t.contains("KIWI") || t.contains("LEMON"));
    assert!(!carried, "no question carries the file: {prompts:?}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-85: with only `.zendo/prompt.md`, zendo does not read it, and each new thread starts with
// the line that asks for the rename.
#[tokio::test]
async fn only_the_old_name_is_not_read_and_each_new_thread_asks_for_the_rename() {
    let (root, mut a) = app_with("start-old", &[(".zendo/prompt.md", "old words\n")], &[]);
    a.open_panel();
    ask(&mut a, "first?").await;
    assert_eq!(lines(&a, RENAME), 1, "the first thread asks for the rename");
    // `/new` starts a thread with no items of the old one: its line is its own.
    ask(&mut a, "/new again?").await;
    assert_eq!(lines(&a, RENAME), 1, "the new thread asks again");
    let log = root.join(".zendo/agent.log");
    let starts = starts(&log);
    assert!(starts.iter().all(|s| s.text.is_none()), "{starts:?}");
    let prompts = prompts(&log);
    assert!(
        prompts.iter().all(|(_, t)| !t.contains("old words")),
        "{prompts:?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-84: an agent that takes no start instructions gets no file, and one line in the thread
// says so at its start.
#[tokio::test]
async fn an_agent_without_start_instructions_says_so_in_the_thread() {
    let env = [("ZENDO_MOCK_NO_SYSTEM_PROMPT", "1")];
    let (root, mut a) = app_with("start-none", &[(FILE, "end with KIWI\n")], &env);
    a.open_panel();
    ask(&mut a, "first?").await;
    assert_eq!(lines(&a, NONE_TAKEN), 1, "one line says so");
    let log = root.join(".zendo/agent.log");
    let starts = starts(&log);
    assert!(starts.iter().all(|s| s.text.is_none()), "{starts:?}");
    let prompts = prompts(&log);
    assert!(
        prompts.iter().all(|(_, t)| !t.contains("KIWI")),
        "{prompts:?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-9: a side chat forks the session of its thread, and the fork starts with the file as its
// system prompt.
#[tokio::test]
async fn a_side_chat_starts_its_fork_with_the_file() {
    let (root, mut a) = app_with("start-side", &[(FILE, "end with KIWI\n")], &[]);
    a.open_panel();
    ask(&mut a, "first?").await;
    a.focus_on(Focus::Claude);
    typ(&mut a, "/side what does it say?");
    key(&mut a, KeyCode::Enter);
    let log = root.join(".zendo/agent.log");
    until(&mut a, "the start of the fork of the side chat", |_| {
        starts(&log).iter().any(|s| s.how == "session/fork")
    })
    .await;
    let starts = starts(&log);
    let fork = starts.iter().find(|s| s.how == "session/fork").unwrap();
    assert_eq!(fork.text.as_deref(), Some("end with KIWI\n"), "{starts:?}");
    assert_eq!(fork.mode.as_deref(), Some("append"), "{starts:?}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-85, FAIL-1: a file of the new name that zendo cannot read is there: no line asks for the
// rename of the old one, the agent gets no start instructions, and the warning names the file.
#[tokio::test]
async fn a_file_that_zendo_cannot_read_is_there_and_shows_as_a_warning() {
    let files = [(NOTE, "# Start\n"), (".zendo/prompt.md", "old words\n")];
    let root = repo("start-unreadable", &files);
    fs::write(root.join(FILE), [0xff, 0xfe, b'x']).unwrap();
    let mut a = app_in(&root, &[]);
    a.open_panel();
    ask(&mut a, "first?").await;
    assert_eq!(lines(&a, RENAME), 0, "the new name is there: no rename");
    let warning = info::warning(&a).unwrap_or_default();
    assert!(
        warning.contains(FILE),
        "the warning names the file: {warning:?}"
    );
    let starts = starts(&root.join(".zendo/agent.log"));
    assert!(starts.iter().all(|s| s.text.is_none()), "{starts:?}");
    fs::write(root.join(FILE), "end with KIWI\n").unwrap();
    a.look();
    let warning = info::warning(&a).unwrap_or_default();
    assert!(
        !warning.contains(FILE),
        "a readable file ends the warning: {warning:?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-84: with no file there is nothing that the agent did not get: an agent that takes no
// start instructions shows no line.
#[tokio::test]
async fn an_agent_without_start_instructions_and_no_file_shows_no_line() {
    let env = [("ZENDO_MOCK_NO_SYSTEM_PROMPT", "1")];
    let (root, mut a) = app_with("start-none-no-file", &[], &env);
    a.open_panel();
    ask(&mut a, "first?").await;
    assert_eq!(lines(&a, NONE_TAKEN), 0, "no file: no line");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
