//! Forks: a child zendo session of a thread, in its own worktree, that its parent knows and talks to
//! (FORK, forks.md and forks-talk.md).
use crate::common;
use crate::common::session_key;

use common::waits::{looked_again, tick_until};
use common::{app, config, ctrl, draw, key, repo, saved, typ, until};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, process};
use zendo::board::tools::Ctx;
use zendo::board::{Beat, Journal, tools};
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, SESSIONS, info};
use zendo::core::shared::agent as zendo_agent;
use zendo::core::shared::board::{BoardWatch, SessionInfo};
use zendo::core::shared::session;
use zendo::core::shared::session::TERMINALS;
use zendo::core::{agent as core_agent, app as core_app};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::Driver as App;
use zendo::setup::codex_trust;
use zendo::text::select::Region;
use zendo::text::session_ids as ids;
use zendo::{board, mcp, runtime};

/// A board folder of its own for each test.
fn board_dir(name: &str) -> PathBuf {
    let d = env::temp_dir().join(format!("zendo-test-forks-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn ctx(dir: &PathBuf, session: usize) -> Ctx {
    Ctx {
        journal: Journal::at(dir),
        repo: "/r".into(),
        session,
        exe: "/opt/zendo".into(),
        choose_for: Duration::ZERO,
    }
}

/// The answers of the MCP server of `session` to `lines`.
fn talk(session: usize, ctx: Option<&Ctx>, lines: &[Value]) -> Vec<Value> {
    let input: String = lines.iter().map(|l| format!("{l}\n")).collect();
    let mut out = Vec::new();
    mcp::serve_with(input.as_bytes(), &mut out, (session, "1.2.3"), ctx).unwrap();
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn call(id: u32, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

fn instructions(session: usize, ctx: &Ctx) -> String {
    talk(session, Some(ctx), &[call(1, "initialize", json!({}))])[0]["result"]["instructions"]
        .as_str()
        .unwrap()
        .to_string()
}

// FORK-4, FORK-12: a session hears that the user may open forks of it; a fork hears of its parent,
// its worktree and the commit to make it from; both may talk freely on the board.
#[test]
fn the_instructions_tell_of_forks_and_free_talk() {
    let dir = board_dir("instructions");
    let c = ctx(&dir, 2);
    let parent = instructions(2, &c);
    assert!(
        parent.contains("may open forks of this session") && parent.contains(".worktrees/2-<n>"),
        "{parent}"
    );
    assert!(parent.contains("talk freely"), "{parent}");
    let fork = ids::fork(2, 0);
    let child = instructions(fork, &ctx(&dir, fork));
    assert!(
        child.contains("you are zendo session 2-0, a fork of zendo session 2"),
        "{child}"
    );
    assert!(
        child.contains("<worktree>.worktrees/2-0</worktree>"),
        "{child}"
    );
    assert!(
        child.contains("git -C .worktrees/2 rev-parse HEAD"),
        "{child}"
    );
    assert!(
        child.contains("talk freely") && child.contains("session:2"),
        "{child}"
    );
    assert!(child.contains("board watch --session 2-0"), "{child}");
    assert!(!child.contains("{{"), "{child}");
    let main_fork = instructions(ids::fork(0, 1), &ctx(&dir, ids::fork(0, 1)));
    assert!(
        main_fork.contains("git -C . rev-parse HEAD"),
        "a fork of session 0 starts from the main checkout: {main_fork}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// FORK-17: the tool `session` of a fork returns its id and the id of its parent.
#[test]
fn the_session_tool_of_a_fork_names_its_parent() {
    let r = talk(
        ids::fork(1, 3),
        None,
        &[call(
            1,
            "tools/call",
            json!({ "name": "session", "arguments": {} }),
        )],
    );
    let text: Value =
        serde_json::from_str(r[0]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, json!({ "zendo_session_id": "1-3", "parent": 1 }));
}

// FORK-3: `children` lists the open forks of the session from the heartbeat of zendo.
#[test]
fn children_lists_the_forks_of_the_session() {
    let dir = board_dir("children");
    let c = ctx(&dir, 0);
    let info = |id: usize, name: &str| SessionInfo {
        id,
        name: name.into(),
        state: "idle".into(),
    };
    let sessions = vec![
        info(0, "main"),
        info(ids::fork(0, 0), "parser"),
        info(ids::fork(0, 1), "lexer"),
        info(ids::fork(1, 0), "other"),
    ];
    c.journal
        .beat(&Beat {
            pid: process::id(),
            repo: "/r".into(),
            at: board::now_ms(),
            sessions,
        })
        .unwrap();
    let r = talk(
        0,
        Some(&c),
        &[call(
            1,
            "tools/call",
            json!({ "name": "children", "arguments": {} }),
        )],
    );
    let text: Value =
        serde_json::from_str(r[0]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let ids: Vec<&str> = text["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["0-0", "0-1"], "{text}");
    assert_eq!(text["children"][0]["worktree"], ".worktrees/0-0");
    assert_eq!(text["children"][0]["inbox"], "session:0-0");
    assert_eq!(text["children"][1]["name"], "lexer");
    let _ = fs::remove_dir_all(&dir);
}

// FORK-18: a message of the board reaches a fork at `session:<id>`.
#[test]
fn a_fork_has_an_inbox_on_the_board() {
    let dir = board_dir("inbox");
    let fork = ids::fork(0, 0);
    let ask = call(
        1,
        "tools/call",
        json!({ "name": "ask", "arguments": { "to": "session:0-0", "text": "which parser?" } }),
    );
    let r = talk(0, Some(&ctx(&dir, 0)), &[ask]);
    assert_eq!(r[0]["result"]["isError"], false, "{r:?}");
    let st = ctx(&dir, fork).journal.state();
    let m = &st.msgs[0].1;
    assert_eq!(st.recipients(m, &|_| true), vec![fork]);
    let _ = fs::remove_dir_all(&dir);
}

// ---- Forks in the app ----

const NOTE: &str = "docs/notes/2026-12-03-parser.md";

fn mock_cli() -> session::Command {
    session::Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

/// The app of `root` whose mock agent records forks and prompts, with the board in `dir` and the
/// mock command line for the terminals.
fn app_on(root: &Path, dir: &Path) -> App {
    app_with(root, dir, &[])
}

/// The app of `app_on`, whose mock agent also gets the variables `vars`.
fn app_with(root: &Path, dir: &Path, vars: &[(&str, &str)]) -> App {
    let machine = core_app::Machine {
        board: Some((dir.to_path_buf(), board::repo_of(root))),
        ..runtime::terminal::machine()
    };
    let mut cfg = core_app::Config {
        programs: core_app::Programs {
            handoff: Some(mock_cli()),
            ..Default::default()
        },
        ..config(root)
    };
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_RECORD_PROMPTS".into(), "1".into());
    for (k, v) in vars {
        cfg.agent_env.vars.insert((*k).into(), (*v).into());
    }
    App::on_machine(cfg, machine).unwrap()
}

/// A repository with one file, an app whose mock agent records forks and prompts, and a board of
/// its own.
fn fork_app(name: &str) -> (PathBuf, PathBuf, App) {
    fork_app_with(name, &[])
}

/// The repository, the board and the app of `fork_app`, whose mock agent also gets the variables
/// `vars`.
fn fork_app_with(name: &str, vars: &[(&str, &str)]) -> (PathBuf, PathBuf, App) {
    // No note: a question goes without a file, so the mock agent asks for no edit.
    let root = repo(name, &[("README.txt", "x\n")]);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let dir = board_dir(name);
    let a = app_with(&root, &dir, vars);
    (root, dir, a)
}

fn record(root: &Path, name: &str) -> Vec<Value> {
    fs::read_to_string(root.join(".zendo").join(name))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn send(a: &mut App, q: &str) {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
}

/// The thread `key` has its session and answered its last question. The tab of a fork shows the
/// copy of its thread, with its answers, before the fork has a session: only an answer after the
/// last question of a thread with a session counts.
fn answered(a: &App, key: &str) -> bool {
    query::agent(a).threads().get(key).is_some_and(|t| {
        let items = t.items().to_vec();
        let last = items.iter().rposition(|i| matches!(i, Item::User(_)));
        let after = last.map_or(&items[..], |at| &items[at + 1..]);
        t.busy().is_none()
            && t.session().is_some()
            && after.iter().any(|i| matches!(i, Item::Agent(_)))
    })
}

async fn ask_in(a: &mut App, key: &str, q: &str) {
    let before = query::agent(a)
        .threads()
        .get(key)
        .map_or(0, |t| t.items().len());
    send(a, q);
    until(a, "the next answer of the fork", |a| {
        answered(a, key)
            && query::agent(a)
                .threads()
                .get(key)
                .is_some_and(|t| t.items().len() > before + 1)
    })
    .await;
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn shown(a: &App) -> String {
    info::key(a)
}

/// The keys of the tabs of agent session `s`.
fn tabs(a: &App, s: usize) -> Vec<String> {
    query::agent(a)
        .side_tabs(s)
        .into_iter()
        .map(|x| x.key)
        .collect()
}

/// What the source of the board of `a` watches: its folder and its repository (ADR 0021).
fn watch(a: &App) -> BoardWatch {
    let Some(core_agent::Sub::Board(watch)) = query::agent(a).board_sub(Vec::new()) else {
        panic!("the app has a board")
    };
    watch
}

/// The MCP server of zendo session `session` on the board of `a`.
fn server(a: &App, session: usize) -> Ctx {
    Ctx {
        journal: Journal::at(watch(a).dir),
        repo: watch(a).repo,
        session,
        exe: "zendo".into(),
        choose_for: Duration::ZERO,
    }
}

fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

fn remove(dirs: &[&Path]) {
    dirs.iter().for_each(|d| drop(fs::remove_dir_all(d)));
}

// FORK-1, FORK-7, FORK-11: `/fork` makes a child zendo session with its own MCP server and worktree,
// and its first question carries the boundary; no number goes twice.
#[tokio::test]
async fn a_fork_is_a_child_session_in_its_own_worktree() {
    let (root, dir, mut a) = fork_app("fork-child");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork try the other parser");
    assert_eq!(shown(&a), "(fork 0-0)");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    alt(&mut a, 'h');
    assert_eq!(shown(&a), CHAT_KEY);
    send(&mut a, "/fork try the other parser");
    assert_eq!(shown(&a), "(fork 0-1)");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-1)")
    })
    .await;
    let forks = record(&root, "mock-forks.json");
    let args: Vec<Value> = forks
        .iter()
        .map(|f| f["mcp_servers"][0]["args"].clone())
        .collect();
    assert_eq!(
        args,
        [
            json!(["mcp", "--session", "0-0"]),
            json!(["mcp", "--session", "0-1"])
        ],
        "{forks:?}"
    );
    let prompts = record(&root, "mock-prompts.json");
    for (f, id) in forks.iter().zip(["0-0", "0-1"]) {
        let p = prompts
            .iter()
            .find(|p| p["session"] == f["id"])
            .unwrap_or_else(|| panic!("{prompts:?}"));
        assert!(
            p["text"]
                .as_str()
                .unwrap()
                .starts_with(&format!("You are now zendo session {id}")),
            "{p}"
        );
        assert_eq!(p["mode"], "default", "a fork is not read-only");
    }
    remove(&[&root, &dir]);
}

// FORK-1: the transcript of a new fork starts with the copy of the history of its thread: the
// question and the answer of the parent, then the first question of the fork (issue #83).
#[tokio::test]
async fn a_new_fork_shows_the_history_of_its_thread() {
    let (root, dir, mut a) = fork_app("fork-history");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    let items_of =
        |a: &App, key: &str| query::agent(a).threads().get(key).unwrap().items().to_vec();
    let parent = items_of(&a, CHAT_KEY);
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    let items = items_of(&a, "(fork 0-0)");
    let at = |q: &str| {
        items
            .iter()
            .position(|i| matches!(i, Item::User(u) if u == q))
            .unwrap_or_else(|| panic!("{items:?}"))
    };
    let (first, go) = (at("first"), at("go"));
    assert!(first < go, "{items:?}");
    assert!(
        items[first..go].iter().any(|i| matches!(i, Item::Agent(_))),
        "the answer of the parent shows: {items:?}"
    );
    assert_eq!(
        format!("{:?}", &items[..parent.len()]),
        format!("{parent:?}"),
        "the copy is the thread as it was"
    );
    assert_eq!(
        items_of(&a, CHAT_KEY).len(),
        parent.len(),
        "the thread does not change"
    );
    remove(&[&root, &dir]);
}

// FORK-1, FORK-6, FORK-13: `/fork` with no question opens the tab of the fork, and the tab shows the
// history of its thread at once, before the first message of the user; the agent session of the
// fork is made at once too (issue #83).
#[tokio::test]
async fn a_fork_with_no_question_shows_the_history_of_its_thread_at_once() {
    let (root, dir, mut a) = fork_app("fork-history-at-once");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    let items_of = |a: &App, key: &str| {
        let t = query::agent(a).threads().get(key);
        format!("{:?}", t.map(|t| t.items().to_vec()).unwrap_or_default())
    };
    let parent = items_of(&a, CHAT_KEY);
    send(&mut a, "/fork");
    until(&mut a, "the tab of the fork", |a| shown(a) == "(fork 0-0)").await;
    assert_eq!(
        items_of(&a, "(fork 0-0)"),
        parent,
        "the tab shows the copy before any message"
    );
    assert_eq!(items_of(&a, CHAT_KEY), parent, "the thread does not change");
    until(
        &mut a,
        "the fork of the session with no question (FORK-13)",
        |_| record(&root, "mock-forks.json").len() == 1,
    )
    .await;
    remove(&[&root, &dir]);
}

// FORK-13, FORK-1: a fork with no question is made at once, from the history that the agent holds
// then: the thread goes on before the first question of the fork, and the agent session of the
// fork holds only the history up to the fork; its first question makes no second fork.
#[tokio::test]
async fn a_fork_with_no_question_holds_the_history_of_its_moment() {
    let (root, dir, mut a) = fork_app("fork-moment");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    alt(&mut a, 'f');
    assert_eq!(shown(&a), "(fork 0-0)");
    until(&mut a, "the fork of the session at once", |_| {
        record(&root, "mock-forks.json").len() == 1
    })
    .await;
    alt(&mut a, 'h');
    ask_in(&mut a, CHAT_KEY, "second").await;
    alt(&mut a, 'l');
    assert_eq!(shown(&a), "(fork 0-0)");
    ask_in(&mut a, "(fork 0-0)", "go on").await;
    let forks = record(&root, "mock-forks.json");
    assert_eq!(forks.len(), 1, "one fork of the session: {forks:?}");
    assert_eq!(
        forks[0]["parent_prompts"],
        json!(1),
        "the fork holds the history of its moment"
    );
    let prompts = record(&root, "mock-prompts.json");
    let went = prompts.iter().any(|p| {
        p["session"] == forks[0]["id"] && p["text"].as_str().is_some_and(|t| t.ends_with("go on"))
    });
    assert!(went, "the first question went to the fork: {prompts:?}");
    remove(&[&root, &dir]);
}

/// The rows of the chat pane on the screen of `a`, 160 by 40, after a frame that tells its width.
fn panel_rows(a: &mut App) -> Vec<String> {
    let _ = draw(a, 160, 40);
    let screen = draw(a, 160, 40);
    let b = a
        .screen()
        .regions()
        .iter()
        .find(|(r, _)| *r == Region::Panel)
        .map(|(_, r)| *r)
        .expect("the chat pane is on the screen");
    screen[b.y as usize..b.bottom() as usize].to_vec()
}

// FORK-1, FORK-6, FORK-13: the action `chat.fork` opens the tab of the fork, and the chat pane draws
// the history of its thread at once, before the first message of the user; the agent session of
// the fork is made at once too (issue #83).
#[tokio::test]
async fn the_action_chat_fork_draws_the_history_of_its_thread_at_once() {
    let (root, dir, mut a) = fork_app("fork-history-drawn");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    let answer = query::agent(&a).threads()[CHAT_KEY]
        .items()
        .iter()
        .find_map(|i| match i {
            Item::Agent(s) => s.split_whitespace().find(|w| w.len() > 3).map(String::from),
            _ => None,
        })
        .expect("the parent answered");
    alt(&mut a, 'f');
    assert_eq!(shown(&a), "(fork 0-0)", "the tab of the fork shows");
    let rows = panel_rows(&mut a).join("\n");
    assert!(
        rows.contains("first"),
        "the question of the parent:\n{rows}"
    );
    assert!(
        rows.contains(&answer),
        "the answer of the parent, {answer:?}:\n{rows}"
    );
    until(
        &mut a,
        "the fork of the session with no question (FORK-13)",
        |_| record(&root, "mock-forks.json").len() == 1,
    )
    .await;
    remove(&[&root, &dir]);
}

// FORK-1, ASIDE-18: a fork that fails gives its question back; each send of it again copies the
// thread in the place of the old copy, so the history shows once.
#[tokio::test]
async fn a_failed_fork_sent_again_shows_the_history_once() {
    let name = "fork-resend";
    let root = repo(name, &[("README.txt", "x\n")]);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let dir = board_dir(name);
    let machine = core_app::Machine {
        board: Some((dir.to_path_buf(), board::repo_of(&root))),
        ..runtime::terminal::machine()
    };
    let mut cfg = config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_FAIL_FORK".into(), "1".into());
    let mut a = App::on_machine(cfg, machine).unwrap();
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    let fork = "(fork 0-0)";
    let errors = |a: &App| {
        query::agent(a).threads().get(fork).map_or(0, |t| {
            t.items()
                .iter()
                .filter(|i| matches!(i, Item::Error(_)))
                .count()
        })
    };
    send(&mut a, "/fork go");
    until(&mut a, "the first error of the fork", |a| errors(a) >= 1).await;
    a.focus_on(Focus::Claude);
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the second error of the fork", |a| errors(a) >= 2).await;
    let items = query::agent(&a)
        .threads()
        .get(fork)
        .unwrap()
        .items()
        .to_vec();
    let firsts = items
        .iter()
        .filter(|i| matches!(i, Item::User(u) if u == "first"))
        .count();
    remove(&[&root, &dir]);
    assert_eq!(firsts, 1, "the history shows once: {items:?}");
}

// FORK-10: an edit of a fork in its worktree goes at once; one outside it is a question to the user.
#[tokio::test]
async fn a_fork_asks_for_an_edit_outside_its_worktree() {
    let (root, dir, mut a) = fork_app("fork-edit");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    let fork = shown(&a);
    until(&mut a, "the answer of the fork", |a| answered(a, &fork)).await;
    let inside = root.join(".worktrees/0-0/docs/notes/2026-12-03-parser.md");
    fs::create_dir_all(inside.parent().unwrap()).unwrap();
    fs::write(&inside, "# Parser\n\n- reads tabs\n").unwrap();
    // The question names the file, as a question about the open note does: its lines go with
    // `ctrl-j`, the new line of the chat input.
    let ask_file = |a: &mut App, p: &Path| {
        a.focus_on(Focus::Claude);
        let lines = ["edit".to_string(), format!("Note file: {}", p.display())];
        for line in lines {
            typ(a, &line);
            ctrl(a, 'j');
        }
        typ(a, "Question: add a line");
        key(a, KeyCode::Enter);
    };

    let before = query::agent(&a).threads().get(&fork).unwrap().items().len();
    ask_file(&mut a, &inside);
    until(&mut a, "the next answer of the fork", |a| {
        answered(a, &fork)
            && query::agent(a)
                .threads()
                .get(&fork)
                .is_some_and(|t| t.items().len() > before + 1)
    })
    .await;
    assert_ne!(
        fs::read_to_string(&inside).unwrap(),
        "# Parser\n\n- reads tabs\n",
        "the edit in the worktree went at once"
    );
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(root.join(NOTE), "# Parser\n\n- reads tabs\n").unwrap();
    ask_file(&mut a, &root.join(NOTE));
    until(&mut a, "a question of the agent", |a| {
        query::agent(a)
            .threads()
            .get(&fork)
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    let ask = query::agent(&a)
        .threads()
        .get(&fork)
        .unwrap()
        .asking()
        .unwrap()
        .clone();
    assert!(
        ask.request >= 1 << 61 && ask.questions[0].text.contains("outside its worktree"),
        "{ask:?}"
    );
    assert_eq!(
        fs::read_to_string(root.join(NOTE)).unwrap(),
        "# Parser\n\n- reads tabs\n",
        "the edit outside waits for the user"
    );
    remove(&[&root, &dir]);
}

// FORK-5: a fork comes back after a restart, shows its messages, and goes on with its session.
#[tokio::test]
async fn forks_come_back_after_a_restart() {
    let (root, dir, mut a) = fork_app("fork-restart");
    a.switch_session(1);
    ask_in(&mut a, "(chat 2)", "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 1-0)")
    })
    .await;
    let id = query::agent(&a)
        .threads()
        .get("(fork 1-0)")
        .unwrap()
        .session()
        .map(String::from)
        .unwrap();
    drop(a);
    let mut b = app_on(&root, &dir);
    b.switch_session(1);
    assert_eq!(tabs(&b, 1), ["(fork 1-0)"]);
    alt(&mut b, 'l');
    assert_eq!(shown(&b), "(fork 1-0)");
    until(&mut b, "the replayed history", |b| {
        query::agent(b)
            .threads()
            .get("(fork 1-0)")
            .is_some_and(|t| {
                t.items()
                    .iter()
                    .any(|i| matches!(i, Item::Agent(s) if s.contains("replayed")))
            })
    })
    .await;
    ask_in(&mut b, "(fork 1-0)", "again").await;
    let prompts = record(&root, "mock-prompts.json");
    assert_eq!(
        prompts.last().unwrap()["session"],
        id.as_str(),
        "{prompts:?}"
    );
    remove(&[&root, &dir]);
}

/// The mock agent keeps the thread of each session: a fork copies the thread of its parent, and a
/// load replays the thread of the session, as Claude Code does.
const THREADS: [(&str, &str); 1] = [("ZENDO_MOCK_THREADS", "1")];

/// The questions of the thread `key`, without the context that zendo sent with them.
fn questions(a: &App, key: &str) -> Vec<String> {
    query::agent(a).threads().get(key).map_or(Vec::new(), |t| {
        t.items()
            .iter()
            .filter_map(|i| match i {
                Item::User(u) => u.rsplit("Question:").next().map(|q| q.trim().to_string()),
                _ => None,
            })
            .collect()
    })
}

/// The answers of the thread `key`.
fn answers(a: &App, key: &str) -> Vec<String> {
    query::agent(a).threads().get(key).map_or(Vec::new(), |t| {
        t.items()
            .iter()
            .filter_map(|i| match i {
                Item::Agent(s) => Some(s.clone()),
                _ => None,
            })
            .collect()
    })
}

/// The thread `key` answered its question `q`: no turn runs, and an answer comes after `q`.
fn answered_to(a: &App, key: &str, q: &str) -> bool {
    query::agent(a).threads().get(key).is_some_and(|t| {
        let items = t.items().to_vec();
        let asked = items
            .iter()
            .rposition(|i| matches!(i, Item::User(u) if u.ends_with(q)));
        t.busy().is_none()
            && asked.is_some_and(|at| items[at..].iter().any(|i| matches!(i, Item::Agent(_))))
    })
}

/// The tab `key` of agent session 0 shows, after one `alt-l` for each tab before it.
fn show_tab(a: &mut App, key: &str) {
    for _ in tabs(a, 0) {
        if shown(a) == key {
            return;
        }
        alt(a, 'l');
    }
    assert_eq!(shown(a), key, "the tab shows");
}

// FORK-1, FORK-5: after a restart each fork shows its own thread: the copy of the thread of its
// parent, then its own questions, and no message of the other fork (issue #79).
#[tokio::test]
async fn each_fork_shows_its_own_thread_after_a_restart() {
    let (root, dir, mut a) = fork_app_with("fork-restart-two", &THREADS);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork zero");
    until(&mut a, "the answer of fork 0-0", |a| {
        answered_to(a, "(fork 0-0)", "zero")
    })
    .await;
    // A fork has no forks of its own: the second fork is one of the thread of the agent session.
    alt(&mut a, 'h');
    assert_eq!(shown(&a), CHAT_KEY);
    alt(&mut a, 'f');
    until(&mut a, "the tab of fork 0-1", |a| shown(a) == "(fork 0-1)").await;
    send(&mut a, "one");
    until(&mut a, "the answer of fork 0-1", |a| {
        answered_to(a, "(fork 0-1)", "one")
    })
    .await;
    drop(a);
    let mut b = app_with(&root, &dir, &THREADS);
    b.open_panel();
    let mut restored = tabs(&b, 0);
    restored.sort();
    assert_eq!(restored, ["(fork 0-0)", "(fork 0-1)"]);
    show_tab(&mut b, "(fork 0-1)");
    until(&mut b, "the replayed thread of fork 0-1", |b| {
        answers(b, "(fork 0-1)")
            .iter()
            .any(|s| s.contains("(replayed answer to: one)"))
    })
    .await;
    alt(&mut b, 'h');
    show_tab(&mut b, "(fork 0-0)");
    until(&mut b, "the replayed thread of fork 0-0", |b| {
        answers(b, "(fork 0-0)")
            .iter()
            .any(|s| s.contains("(replayed answer to: zero)"))
    })
    .await;
    let (one, zero) = (questions(&b, "(fork 0-1)"), questions(&b, "(fork 0-0)"));
    let (one_said, zero_said) = (answers(&b, "(fork 0-1)"), answers(&b, "(fork 0-0)"));
    remove(&[&root, &dir]);
    assert_eq!(one, ["first", "one"], "{one_said:?}");
    assert_eq!(zero, ["first", "zero"], "{zero_said:?}");
    assert!(
        !one_said.iter().any(|s| s.contains("zero")),
        "no answer of fork 0-0 in fork 0-1: {one_said:?}"
    );
    assert!(
        !zero_said.iter().any(|s| s.contains("one)")),
        "no answer of fork 0-1 in fork 0-0: {zero_said:?}"
    );
}

// FORK-2, FORK-16: the parent hears of the start and the end of a fork with its next question, and
// no turn starts for it.
#[tokio::test]
async fn the_parent_hears_of_its_fork() {
    let (root, dir, mut a) = fork_app("fork-tell");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork try the lexer");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    alt(&mut a, 'h');
    let turns = record(&root, "mock-prompts.json").len();
    let lines = |a: &App| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .unwrap()
            .items()
            .iter()
            .filter(|i| matches!(i, Item::Info(t) if t.contains("fork 0-0")))
            .count()
    };
    assert_eq!(lines(&a), 0, "no turn and no line yet");
    ask_in(&mut a, CHAT_KEY, "what next").await;
    let prompts = record(&root, "mock-prompts.json");
    assert_eq!(
        prompts.len(),
        turns + 1,
        "the notice started no turn of its own"
    );
    let text = prompts.last().unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        text.contains("from zendo · fork 0-0: started with the question: try the lexer")
            && text.contains(".worktrees/0-0"),
        "{text}"
    );
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .unwrap()
            .items()
            .iter()
            .any(|i| matches!(i, Item::Info(t) if t.starts_with("from zendo · fork 0-0")))
    );
    alt(&mut a, 'l');
    alt(&mut a, 'k');
    assert!(tabs(&a, 0).is_empty());
    ask_in(&mut a, CHAT_KEY, "and now").await;
    let text = record(&root, "mock-prompts.json").last().unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(text.contains("fork 0-0: closed"), "{text}");
    remove(&[&root, &dir]);
}

// FORK-4, FORK-18: a fork and its parent talk on the board: a question of the fork reaches the
// thread of the parent with its label, and the answer goes back to the fork.
#[tokio::test]
async fn a_fork_and_its_parent_talk_on_the_board() {
    let (root, dir, mut a) = fork_app("fork-talk");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    let fork = server(&a, ids::fork(0, 0));
    tools::call(
        &fork,
        "ask",
        &json!({ "to": "session:0", "text": "which parser?" }),
    )
    .unwrap()
    .unwrap();
    until(&mut a, "the message of the fork in the chat", |a| query::agent(a).threads().get(CHAT_KEY).is_some_and(|t| t.items().iter().any(|i| matches!(i, Item::User(u) if u.starts_with("from 0-0") && u.contains("which parser?"))))).await;
    let parent = server(&a, 0);
    tools::call(
        &parent,
        "ask",
        &json!({ "to": "session:0-0", "text": "the new one" }),
    )
    .unwrap()
    .unwrap();
    until(&mut a, "the message of the chat in the fork", |a| query::agent(a).threads().get("(fork 0-0)").is_some_and(|t| t.items().iter().any(|i| matches!(i, Item::User(u) if u.starts_with("from 0 ·") && u.contains("the new one"))))).await;
    remove(&[&root, &dir]);
}

/// Run git in `dir`; the test fails when git fails.
fn git(dir: &Path, args: &[&str]) {
    let out = process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A real git repository with one committed file.
fn git_repo(name: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("zendo-test-forks-git-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    fs::write(root.join("README.txt"), "x\n").unwrap();
    fs::write(root.join(".gitignore"), ".zendo/\n.worktrees/\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "first"]);
    root
}

// HISTORY-12: a new thread asks first while the checkout of the session has changes that are not
// committed; the second press starts it.
#[tokio::test]
async fn a_new_thread_asks_while_the_checkout_has_changes() {
    let root = git_repo("new-thread");
    let mut a = app(&root);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    fs::write(root.join("README.txt"), "changed\n").unwrap();
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert!(flash(&a).contains("not committed"), "{}", flash(&a));
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.session().is_some()),
        "the thread stays"
    );
    ctrl(&mut a, 'n');
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_none_or(|t| t.session().is_none()),
        "the second press starts a new thread"
    );
    remove(&[&root]);
}

// FORK-19, FORK-8: closing a fork whose worktree has changes that are not committed asks first;
// the second press closes it, and the worktree stays.
#[tokio::test]
async fn closing_a_fork_with_changes_asks_first() {
    let root = git_repo("close-fork");
    let mut a = app(&root);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/0-0", "-b", "fork-0-0"],
    );
    fs::write(root.join(".worktrees/0-0/README.txt"), "changed\n").unwrap();
    alt(&mut a, 'k');
    assert!(
        flash(&a).contains("`.worktrees/0-0` has changes that are not committed"),
        "{}",
        flash(&a)
    );
    assert_eq!(tabs(&a, 0).len(), 1, "the fork stays");
    alt(&mut a, 'k');
    assert!(tabs(&a, 0).is_empty());
    assert!(
        root.join(".worktrees/0-0/README.txt").exists(),
        "the worktree stays"
    );
    remove(&[&root]);
}

// FORK-21, FORK-8: a new thread of the parent closes its forks; they do not come back after a
// restart.
#[tokio::test]
async fn a_new_thread_closes_the_forks() {
    let (root, dir, mut a) = fork_app("fork-new-thread");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    alt(&mut a, 'h');
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert!(tabs(&a, 0).is_empty(), "{:?}", tabs(&a, 0));
    drop(a);
    let b = app_on(&root, &dir);
    assert!(
        tabs(&b, 0).is_empty(),
        "the fork does not come back: {:?}",
        tabs(&b, 0)
    );
    remove(&[&root, &dir]);
}

// FORK-21, HISTORY-10: `/new` that waits for the end of the turn of the parent closes the forks
// when the user sends it, after the check, not later without one.
#[tokio::test]
async fn a_queued_new_thread_closes_the_forks_at_once() {
    let (root, dir, mut a) = answered_fork("fork-queued-new").await;
    alt(&mut a, 'h');
    send(&mut a, "second");
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_some()),
        "the turn runs"
    );
    send(&mut a, "/new");
    assert!(tabs(&a, 0).is_empty(), "{:?}", tabs(&a, 0));
    until(&mut a, "the end of each turn and queue", |a| {
        query::agent(a)
            .threads()
            .values()
            .all(|t| t.busy().is_none() && t.queue().is_empty())
    })
    .await;
    assert!(tabs(&a, 0).is_empty());
    remove(&[&root, &dir]);
}

// FORK-21, FORK-19, HISTORY-12: `/new` in the parent asks first while the worktree of a fork has
// changes that are not committed; the second press closes the fork and starts the new thread.
#[tokio::test]
async fn a_new_thread_asks_while_a_fork_has_changes() {
    let root = git_repo("new-thread-fork");
    let mut a = app(&root);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/0-0", "-b", "fork-0-0"],
    );
    fs::write(root.join(".worktrees/0-0/README.txt"), "changed\n").unwrap();
    alt(&mut a, 'h');
    send(&mut a, "/new");
    assert!(
        flash(&a).contains("`.worktrees/0-0` has changes that are not committed"),
        "{}",
        flash(&a)
    );
    assert_eq!(tabs(&a, 0).len(), 1, "the fork stays");
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.session().is_some()),
        "the thread stays"
    );
    key(&mut a, KeyCode::Enter);
    assert!(tabs(&a, 0).is_empty(), "the second press closes the fork");
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_none_or(|t| t.session().is_none()),
        "and starts a new thread"
    );
    assert!(
        root.join(".worktrees/0-0/README.txt").exists(),
        "the worktree stays"
    );
    remove(&[&root]);
}

/// The MCP config that the terminal of slot `n` got.
fn cli_mcp(root: &Path, n: usize) -> Value {
    serde_json::from_str(
        &fs::read_to_string(root.join(format!(".zendo/sessions/{}.mcp.json", n + 1))).unwrap(),
    )
    .unwrap()
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what`.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until(a, what, done);
}

/// The slot of the terminal that shows on the full screen.
fn view(a: &App) -> Option<usize> {
    query::agent(a).full_screen()
}

/// A fork of session 0 that answered once, in an app with the mock command line.
async fn answered_fork(name: &str) -> (PathBuf, PathBuf, App) {
    let (root, dir, mut a) = fork_app(name);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    (root, dir, a)
}

// FORK-20, SESSIONS-4: `ctrl-o` in a fork continues it in Claude Code in a terminal of its own, with
// the MCP server of the fork; a question of the chat of the fork goes there while it runs.
#[tokio::test(flavor = "multi_thread")]
async fn a_fork_goes_on_in_its_own_terminal() {
    let (root, dir, mut a) = answered_fork("fork-cli").await;
    let id = query::agent(&a)
        .threads()
        .get("(fork 0-0)")
        .unwrap()
        .session()
        .map(String::from)
        .unwrap();
    ctrl(&mut a, 'o');
    let n = view(&a).expect("the terminal of the fork shows");
    assert!(n >= SESSIONS + TERMINALS, "a slot of its own: {n}");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    assert!(
        a.terminal_printed(n).contains(&format!("--resume {id}")),
        "{}",
        a.terminal_printed(n)
    );
    assert_eq!(
        cli_mcp(&root, n)["mcpServers"]["zendo"]["args"],
        json!(["mcp", "--session", "0-0"])
    );
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    assert_eq!(shown(&a), "(fork 0-0)");
    send(&mut a, "hello");
    wait(&mut a, "the question in the session", |a| {
        a.terminal_printed(n).contains("got: hello")
    });
    a.stop_all();
    remove(&[&root, &dir]);
}

// SESSIONS-21: Claude Code of agent session 0 gets the MCP server of zendo session 0, as its chat
// does.
#[tokio::test(flavor = "multi_thread")]
async fn claude_code_gets_the_server_of_its_own_session() {
    let (root, dir, mut a) = fork_app("cli-session-0");
    a.agent_msg(core_agent::Msg::thread_session(
        CHAT_KEY.into(),
        "s1".into(),
        false,
    ));
    a.open_panel();
    ctrl(&mut a, 'o');
    assert_eq!(view(&a), Some(0));
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("--resume")
    });
    assert_eq!(
        cli_mcp(&root, 0)["mcpServers"]["zendo"]["args"],
        json!(["mcp", "--session", "0"])
    );
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-7: a session that used every number of a fork gets no fork, and the user hears why.
#[tokio::test]
async fn no_fork_when_no_number_is_left() {
    let root = repo("fork-numbers", &[("README.txt", "x\n")]);
    let dir = board_dir("fork-numbers");
    let key = format!("{}/0", config(&root).threads_key());
    saved(&root, |s| {
        s.fork_numbers.insert(key, 99);
    });
    fs::create_dir_all(root.join(".worktrees/0-99")).unwrap();
    let mut a = app_on(&root, &dir);
    a.open_panel();
    send(&mut a, "/fork go");
    assert!(tabs(&a, 0).is_empty());
    assert!(flash(&a).contains("no number is left"), "{}", flash(&a));
    remove(&[&root, &dir]);
}

// FORK-8, FORK-20: a fork that runs in its terminal does not close; the user ends it there first.
#[tokio::test(flavor = "multi_thread")]
async fn a_fork_in_its_terminal_does_not_close() {
    let (root, dir, mut a) = answered_fork("fork-cli-close").await;
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    alt(&mut a, 'k');
    assert_eq!(tabs(&a, 0).len(), 1);
    assert!(flash(&a).contains("end it there first"), "{}", flash(&a));
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-21, FORK-20: a new thread of the parent does not start while its fork runs in its terminal,
// as the fork does not close then.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_thread_waits_for_a_fork_in_its_terminal() {
    let (root, dir, mut a) = answered_fork("fork-cli-new-thread").await;
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    alt(&mut a, 'h');
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert_eq!(tabs(&a, 0).len(), 1, "the fork stays");
    assert!(
        flash(&a).contains("fork 0-0 runs in its terminal"),
        "{}",
        flash(&a)
    );
    assert!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.session().is_some()),
        "the thread stays"
    );
    a.stop_all();
    remove(&[&root, &dir]);
}

/// Agent session 0 of `a` goes on in Claude Code in its terminal, and the chat shows again.
fn parent_in_claude_code(a: &mut App) -> usize {
    alt(a, 'h');
    ctrl(a, 'o');
    let n = view(a).unwrap();
    wait(a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    n
}

// FORK-21, HISTORY-11, SESSIONS-4: `/new` and `chat.new_thread` while the thread of the parent runs
// in Claude Code do not go, start no new thread and close no fork.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_thread_that_does_not_go_keeps_the_forks() {
    let (root, dir, mut a) = answered_fork("fork-new-in-cli").await;
    parent_in_claude_code(&mut a);
    let id = query::agent(&a)
        .threads()
        .get(CHAT_KEY)
        .and_then(|t| t.session().map(String::from));
    send(&mut a, "/new");
    assert_eq!(tabs(&a, 0), ["(fork 0-0)"], "the fork stays");
    assert_eq!(common::input::text(&a), "/new", "`/new` stays in the input");
    key(&mut a, KeyCode::Esc);
    a.focus_on(Focus::Claude);
    let open_in = |a: &App| {
        query::agent(a).threads().get(CHAT_KEY).map_or(0, |t| {
            t.items()
                .iter()
                .filter(|i| matches!(i, Item::Info(t) if t.contains("open in")))
                .count()
        })
    };
    let before = open_in(&a);
    ctrl(&mut a, 'n');
    assert_eq!(
        open_in(&a),
        before + 1,
        "the chat says that the session is open in Claude Code"
    );
    assert_eq!(tabs(&a, 0), ["(fork 0-0)"], "the fork stays");
    assert_eq!(
        query::agent(&a)
            .threads()
            .get(CHAT_KEY)
            .and_then(|t| t.session().map(String::from)),
        id,
        "the thread stays"
    );
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-22, ASIDE-24: `/clear` typed in Claude Code closes the forks of its thread when its hook
// tells zendo, with no question.
#[tokio::test(flavor = "multi_thread")]
async fn a_clear_in_claude_code_closes_the_forks() {
    let (root, dir, mut a) = answered_fork("fork-clear-in-cli").await;
    alt(&mut a, 'h');
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    // ctrl-l: the mock command line reports the start of a session after `/clear`.
    a.on_key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL));
    wait(&mut a, "the forks close", |a| tabs(a, 0).is_empty());
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-22, ASIDE-24: `/clear` typed in Claude Code closes the side chats of its thread too, and a
// fork whose worktree has changes that are not committed, without a question: zendo learns of it
// only after Claude Code cleared the conversation.
#[tokio::test(flavor = "multi_thread")]
async fn a_clear_in_claude_code_closes_side_chats_and_changed_forks() {
    let root = git_repo("clear-cli-side");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let dir = board_dir("clear-cli-side");
    let mut a = app_on(&root, &dir);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    alt(&mut a, 'h');
    send(&mut a, "/side what now");
    until(&mut a, "two tabs", |a| tabs(a, 0).len() == 2).await;
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/0-0", "-b", "fork-0-0"],
    );
    fs::write(root.join(".worktrees/0-0/README.txt"), "changed\n").unwrap();
    while shown(&a) != CHAT_KEY {
        alt(&mut a, 'h');
    }
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    assert_eq!(n, 0, "the terminal of the thread");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    a.on_key(KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL));
    wait(&mut a, "the forks close", |a| tabs(a, 0).is_empty());
    assert!(
        root.join(".worktrees/0-0/README.txt").exists(),
        "the worktree stays"
    );
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-23, FORK-19: `/clear` in the chat of a thread that runs in Claude Code asks first while the
// worktree of a fork has changes; the second press closes the fork and sends `/clear` there.
#[tokio::test(flavor = "multi_thread")]
async fn a_clear_for_claude_code_asks_while_a_fork_has_changes() {
    let root = git_repo("clear-cli-fork");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let dir = board_dir("clear-cli-fork");
    let mut a = app_on(&root, &dir);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/0-0", "-b", "fork-0-0"],
    );
    fs::write(root.join(".worktrees/0-0/README.txt"), "changed\n").unwrap();
    let n = parent_in_claude_code(&mut a);
    send(&mut a, "/clear");
    assert!(
        flash(&a).contains("`.worktrees/0-0` has changes that are not committed"),
        "{}",
        flash(&a)
    );
    assert_eq!(tabs(&a, 0).len(), 1, "the fork stays");
    assert_eq!(
        common::input::text(&a),
        "/clear",
        "the first press sends nothing"
    );
    key(&mut a, KeyCode::Enter);
    assert!(tabs(&a, 0).is_empty(), "the second press closes the fork");
    wait(&mut a, "the /clear in the session", |a| {
        a.terminal_printed(n).contains("got: /clear")
    });
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-23, FORK-20: `/clear` in the tab of a fork that runs in its terminal goes to its Claude Code;
// it is no new thread of the parent.
#[tokio::test(flavor = "multi_thread")]
async fn a_clear_in_a_fork_goes_to_its_terminal() {
    let (root, dir, mut a) = answered_fork("fork-clear-own-cli").await;
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    send(&mut a, "/clear");
    wait(&mut a, "the /clear in the session", |a| {
        a.terminal_printed(n).contains("got: /clear")
    });
    assert_eq!(tabs(&a, 0), ["(fork 0-0)"], "the tabs of the parent stay");
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-23, FORK-21: `/clear` for Claude Code with clean checkouts closes the forks at once and goes
// to Claude Code.
#[tokio::test(flavor = "multi_thread")]
async fn a_clear_for_claude_code_closes_the_forks() {
    let (root, dir, mut a) = answered_fork("fork-clear-clean").await;
    let n = parent_in_claude_code(&mut a);
    send(&mut a, "/clear");
    assert!(tabs(&a, 0).is_empty(), "{:?}", tabs(&a, 0));
    wait(&mut a, "the /clear in the session", |a| {
        a.terminal_printed(n).contains("got: /clear")
    });
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-18, FORK-20, BOARD-2: a fork that runs in its terminal gets the messages of the board there,
// not in its chat through the agent.
#[tokio::test(flavor = "multi_thread")]
async fn a_fork_in_its_terminal_gets_the_board_there() {
    let (root, dir, mut a) = answered_fork("fork-cli-board").await;
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(n).contains("--resume")
    });
    let prompts = record(&root, "mock-prompts.json").len();
    // A task: the mock command line ends at the letter q, which a question has in its tag.
    tools::call(
        &server(&a, 0),
        "assign",
        &json!({ "to": "session:0-0", "text": "rebase it" }),
    )
    .unwrap()
    .unwrap();
    wait(&mut a, "the text in the session", |a| {
        a.terminal_printed(n).contains("rebase it")
    });
    assert_eq!(
        record(&root, "mock-prompts.json").len(),
        prompts,
        "nothing went to the fork through the agent"
    );
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-20, HANDOFF-1: `ctrl-o` on a fork that answers waits for the end of its turn, then starts
// its terminal.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_o_on_a_busy_fork_waits_for_its_turn() {
    let (root, dir, mut a) = answered_fork("fork-cli-hold").await;
    send(&mut a, "slow");
    assert!(
        query::agent(&a)
            .threads()
            .get("(fork 0-0)")
            .is_some_and(|t| t.busy().is_some())
    );
    ctrl(&mut a, 'o');
    assert!(
        query::agent(&a).hold().is_some() && view(&a).is_none(),
        "the view waits for the turn of the fork"
    );
    until(&mut a, "the session view", |a| view(a).is_some()).await;
    let n = view(&a).unwrap();
    assert!(n >= SESSIONS + TERMINALS, "{n}");
    a.stop_all();
    remove(&[&root, &dir]);
}

// FORK-13, seam 6: a fork made while its parent answers goes at once: the fork sends its question,
// and its agent answers it while the turn of the parent still runs.
#[tokio::test]
async fn a_fork_during_a_turn_of_its_parent_answers_at_once() {
    let name = "fork-at-once";
    let root = repo(name, &[("README.txt", "x\n")]);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    let (dir, slow) = (board_dir(name), root.join(".zendo").join("slow-ends"));
    let slow_ends = slow.display().to_string();
    let mut a = app_with(&root, &dir, &[("ZENDO_MOCK_SLOW_UNTIL", &slow_ends)]);
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "slow");
    send(&mut a, "/fork go on");
    assert_eq!(shown(&a), "(fork 0-0)");
    let waits = |a: &App| {
        query::agent(a)
            .threads()
            .get("(fork 0-0)")
            .is_some_and(|t| {
                t.items()
                    .iter()
                    .any(|i| matches!(i, Item::Info(s) if s.contains("waits")))
            })
    };
    assert!(
        !waits(&a),
        "the fork does not wait for the turn of its parent"
    );
    until(
        &mut a,
        "the answer of the fork while its parent answers",
        |a| answered(a, "(fork 0-0)"),
    )
    .await;
    let busy = |a: &App| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_some())
    };
    assert!(busy(&a), "the turn of the parent still runs");
    fs::write(&slow, "").unwrap();
    until(&mut a, "the end of the turn of the parent", |a| {
        answered(a, CHAT_KEY)
    })
    .await;
    remove(&[&root, &dir]);
}

// FORK-13, ASIDE-24: a fork whose first question waits for its fork does not stay busy when the
// agent stops, also while its parent answers; the question goes back into its input.
#[tokio::test]
async fn a_fork_in_the_making_gives_back_its_question_when_the_agent_stops() {
    let (root, dir, mut a) = fork_app("fork-wait");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "slow");
    send(&mut a, "/fork go on");
    assert_eq!(shown(&a), "(fork 0-0)");
    a.on_agent(zendo_agent::Event::Exited {
        text: "agent stopped".into(),
    });
    assert!(
        query::agent(&a)
            .threads()
            .get("(fork 0-0)")
            .is_some_and(|t| t.busy().is_none())
    );
    assert_eq!(common::input::text(&a), "go on");
    remove(&[&root, &dir]);
}

/// Session 0 sends `q` from its chat; the commands of the send wait, as while the runtime works on
/// them, until the user went to session 2, whose thread has the session `s2`.
fn send_then_switch(a: &mut App, q: &str) -> Vec<core_app::Cmd> {
    a.agent_msg(core_agent::Msg::thread_session(
        session_key(2),
        "s2".into(),
        false,
    ));
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(a, q);
    let at = a.now();
    let cmds = a.commands_of(
        core_app::Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        at,
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, core_app::Cmd::Agent(core_agent::Cmd::Forks(_)))),
        "the runtime is asked first: {cmds:?}"
    );
    a.switch_session(2);
    cmds
}

/// The thread of session 2 kept its session, and got no question.
fn session_2_untouched(a: &App) {
    let t = query::agent(a)
        .threads()
        .get(&session_key(2))
        .expect("the thread of session 2");
    assert_eq!(t.session(), Some("s2"), "the thread of session 2 stays");
    assert!(
        !t.items().iter().any(|i| matches!(i, Item::User(_))),
        "no question went to session 2"
    );
}

/// The input of agent session `n`.
fn input_of(a: &App, n: usize) -> String {
    query::agent(a).input_text(n)
}

// HISTORY-12: the answer of the check of the checkout of session 0 comes after the user went to
// session 2: `/new` starts no thread there, and the text goes back into the input of session 0.
#[tokio::test]
async fn a_new_thread_answered_after_a_switch_stays_in_its_session() {
    let root = git_repo("new-after-switch");
    let mut a = app(&root);
    let cmds = send_then_switch(&mut a, "/new x");
    a.perform_now(cmds);
    session_2_untouched(&a);
    assert_eq!(input_of(&a, 0), "/new x");
    assert!(flash(&a).contains("do it again"), "{}", flash(&a));
    remove(&[&root]);
}

// FORK-7, FORK-6: the number of a fork of session 0 comes after the user went to session 2: no
// fork opens, the question goes nowhere else, and no number is used.
#[tokio::test]
async fn a_fork_answered_after_a_switch_stays_in_its_session() {
    let (root, dir, mut a) = fork_app("fork-after-switch");
    let cmds = send_then_switch(&mut a, "/fork go");
    a.perform_now(cmds);
    session_2_untouched(&a);
    assert!(tabs(&a, 0).is_empty() && tabs(&a, 2).is_empty());
    assert_eq!(input_of(&a, 0), "/fork go");
    assert!(
        query::state(&a).fork_numbers.is_empty(),
        "{:?}",
        query::state(&a).fork_numbers
    );
    remove(&[&root, &dir]);
}

// FORK-1, FORK-18: a message of the board to a fork that has no question yet forks the thread of
// its parent first: the fork keeps the history of the thread.
#[tokio::test]
async fn a_board_message_to_an_empty_fork_forks_the_thread() {
    let (root, dir, mut a) = fork_app("fork-board-empty");
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    let parent = query::agent(&a)
        .threads()
        .get(CHAT_KEY)
        .unwrap()
        .session()
        .map(String::from)
        .unwrap();
    alt(&mut a, 'f');
    assert_eq!(shown(&a), "(fork 0-0)");
    tools::call(
        &server(&a, 0),
        "assign",
        &json!({ "to": "session:0-0", "text": "rebase it" }),
    )
    .unwrap()
    .unwrap();
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    let forks = record(&root, "mock-forks.json");
    assert_eq!(forks.len(), 1, "{forks:?}");
    assert_eq!(
        forks[0]["parent"],
        parent.as_str(),
        "the fork copies the thread: {forks:?}"
    );
    let prompts = record(&root, "mock-prompts.json");
    let to_fork = prompts
        .iter()
        .find(|p| p["text"].as_str().is_some_and(|t| t.contains("rebase it")))
        .unwrap_or_else(|| panic!("{prompts:?}"));
    assert_eq!(to_fork["session"], forks[0]["id"], "{prompts:?}");
    remove(&[&root, &dir]);
}

// HISTORY-12: the second press confirms the new thread of its own session only: after the first
// press in session 0, a press in session 2, whose worktree has changes too, asks again.
#[tokio::test]
async fn a_second_press_in_another_session_asks_again() {
    let root = git_repo("press-other-session");
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/2", "-b", "session-2"],
    );
    fs::write(root.join("README.txt"), "changed\n").unwrap();
    fs::write(root.join(".worktrees/2/README.txt"), "changed\n").unwrap();
    let mut a = app(&root);
    a.agent_msg(core_agent::Msg::thread_session(
        session_key(2),
        "s2".into(),
        false,
    ));
    a.open_panel();
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert!(
        flash(&a).contains("the main checkout has changes"),
        "{}",
        flash(&a)
    );
    a.switch_session(2);
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'n');
    assert!(
        flash(&a).contains("`.worktrees/2` has changes"),
        "{}",
        flash(&a)
    );
    session_2_untouched(&a);
    remove(&[&root]);
}

/// The app of `fork_app` with the mock command line as Codex, whose config trusts the hooks of
/// zendo, and a fork of session 0 that answered once.
async fn codex_fork(name: &str) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &[("README.txt", "x\n")]);
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::create_dir_all(root.join("locks")).unwrap();
    let home = root.join("codex-home");
    codex_trust::record(&root.join("locks"), &home.join("config.toml")).unwrap();
    let dir = board_dir(name);
    let codex = session::Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["resume".into()],
        claude: false,
        codex: Some(false),
    };
    let machine = core_app::Machine {
        board: Some((dir.clone(), board::repo_of(&root))),
        codex: Some(home),
        ..runtime::terminal::machine()
    };
    let mut cfg = core_app::Config {
        programs: core_app::Programs {
            handoff: Some(codex),
            ..Default::default()
        },
        ..config(&root)
    };
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_RECORD_PROMPTS".into(), "1".into());
    let mut a = App::on_machine(cfg, machine).unwrap();
    a.open_panel();
    ask_in(&mut a, CHAT_KEY, "first").await;
    send(&mut a, "/fork go");
    until(&mut a, "the answer of the fork", |a| {
        answered(a, "(fork 0-0)")
    })
    .await;
    (root, dir, a)
}

// FORK-22, CODEXCLI-5: in Codex, the resume of its thread closes no fork, and `/new`, which its
// hook tells as a new conversation, closes the forks of the thread.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_conversation_in_codex_closes_the_forks() {
    let (root, dir, mut a) = codex_fork("fork-codex-new").await;
    alt(&mut a, 'h');
    ctrl(&mut a, 'o');
    let n = view(&a).unwrap();
    wait(&mut a, "the hooks of Codex in the arguments", |a| {
        a.terminal_printed(n).contains("hooks.SessionStart=")
    });
    // The hook of the resume ran before the first tick of the mock: zendo took its message.
    wait(&mut a, "the first tick of the session", |a| {
        a.terminal_printed(n)
            .lines()
            .any(|line| line.trim_end() == "tick 1")
    });
    looked_again(&mut a, &root, n);
    assert_eq!(
        tabs(&a, 0),
        ["(fork 0-0)"],
        "the resume is no new conversation"
    );
    // ctrl-n: the mock command line reports the start of a session of `/new` of Codex.
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
    wait(&mut a, "the forks close", |a| tabs(a, 0).is_empty());
    a.stop_all();
    remove(&[&root, &dir]);
}
