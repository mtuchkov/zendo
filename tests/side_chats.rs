//! Side chats at the agent level: a copy of a session over ACP (`session/fork`), its read-only mode,
//! and the *no* to each of its permission requests, against the mock agent.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;
use zendo::agent::{self, AgentHandle, Cmd, Event};
use zendo::app::session_key;

/// A folder of its own for each test, with `.zendo` for the records of the mock agent.
fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zendo-test-side-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join(".zendo")).unwrap();
    d
}

async fn next(rx: &mut UnboundedReceiver<Event>) -> Event {
    tokio::time::timeout(Duration::from_secs(20), rx.recv()).await.expect("timeout").expect("closed")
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
    let env: BTreeMap<String, String> = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let (h, mut rx) = agent::spawn(env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(), env, dir.to_path_buf(), None);
    let Event::Ready { can_fork, .. } = next(&mut rx).await else { panic!("the agent is not ready") };
    (h, rx, can_fork)
}

/// Open the session of the thread `key` and return its id.
async fn open(h: &AgentHandle, rx: &mut UnboundedReceiver<Event>, key: &str) -> String {
    h.send(Cmd::Open { key: key.into(), known: None });
    match until(rx, |e| matches!(e, Event::Session { key: k, .. } if k == key)).await.pop() {
        Some(Event::Session { id, .. }) => id,
        e => panic!("no session: {e:?}"),
    }
}

/// A record of the mock agent in `.zendo`, or an empty list.
fn record(dir: &Path, name: &str) -> Vec<Value> {
    std::fs::read_to_string(dir.join(".zendo").join(name)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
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
    h.send(Cmd::Fork { key: side.clone(), from: parent.clone(), servers_of: thread.clone(), read_only: false });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if *key == side)).await;
    let Some(Event::Session { id, resumed, .. }) = seen.last() else { panic!("no copy: {seen:?}") };
    assert!(!resumed);
    assert_ne!(id, &parent, "the copy is a new session");
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["parent"], parent.as_str());
    assert_eq!(forks[0]["id"], id.as_str());
    assert_eq!(forks[0]["mcp_servers"][0]["args"], serde_json::json!(["mcp", "--session", "1"]));

    h.send(Cmd::Prompt { key: side.clone(), known: None, text: "Question: what does the parser do?".into(), attach: vec![] });
    until(&mut rx, |e| matches!(e, Event::TurnEnd { key, .. } if *key == side)).await;
    let prompts = record(&dir, "mock-prompts.json");
    assert_eq!(prompts.len(), 1, "only the copy gets a prompt: {prompts:?}");
    assert_eq!(prompts[0]["session"], id.as_str());
    let _ = std::fs::remove_dir_all(&dir);
}

// ASIDE-2, ASIDE-17: a read-only copy is in the read-only mode of the agent before its first
// question, and zendo answers no to its permission request at once: the app gets no question, the
// chat of the copy shows what was blocked, and the file does not change.
#[tokio::test]
async fn a_read_only_copy_answers_no_to_each_permission() {
    let dir = tmpdir("read-only");
    let note = dir.join("2026-12-03-x.md");
    std::fs::write(&note, "# X\n\n- a\n").unwrap();
    let (h, mut rx, _) = start(&dir, &[("ZENDO_MOCK_RECORD_PROMPTS", "1")]).await;
    let parent = open(&h, &mut rx, "x").await;
    h.send(Cmd::Fork { key: "x side".into(), from: parent, servers_of: "x".into(), read_only: true });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if key == "x side")).await;
    let Some(Event::Session { id, .. }) = seen.last() else { panic!("no copy: {seen:?}") };
    let id = id.clone();

    let text = format!("Note file: {}\nQuestion: add a line", note.display());
    h.send(Cmd::Prompt { key: "x side".into(), known: None, text, attach: vec![] });
    let seen = until(&mut rx, |e| matches!(e, Event::TurnEnd { key, .. } if key == "x side")).await;
    assert!(!seen.iter().any(|e| matches!(e, Event::Permission { .. })), "no question reaches the app: {seen:?}");
    assert!(seen.iter().any(|e| matches!(e, Event::Blocked { key, title } if key == "x side" && title.contains("Edit"))), "{seen:?}");
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "# X\n\n- a\n");
    let prompts = record(&dir, "mock-prompts.json");
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert_eq!(prompts[0]["session"], id.as_str());
    assert_eq!(prompts[0]["mode"], "read-only", "the mode is set before the question");
    let _ = std::fs::remove_dir_all(&dir);
}

// ASIDE-6: an agent that cannot copy a session, or that has no read-only mode, gives no copy, and
// zendo says why; a copy without a read-only mode is closed at once.
#[tokio::test]
async fn an_agent_without_a_copy_or_a_read_only_mode_says_so() {
    let dir = tmpdir("no-fork");
    let (h, mut rx, can_fork) = start(&dir, &[("ZENDO_MOCK_NO_FORK", "1")]).await;
    assert!(!can_fork);
    let parent = open(&h, &mut rx, "y").await;
    h.send(Cmd::Fork { key: "y side".into(), from: parent, servers_of: "y".into(), read_only: true });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if key == "y side")).await;
    assert!(matches!(seen.last(), Some(Event::Error { text, .. }) if text.contains("cannot copy")), "{seen:?}");
    assert!(record(&dir, "mock-forks.json").is_empty());
    let _ = std::fs::remove_dir_all(&dir);

    let dir = tmpdir("no-modes");
    let (h, mut rx, can_fork) = start(&dir, &[("ZENDO_MOCK_NO_MODES", "1")]).await;
    assert!(can_fork);
    let parent = open(&h, &mut rx, "z").await;
    h.send(Cmd::Fork { key: "z side".into(), from: parent, servers_of: "z".into(), read_only: true });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if key == "z side")).await;
    assert!(matches!(seen.last(), Some(Event::Error { text, .. }) if text.contains("no read-only mode")), "{seen:?}");
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["closed"], true, "the copy is closed: {forks:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ASIDE-6, ASIDE-17: an agent that refuses the read-only mode gives no side chat; its fork is
// closed at once.
#[tokio::test]
async fn an_agent_that_refuses_the_read_only_mode_gives_no_side_chat() {
    let dir = tmpdir("refuse");
    let (h, mut rx, _) = start(&dir, &[("ZENDO_MOCK_REFUSE_MODE", "1")]).await;
    let parent = open(&h, &mut rx, "r").await;
    h.send(Cmd::Fork { key: "r side".into(), from: parent, servers_of: "r".into(), read_only: true });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if key == "r side")).await;
    assert!(matches!(seen.last(), Some(Event::Error { text, .. }) if text.contains("no read-only mode")), "{seen:?}");
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks[0]["closed"], true, "{forks:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ASIDE-2, ASIDE-4: a closed side chat ends its fork, and a later question for it opens no new
// session that could change files.
#[tokio::test]
async fn a_closed_side_chat_does_not_come_back_as_a_session() {
    let dir = tmpdir("closed");
    let (h, mut rx, _) = start(&dir, &[]).await;
    let parent = open(&h, &mut rx, "c").await;
    h.send(Cmd::Fork { key: "c side".into(), from: parent, servers_of: "c".into(), read_only: true });
    until(&mut rx, |e| matches!(e, Event::Session { key, .. } if key == "c side")).await;
    h.send(Cmd::Forget { key: "c side".into() });
    h.send(Cmd::Prompt { key: "c side".into(), known: None, text: "again".into(), attach: vec![] });
    let seen = until(&mut rx, |e| matches!(e, Event::Session { key, .. } | Event::Error { key: Some(key), .. } if key == "c side")).await;
    assert!(matches!(seen.last(), Some(Event::Error { text, .. }) if text.contains("closed")), "{seen:?}");
    let forks = record(&dir, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(forks[0]["closed"], true, "{forks:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
