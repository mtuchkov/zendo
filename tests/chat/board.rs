//! The message board between zendo sessions (docs/zendo/board.md, board-posts.md, board-leases.md,
//! board-watch.md): the MCP server of one session writes, the zendo app delivers to another.
use crate::common;
use crate::common::session_key;
use common::waits::WITHIN;
use common::{ctrl, key, rekey, repo, typ};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};
use tokio::time;
use zendo::board::Journal;
use zendo::board::tools::{Ctx, call};
use zendo::core::app::query;
use zendo::core::app::{Focus, Item, new};
use zendo::core::docs;
use zendo::core::shared::board::BoardNews;
use zendo::core::shared::board::Cmd as BoardCmd;
use zendo::core::shared::board::{self as shared_board, FUSE, How};
use zendo::core::shared::session;
use zendo::core::{agent, app};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;
use zendo::text::session_ids as ids;
use zendo::{board as zendo_board, runtime};
use zendo_test_support::test_folder;

/// The folder of the board of a test: an interrupted earlier run leaves nothing behind.
fn board_dir(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-board-it-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    d
}

/// An app on the repository `name` with the board in `dir`.
fn app_on(root: &Path, dir: &Path) -> App {
    app_on_with(root, dir, app::Programs::default())
}

/// The app of `app_on`, with the programs of the terminals of the test.
fn app_on_with(root: &Path, dir: &Path, programs: app::Programs) -> App {
    app_of(
        app::Config {
            programs,
            ..common::config(root)
        },
        dir,
    )
}

/// The app of the config `cfg` with the board in `dir`.
fn app_of(cfg: app::Config, dir: &Path) -> App {
    // The machine of the test has its own board folder, which the start opens.
    let machine = app::Machine {
        board: Some((dir.to_path_buf(), zendo_board::repo_of(&cfg.root))),
        ..runtime::terminal::machine()
    };
    App::on_machine(cfg, machine).unwrap()
}

/// What the source of the board of `a` watches: its folder and its repository (ADR 0021).
fn watch(a: &App) -> shared_board::BoardWatch {
    let Some(agent::Sub::Board(watch)) = query::agent(a).board_sub(Vec::new()) else {
        panic!("the app has a board")
    };
    watch
}

/// The MCP server of session `s` of the repository of `a`. It waits for the choice of the user
/// longer than a test drives the app, so that a slow machine does not end the wait first.
fn server(a: &App, s: usize) -> Ctx {
    Ctx {
        journal: Journal::at(watch(a).dir),
        repo: watch(a).repo,
        session: s,
        exe: "zendo".into(),
        choose_for: Duration::from_secs(60),
    }
}

fn tool(c: &Ctx, name: &str, args: Value) -> Value {
    call(c, name, &args).unwrap().unwrap()
}

/// The questions in the thread of session `n` that came from the board.
fn from_board(a: &App, n: usize) -> Vec<String> {
    query::agent(a)
        .threads()
        .get(&session_key(n))
        .map_or(Vec::new(), |t| {
            t.items()
                .iter()
                .filter_map(|i| {
                    if let Item::User(u) = i {
                        Some(u.clone())
                    } else {
                        None
                    }
                })
                .filter(|u| u.starts_with("from "))
                .collect()
        })
}

/// The text of the question that the user asks with `question` in the chat of agent session `n`,
/// as the agent got it: the posts that the question carries, which the board marks as seen
/// (BOARD-17). It waits for the end of the turn, so that the next question goes at once.
async fn next_question_posts(a: &mut App, n: usize, question: &str) -> String {
    a.switch_session(n);
    a.focus_on(Focus::Claude);
    typ(a, question);
    key(a, KeyCode::Enter);
    let root = query::cfg(a).root.clone();
    let line = format!("Question: {question}");
    let sent = || asked(&root).into_iter().find(|text| text.ends_with(&line));
    let ended = |x: &[&mut App]| {
        query::agent(x[0])
            .threads()
            .get(&session_key(n))
            .is_some_and(|t| t.busy().is_none())
    };
    drive(
        &mut [a],
        "the question in the agent log, and its end",
        |x| sent().is_some() && ended(x),
    )
    .await;
    sent().unwrap_or_default()
}

/// The texts of the questions that zendo sent to the agent, from the agent log.
fn asked(root: &Path) -> Vec<String> {
    let log = fs::read_to_string(root.join(".zendo/agent.log")).unwrap_or_default();
    let sent = log
        .lines()
        .filter_map(|l| l.split_once(" Stdin "))
        .filter_map(|(_, json)| serde_json::from_str::<Value>(json).ok());
    sent.filter(|m| m["method"] == "session/prompt")
        .map(|m| {
            let blocks = m["params"]["prompt"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let text: Vec<&str> = blocks.iter().filter_map(|b| b["text"].as_str()).collect();
            text.join("\n")
        })
        .collect()
}

/// Tick the apps and feed their agent events until `done` holds, at most `WITHIN`; the failure
/// names `what`.
async fn drive(apps: &mut [&mut App], what: &str, done: impl Fn(&[&mut App]) -> bool) {
    drive_telling(apps, what, done, |_| String::new()).await;
}

/// `drive`, whose failure also tells what `tell` saw of the apps.
async fn drive_telling(
    apps: &mut [&mut App],
    what: &str,
    done: impl Fn(&[&mut App]) -> bool,
    tell: impl Fn(&[&mut App]) -> String,
) {
    let end = Instant::now() + WITHIN;
    while !done(apps) {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: {what}; {}",
            tell(apps)
        );
        for a in apps.iter_mut() {
            a.tick();
            a.next_message(Duration::from_millis(20)).await;
        }
    }
}

/// `n` rounds of a tick of each app, with the messages that came: each tick looks at the board, so
/// a test that asserts that something did not happen counts the looks.
fn steps(apps: &mut [&mut App], n: usize) {
    for _ in 0..n {
        for a in apps.iter_mut() {
            a.tick();
            a.take_messages();
        }
    }
}

// BOARD-1, BOARD-2, BOARD-11: a task to the inbox of session 2 goes to its thread as one question
// with the label of the sender, once, also with two zendo processes on the repository; the turn
// that took it lands it (BOARD-9).
#[tokio::test]
async fn a_task_reaches_the_inbox_once() {
    let root = repo("board-inbox", &[("README.txt", "x\n")]);
    let dir = board_dir("inbox");
    let (mut a, mut b) = (app_on(&root, &dir), app_on(&root, &dir));
    tool(
        &server(&a, 3),
        "assign",
        json!({ "to": "session:2", "text": "rebase feat/oci onto main" }),
    );
    let busy = |a: &App| {
        query::agent(a)
            .threads()
            .get(&session_key(2))
            .is_some_and(|t| t.busy().is_some())
    };
    drive_telling(
        &mut [&mut a, &mut b],
        "the task in one thread, and its turn ended",
        |x| {
            x.iter().map(|a| from_board(a, 2).len()).sum::<usize>() == 1
                && x.iter().all(|a| !busy(a))
        },
        // A failure tells whether the task went to both apps or a turn did not end.
        |x| {
            let seen: Vec<(usize, bool)> = x
                .iter()
                .map(|a| (from_board(a, 2).len(), busy(a)))
                .collect();
            format!("tasks and busy turns of each app: {seen:?}")
        },
    )
    .await;
    let got: Vec<String> = [&a, &b].iter().flat_map(|a| from_board(a, 2)).collect();
    assert_eq!(got, ["from 3 · task: rebase feat/oci onto main"]);
    // A post of another repository after the task: an app that read the journal to the post took
    // the task in the same step or before, and a claim of its own is in the journal by then.
    let mut other = server(&a, 4);
    other.repo = "/another/repo".into();
    tool(
        &other,
        "post",
        json!({ "resource": "port:5221", "text": "a mark after the task" }),
    );
    drive(
        &mut [&mut a, &mut b],
        "both apps read the journal to the post",
        |x| x.iter().all(|a| query::agent(a).board_posts().len() == 1),
    )
    .await;
    drive(&mut [&mut a, &mut b], "the claim landed", |x| {
        query::agent(x[0]).board_taken(2).is_empty()
    })
    .await;
    assert_eq!(
        [&a, &b]
            .iter()
            .map(|a| from_board(a, 2).len())
            .sum::<usize>(),
        1,
        "never twice"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-3: a question to `all` goes only to the sessions whose agent runs.
#[tokio::test]
async fn all_skips_sessions_without_an_agent() {
    let root = repo("board-all", &[("README.txt", "x\n")]);
    let dir = board_dir("all");
    let mut a = app_on(&root, &dir);
    a.agent_msg(agent::Msg::thread_session(
        session_key(2),
        "s2".into(),
        false,
    ));
    tool(
        &server(&a, 3),
        "ask",
        json!({ "to": "all", "text": "who uses port 5220?" }),
    );
    drive(&mut [&mut a], "the message in session 2", |x| {
        from_board(x[0], 2).len() == 1
    })
    .await;
    assert!(from_board(&a, 4).is_empty() && from_board(&a, 1).is_empty());
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-3, BOARD-6: while session 2 answers, its messages wait; at the end of the turn they go as
// one question.
#[tokio::test]
async fn messages_wait_for_the_turn_and_go_as_one() {
    let root = repo("board-wait", &[("README.txt", "x\n")]);
    let dir = board_dir("wait");
    // The slow turn of the mock agent works until the test makes the file `go`.
    let go = root.join("go");
    let mut cfg = common::config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_SLOW_UNTIL".into(), go.display().to_string());
    let mut a = app_of(cfg, &dir);
    a.switch_session(2);
    a.focus_on(Focus::Claude);
    typ(&mut a, "slow work");
    key(&mut a, KeyCode::Enter);
    let s3 = server(&a, 3);
    let ids = ["one", "two"].map(|text| {
        tool(&s3, "ask", json!({ "to": "session:2", "text": text }))["id"]
            .as_str()
            .unwrap()
            .to_string()
    });
    drive(
        &mut [&mut a],
        "both messages in the board of the app",
        |x| ids.iter().all(|id| query::agent(x[0]).board_has(id)),
    )
    .await;
    steps(&mut [&mut a], 5);
    assert!(
        query::agent(&a).threads()[&session_key(2)].busy().is_some(),
        "the agent still answers"
    );
    assert!(
        from_board(&a, 2).is_empty(),
        "nothing goes while the agent answers"
    );
    fs::write(&go, "").unwrap();
    drive(&mut [&mut a], "the messages after the turn", |x| {
        !from_board(x[0], 2).is_empty()
    })
    .await;
    assert_eq!(
        from_board(&a, 2),
        ["from 3 · question: one\nfrom 3 · question: two"]
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-10, BOARD-12: a task without a target asks the user in the chat of the sender; the choice
// goes back to the tool.
#[tokio::test(flavor = "multi_thread")]
async fn assign_without_a_target_asks_the_user() {
    let root = repo("board-choose", &[("README.txt", "x\n")]);
    let dir = board_dir("choose");
    let mut a = app_on(&root, &dir);
    let s3 = server(&a, 3);
    let h =
        thread::spawn(move || call(&s3, "assign", &json!({ "text": "take the OCI fix" })).unwrap());
    drive(&mut [&mut a], "the question of the choice", |x| {
        query::agent(x[0])
            .threads()
            .get(&session_key(3))
            .is_some_and(|t| t.asking().is_some())
    })
    .await;
    a.switch_session(3);
    a.focus_on(Focus::Claude);
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Enter);
    let v = h.join().unwrap().unwrap();
    assert_eq!(
        v["to"], "session:1",
        "the second choice: sessions 0, 1, 2, 4"
    );
    drive(&mut [&mut a], "the task in session 1", |x| {
        from_board(x[0], 1).len() == 1
    })
    .await;
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

/// Tick until Claude Code session 0 printed `text`. The ticks of the mock scroll the screen, so
/// the test reads also the lines that left it: a late look still finds the text.
async fn screen(a: &mut App, text: &str) {
    let end = Instant::now() + WITHIN;
    while !a.terminal_printed(0).contains(text) {
        assert!(
            Instant::now() < end,
            "no {text:?} in the text of the terminal: {}",
            a.terminal_printed(0)
        );
        a.tick();
        time::sleep(Duration::from_millis(20)).await;
    }
}

// BOARD-2, SESSIONS-4: while Claude Code runs for session 0, the message goes to Claude Code.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_reaches_claude_code() {
    let root = repo("board-cli", &[("README.txt", "x\n")]);
    let dir = board_dir("cli");
    let handoff = Some(session::Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    });
    let mut a = app_on_with(
        &root,
        &dir,
        app::Programs {
            handoff,
            ..Default::default()
        },
    );
    a.agent_msg(agent::Msg::thread_session(
        session_key(0),
        "s1".into(),
        false,
    ));
    a.open_panel();
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    screen(&mut a, "tick 1").await;
    a.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::ALT));
    // The mock reads raw keys and quits on `q`, so the test sends a task: no `q` in its tag.
    tool(
        &server(&a, 3),
        "assign",
        json!({ "to": "session:0", "text": "rebase the branch" }),
    );
    screen(&mut a, "rebase the branch").await;
    assert!(
        query::agent(&a).threads()[&session_key(0)].busy().is_none(),
        "no prompt went to the agent"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-13, BOARD-14, BOARD-17: a post of another repository starts no turn, and the next question
// of a session carries it, one time.
#[tokio::test]
async fn a_post_reaches_another_repository() {
    let root = repo("board-posts", &[("README.txt", "x\n")]);
    let dir = board_dir("posts");
    let mut a = app_on(&root, &dir);
    let mut other = server(&a, 2);
    other.repo = "/another/repo".into();
    tool(
        &other,
        "post",
        json!({ "resource": "port:5220", "text": "dev server" }),
    );
    drive(&mut [&mut a], "the post", |x| {
        query::agent(x[0]).board_posts().len() == 1
    })
    .await;
    assert!(
        query::agent(&a)
            .threads()
            .values()
            .all(|t| t.busy().is_none()),
        "no turn starts for a post"
    );
    let first = next_question_posts(&mut a, 1, "first").await;
    assert!(
        first.contains("port:5220") && first.contains("/another/repo"),
        "{first}"
    );
    let again = next_question_posts(&mut a, 1, "again").await;
    assert!(!again.contains("port:5220"), "one time: {again}");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-31, BOARD-32: the lease of a post with a process expires when the process ends; another
// session sees its age, and its next question carries the post one time.
#[tokio::test]
async fn an_expired_lease_shows_its_age() {
    let root = repo("board-lease", &[("README.txt", "x\n")]);
    let dir = board_dir("lease");
    let mut a = app_on(&root, &dir);
    let mut child = Server::start();
    tool(
        &server(&a, 2),
        "post",
        json!({ "resource": "port:7000", "text": "server", "pid": child.0.id() }),
    );
    drive(&mut [&mut a], "the post", |x| {
        query::agent(x[0]).board_posts().len() == 1
    })
    .await;
    // Each tick looks at the process of the post: the lease does not expire while it runs.
    steps(&mut [&mut a], 10);
    assert!(
        query::agent(&a)
            .board_posts()
            .iter()
            .all(|expired| !expired),
        "the lease goes on while the process runs"
    );
    child.end();
    drive(&mut [&mut a], "the lease expires", |x| {
        query::agent(x[0])
            .board_posts()
            .iter()
            .all(|expired| *expired)
    })
    .await;
    let v = tool(&server(&a, 4), "posts", json!({}));
    assert_eq!(v["posts"][0]["lease_live"], false);
    assert!(v["posts"][0]["expired_for_seconds"].is_u64());
    let first = next_question_posts(&mut a, 4, "first").await;
    assert!(first.contains("lease expired"), "{first}");
    let again = next_question_posts(&mut a, 4, "again").await;
    assert!(!again.contains("lease expired"), "one time: {again}");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

/// The app of `app_on` with no name model: the names of the sessions of a chain would move the
/// buttons of the sessions to the right edge, where they have no room for `!` (NAMES-8).
fn app_without_names(root: &Path, dir: &Path) -> App {
    let mut cfg = common::config(root);
    let off = ("name_models".to_string(), "name_models: off".to_string());
    cfg.agent_env.off.extend([off]);
    app_of(cfg, dir)
}

/// The board starts `FUSE` turns in a row with no question of the user (BOARD-37): rounds of
/// messages to the agent sessions of `F7`, `F9` and `F10`, each round after the turns of the round
/// before ended. Session `F8` and the fork, whose messages the fuse holds, get none.
async fn fuse_chain(a: &mut App) {
    let targets = [(1, 3), (3, 4), (4, 3)];
    for round in 1..=FUSE.div_ceil(targets.len()) {
        for (to, from) in targets {
            let text = format!("chain {round}");
            tool(
                &server(a, from),
                "ask",
                json!({ "to": format!("session:{to}"), "text": text }),
            );
        }
        let done = |x: &[&mut App]| {
            targets.iter().all(|(to, _)| {
                let idle = query::agent(x[0])
                    .threads()
                    .get(&session_key(*to))
                    .is_some_and(|t| t.busy().is_none());
                from_board(x[0], *to).len() == round && idle
            })
        };
        drive(
            &mut [&mut *a],
            "a round of the chain of the board, and its turns",
            done,
        )
        .await;
    }
}

// BOARD-37, ASIDE-20: after the fuse, the messages to session 2 and to fork `0-0` of agent
// session 0 wait, and the chat says so once; while they wait, the button `F8` shows `!`, and so
// do the tab of the fork and the button `F6` of its parent, as for a question of the fork; a
// question of the user lets them go, and the three `!` go.
#[tokio::test]
async fn the_fuse_holds_a_chain_until_the_user_asks() {
    let root = repo("board-fuse", &[("README.txt", "x\n")]);
    let dir = board_dir("fuse");
    let mut a = app_without_names(&root, &dir);
    a.open_panel();
    let fork = ids::fork(0, 0);
    a.agent_msg(agent::Msg::side_open_fork(0, fork, false));
    fuse_chain(&mut a).await;
    let s3 = server(&a, 3);
    tool(&s3, "ask", json!({ "to": "session:2", "text": "again" }));
    tool(
        &s3,
        "ask",
        json!({ "to": ids::inbox(fork), "text": "and you" }),
    );
    let held = |a: &App| {
        query::agent(a)
            .threads()
            .get(&session_key(2))
            .is_some_and(|t| {
                t.items()
                    .iter()
                    .any(|i| matches!(i, Item::Info(t) if t.contains("in a row")))
            })
    };
    drive(
        &mut [&mut a],
        "the chat says that the fuse holds the message, and the fuse holds both",
        |x| held(x[0]) && query::agent(x[0]).board_holds(fork),
    )
    .await;
    steps(&mut [&mut a], 5);
    assert!(from_board(&a, 2).is_empty(), "held");
    let infos = query::agent(&a).threads()[&session_key(2)]
        .items()
        .iter()
        .filter(|i| matches!(i, Item::Info(t) if t.contains("in a row")))
        .count();
    assert_eq!(infos, 1);
    let marks = |a: &mut App| {
        let shown = rekey::screen(&rekey::frame(a));
        ["F6!", "F8!", "0-0!"].map(|m| shown.contains(m))
    };
    assert_eq!(
        marks(&mut a),
        [true, true, true],
        "{}",
        rekey::screen(&rekey::frame(&mut a))
    );
    a.switch_session(1);
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Enter);
    drive(&mut [&mut a], "the message in session 2", |x| {
        from_board(x[0], 2).len() == 1
    })
    .await;
    // The tabs of fork `0-0` show only on the chat of its parent.
    a.switch_session(0);
    let shown = rekey::screen(&rekey::frame(&mut a));
    assert!(shown.contains("0-0"), "the tab of the fork shows\n{shown}");
    assert_eq!(
        marks(&mut a),
        [false, false, false],
        "the fuse holds no more: no `!`\n{shown}"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-21: a message that a watch printed shows in the chat of its session as watched, and does
// not go to the agent again.
#[tokio::test]
async fn a_watched_message_shows_as_watched() {
    let root = repo("board-watched", &[("README.txt", "x\n")]);
    let dir = board_dir("watched");
    let mut a = app_on(&root, &dir);
    let id = tool(
        &server(&a, 3),
        "ask",
        json!({ "to": "session:2", "text": "port?" }),
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(Journal::at(watch(&a).dir).claim(&id, 2, How::Watched));
    drive(&mut [&mut a], "the message in session 2", |x| {
        from_board(x[0], 2).len() == 1
    })
    .await;
    assert_eq!(from_board(&a, 2), ["from 3 · question: port? · watched"]);
    assert!(
        query::agent(&a).threads()[&session_key(2)].busy().is_none(),
        "no turn for it"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-35: the author of a tombstoned post hears it with its next question, once.
#[tokio::test]
async fn the_author_hears_of_a_tombstone_once() {
    let root = repo("board-tomb", &[("README.txt", "x\n")]);
    let dir = board_dir("tomb");
    let mut a = app_on(&root, &dir);
    let p = tool(
        &server(&a, 2),
        "post",
        json!({ "resource": "docker:foo", "text": "kind" }),
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let j = Journal::at(watch(&a).dir);
    j.append(&[
        shared_board::Event::Expired { post: p.clone() },
        shared_board::Event::Tombstone {
            post: p,
            repo: "/other".into(),
            session: 1,
        },
    ])
    .unwrap();
    drive(&mut [&mut a], "the tombstone in the history", |x| {
        query::agent(x[0]).board_history() == 1
    })
    .await;
    let text = next_question_posts(&mut a, 2, "first").await;
    assert!(text.contains("tombstoned by session 1 of /other"), "{text}");
    let again = next_question_posts(&mut a, 2, "again").await;
    assert!(!again.contains("tombstoned"), "one time: {again}");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// ADR 0021, BOARD-1: after a compaction of the journal, the app reads the new file from its start,
// delivers the next message, and does not deliver an old one again.
#[tokio::test]
async fn delivery_goes_on_after_a_compaction() {
    let root = repo("board-compact", &[("README.txt", "x\n")]);
    let dir = board_dir("compact");
    let mut a = app_on(&root, &dir);
    a.agent_msg(agent::Msg::thread_session(
        session_key(2),
        "s2".into(),
        false,
    ));
    let s3 = server(&a, 3);
    tool(&s3, "assign", json!({ "to": "session:2", "text": "first" }));
    drive(
        &mut [&mut a],
        "the first task and the end of its turn",
        |x| {
            from_board(x[0], 2).len() == 1
                && query::agent(x[0]).threads()[&session_key(2)]
                    .busy()
                    .is_none()
        },
    )
    .await;
    s3.journal.compact(zendo_board::now_ms()).unwrap();
    tool(&s3, "ask", json!({ "to": "session:2", "text": "second" }));
    drive(&mut [&mut a], "the second message", |x| {
        from_board(x[0], 2).len() == 2
    })
    .await;
    assert_eq!(
        from_board(&a, 2),
        ["from 3 · task: first", "from 3 · question: second"]
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

// BOARD-29, BOARD-30: posts survive a restart of zendo; the post of a process that still runs
// renews, and expires when the process ends.
#[tokio::test]
async fn a_post_survives_a_restart() {
    let root = repo("board-restart", &[("README.txt", "x\n")]);
    let dir = board_dir("restart");
    let mut child = Server::start();
    {
        let mut a = app_on(&root, &dir);
        tool(
            &server(&a, 2),
            "post",
            json!({ "resource": "docker:foo", "text": "kind" }),
        );
        tool(
            &server(&a, 2),
            "post",
            json!({ "resource": "port:7001", "text": "server", "pid": child.0.id() }),
        );
        drive(&mut [&mut a], "both posts and the heartbeat", |x| {
            query::agent(x[0]).board_posts().len() == 2 && has_beat(&dir)
        })
        .await;
        a.agent_msg(agent::Msg::board_quit());
        assert!(
            !has_beat(&dir),
            "the quit removes the heartbeat of this process"
        );
    }
    let mut b = app_on(&root, &dir);
    drive(&mut [&mut b], "both posts after the restart", |x| {
        query::agent(x[0]).board_posts().len() == 2
    })
    .await;
    // Each tick looks at the process of the post: its lease goes on.
    steps(&mut [&mut b], 10);
    assert_eq!(query::agent(&b).board_posts().len(), 2);
    assert!(
        query::agent(&b)
            .board_posts()
            .iter()
            .all(|expired| !expired),
        "both leases go on"
    );
    child.end();
    drive(
        &mut [&mut b],
        "the lease of the ended process expires",
        |x| {
            query::agent(x[0])
                .board_posts()
                .iter()
                .filter(|expired| **expired)
                .count()
                == 1
        },
    )
    .await;
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}

/// The process of a post: it runs until the test ends it, also when the test fails.
struct Server(Child);

impl Server {
    fn start() -> Server {
        Server(process::Command::new("sleep").arg("600").spawn().unwrap())
    }

    fn end(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.end();
    }
}

/// The heartbeat of this process is somewhere under the board folder `dir`.
fn has_beat(dir: &Path) -> bool {
    let name = format!("zendo-{}.json", process::id());
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        if e.path().is_dir() {
            has_beat(&e.path())
        } else {
            e.file_name().to_string_lossy() == name
        }
    })
}

/// The commands of the board among the commands of a step of the root.
fn board_commands(cmds: &[app::Cmd]) -> Vec<&BoardCmd> {
    cmds.iter()
        .filter_map(|cmd| {
            if let app::Cmd::Agent(agent::Cmd::Board(board)) = cmd {
                Some(board)
            } else {
                None
            }
        })
        .collect()
}

/// One step of the root with the news `msg` of the board, and the step of the timer after
/// it, which runs the steps that follow the state.
fn board_step(core: &mut app::App, msg: BoardNews) -> Vec<app::Cmd> {
    use zendo::core::app::{Msg, step::update};
    let mut cmds = update(core, Msg::agent(msg), clock::now());
    cmds.extend(update(core, Msg::Tick, clock::now()));
    cmds
}

// COMP-5, COMP-6, TICKET-1, BOARD-1: the source of the board tells a change in the message of the
// agent group, and the step of the root asks the journal at once with a command of the group,
// with its ticket; the answer comes back the same way. The runtime does not know where the board
// link is in the tree, and the model keeps no place in the journal: the journal worker does.
#[test]
fn the_board_hears_and_asks_through_the_agent_group() {
    use zendo::core::app::Machine;
    use zendo::core::shared::board::BoardAsk;
    let machine = Machine {
        board: Some((PathBuf::from("/board"), "repo".into())),
        ..Machine::default()
    };
    let (mut core, _) = new::init(
        app::Config::default(),
        &Default::default(),
        machine,
        clock::now(),
        runtime::terminal::app_identity(),
        false,
    );
    let cmds = board_step(&mut core, BoardNews::Stirred(Vec::new()));
    let ticket = match board_commands(&cmds)[..] {
        [b] if matches!(b.ask, BoardAsk::Poll) => b.ticket,
        _ => panic!("a change of the journal asks for its news: {cmds:?}"),
    };
    let cmds = board_step(&mut core, BoardNews::Stirred(Vec::new()));
    assert!(
        board_commands(&cmds).is_empty(),
        "the board waits for the answer of its poll: {cmds:?}"
    );
    let cmds = board_step(&mut core, BoardNews::Events(Vec::new()));
    assert!(
        board_commands(&cmds).is_empty(),
        "the lines alone end no wait: {cmds:?}"
    );
    let cmds = board_step(
        &mut core,
        BoardNews::Done {
            ticket,
            won: Vec::new(),
        },
    );
    assert!(
        matches!(board_commands(&cmds)[..], [b] if matches!(b.ask, BoardAsk::Poll) && b.ticket != ticket),
        "after the answer the change that came asks with a new ticket: {cmds:?}"
    );
}

// BOARD-2, BOARD-11, UNDO-13, WRITE-12: a task of the board to agent session 2 makes its agent
// edit the note that session 0 shows in write mode with unsaved text (seam 6 of the flows); the
// editor merges the edit with no question, and the save keeps both.
#[tokio::test]
async fn a_task_of_the_board_edits_a_note_with_unsaved_text() {
    const NOTE: &str = "docs/notes/2026-12-23-board.md";
    let root = repo(
        "board-edit",
        &[(NOTE, "# Board\n\n- first\n\nThe paragraph.\n")],
    );
    let dir = board_dir("edit");
    // The edit of the mock agent waits until the test makes the file `go`.
    let go = root.join("go");
    let mut cfg = common::config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_EDIT_UNTIL".into(), go.display().to_string());
    let mut a = app_of(cfg, &dir);
    // The clock of the driver stands: no autosave writes the unsaved text while the agent works.
    a.freeze();
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    common::draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(4, 14));
    typ(&mut a, " unsaved");
    let task = format!(
        "Note file: {}\nadd a requirement",
        root.join(NOTE).display()
    );
    tool(
        &server(&a, 3),
        "assign",
        json!({ "to": "session:2", "text": task }),
    );
    drive(&mut [&mut a], "the task in the thread of session 2", |x| {
        from_board(x[0], 2).len() == 1
    })
    .await;
    fs::write(&go, "").unwrap();
    let text = |a: &App| query::docs(a).edit_text();
    drive(&mut [&mut a], "the edit of the agent in the editor", |x| {
        text(x[0]).contains("- WHEN the mock agent")
    })
    .await;
    assert_eq!(query::state(&a).session, 0, "session 0 shows");
    assert!(
        text(&a).ends_with("The paragraph. unsaved"),
        "the unsaved text stays: {}",
        text(&a)
    );
    a.save();
    let saved = fs::read_to_string(root.join(NOTE)).unwrap();
    assert!(
        saved.contains("- WHEN the mock agent")
            && saved.trim_end().ends_with("The paragraph. unsaved"),
        "the save keeps both: {saved}"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&dir);
}
