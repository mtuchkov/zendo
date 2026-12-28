//! The start instructions of the repository, `.zendo/instructions_on_session_start.md`: each agent
//! session of a thread gets them at its start as its system prompt (ACP `systemPrompt`, mode
//! `append`), and no question carries them (docs/zendo/claude.md, CLAUDE-9, CLAUDE-83 to
//! CLAUDE-85). The tests read what zendo sent in the log of the agent.
use crate::common;

use common::{config, key, repo, typ, until};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item};
use zendo::keys::KeyCode;
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-12-27-start.md";
const FILE: &str = ".zendo/instructions_on_session_start.md";
const RENAME: &str =
    "rename .zendo/prompt.md to .zendo/instructions_on_session_start.md: zendo reads only the new name";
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
        .filter_map(|m| Some((m["id"].to_string(), m["result"]["sessionId"].as_str()?.into())))
        .collect();
    let methods = ["session/new", "session/load", "session/fork"];
    let asked = frames(log, "Stdin").into_iter();
    asked
        .filter(|m| methods.contains(&m["method"].as_str().unwrap_or("")))
        .map(|m| {
            let p = &m["params"];
            let given = p["sessionId"].as_str().filter(|_| m["method"] == "session/load");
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
            let blocks = m["params"]["prompt"].as_array().cloned().unwrap_or_default();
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

// ---- The app ----

/// A repository with one note and the files `files`, and an app whose mock agent has `env`.
fn app_with(name: &str, files: &[(&str, &str)], env: &[(&str, &str)]) -> (PathBuf, App) {
    let mut all = vec![(NOTE, "# Start\n")];
    all.extend_from_slice(files);
    let root = repo(name, &all);
    let mut cfg = config(&root);
    for (k, v) in env {
        cfg.agent_env.vars.insert(k.to_string(), v.to_string());
    }
    let mut a = App::new(cfg).unwrap();
    // The library knows the files of the repository before the first session starts.
    a.look();
    (root, a)
}

/// Send `q` from the chat input of the thread of session 0, and wait for the end of each turn and
/// queue.
async fn ask(a: &mut App, q: &str) {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of each turn and queue", |a| {
        let threads = query::agent(a).threads();
        threads.values().all(|t| t.busy().is_none() && t.queue().is_empty())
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
    assert_eq!(text(first).as_deref(), Some("end with KIWI\n"), "{starts:?}");
    assert_eq!(second.0, first.0, "the edit does not start a new session");
    assert_ne!(third.0, first.0, "`/new` starts a new session");
    assert_eq!(text(third).as_deref(), Some("end with LEMON\n"), "{starts:?}");
    let carried = prompts.iter().any(|(_, t)| t.contains("KIWI") || t.contains("LEMON"));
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
    ask(&mut a, "/new again?").await;
    assert_eq!(lines(&a, RENAME), 2, "the new thread asks again");
    let log = root.join(".zendo/agent.log");
    let starts = starts(&log);
    assert!(starts.iter().all(|s| s.text.is_none()), "{starts:?}");
    let prompts = prompts(&log);
    assert!(prompts.iter().all(|(_, t)| !t.contains("old words")), "{prompts:?}");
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
    assert!(prompts.iter().all(|(_, t)| !t.contains("KIWI")), "{prompts:?}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
