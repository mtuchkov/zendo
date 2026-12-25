//! The background processes of the agent and of the Claude Code sessions (docs/zendo/background.md).
//! The tests start real `sleep` processes in process groups of their own, as Claude Code does.
//! zendo finds only the processes under its own process (`procs::list`), so a test shares nothing
//! with a test of another process, as under nextest, or of another checkout. In one process, as
//! under `cargo test`, the mock agents of the tests of this file are all under it: there the
//! tests run one at a time (`#[serial]`).
use crate::common;
use crate::common::session_key;
use common::waits::wait_until;
use common::{app, ctrl, draw, key, repo, typ, until};
use serial_test::serial;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use zendo::core::agent::{TermMsg, TranscriptMsg};
use zendo::core::app::query;
use zendo::core::app::{Focus, info};
use zendo::core::docs::editor;
use zendo::core::shared::procs::Proc;
use zendo::core::shared::session::Command;
use zendo::core::{agent, app as core_app};
use zendo::keys::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::procs;
use zendo::runtime::platform::Driver as App;
use zendo::text::terminal::shell;

/// Stop the `sleep` processes under this process that a test of this file left behind: an
/// earlier test of the same process that failed.
/// A process of a scan of the tests, which leads its own group.
fn proc(pid: u32, ppid: u32, args: &str) -> Proc {
    Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args: args.into(),
    }
}

fn clean(secs: &[&str]) {
    for p in procs::list()
        .iter()
        .filter(|p| secs.iter().any(|s| p.args == format!("sleep {s}")))
    {
        procs::stop(p.pgid, true);
    }
}

async fn ask(a: &mut App, q: &str) {
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy.is_none() && t.items.len() > 1)
    })
    .await;
}

fn click(a: &mut App, column: u16, row: u16) {
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

fn screen(a: &mut App) -> String {
    draw(a, 400, 40).join("\n")
}

/// The screen has `before`, a number of seconds, and `after`; the number is at most `most`.
fn shows_with_seconds(screen: &str, before: &str, after: &str, most: u64) -> bool {
    screen.match_indices(before).any(|(i, _)| {
        let rest = &screen[i + before.len()..];
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        rest[..digits].parse::<u64>().is_ok_and(|secs| secs <= most)
            && rest[digits..].starts_with(after)
    })
}

/// The most whole seconds that a process can have run since `from`, the time before it started.
fn most_since(from: Instant) -> u64 {
    from.elapsed().as_secs() + 1
}

/// Scan until `done` holds, at most `WITHIN`; the failure names `what`.
fn scan_until(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    wait_until(what, || {
        a.scan_background_now();
        done(a)
    });
}

/// Wait until the process group `pgid` is gone, at most `WITHIN`. The check is the rule of
/// `core::shared::procs::alive` (BG-10), which a test may not call: it is a function of the core.
fn gone(pgid: u32) {
    wait_until("the quit stopped it", || {
        !procs::list().iter().any(|p| p.pgid == pgid)
    });
}

// BG-1, BG-2: a command that the agent leaves in the background shows in the background line of
// its chat after the turn, with its time.
#[tokio::test]
#[serial]
async fn a_background_process_shows_after_the_turn() {
    clean(&["6101"]);
    let root = repo("bg-after-turn", &[]);
    let mut a = app(&root);
    let from = Instant::now();
    ask(&mut a, "background 6101").await;
    scan_until(&mut a, "one process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    let s = screen(&mut a);
    // The time is the age of the process: at most the time since the question.
    assert!(
        shows_with_seconds(&s, "⏵ 1 running · sleep 6101 ", " s ×", most_since(from)),
        "{s}"
    );
    assert!(
        screen(&mut a).contains("sleep 6101"),
        "the next draw still shows it"
    );
    clean(&["6101"]);
    let _ = fs::remove_dir_all(&root);
}

// BG-1, BG-2: a Claude Code session that starts a process in a group of its own shows it in the
// chat of its agent session.
#[tokio::test]
#[serial]
async fn a_claude_code_session_shows_its_background_process() {
    clean(&["6201"]);
    let root = repo("bg-cli", &[]);
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            handoff: Some(Command {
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
    a.transcript(TranscriptMsg::Session {
        key: session_key(0),
        id: "s1".into(),
        resumed: false,
    });
    a.open_panel();
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 'o');
    until(&mut a, "Claude Code runs", |a| query::agent(a).slot_runs(0)).await;
    for c in "background 6201\r".chars() {
        a.term_write(0, c.to_string().as_bytes());
    }
    a.agent_msg(agent::Msg::Terms(TermMsg::View(None)));
    scan_until(&mut a, "the process of the session", |a| {
        query::agent(a).process_count(&session_key(0)) == 1
    });
    assert!(
        screen(&mut a).contains("sleep 6201"),
        "the chat of the session shows it"
    );
    a.stop_all();
    clean(&["6201"]);
    let _ = fs::remove_dir_all(&root);
}

// BG-3: `×` stops one process and the turn goes on; the end shows in the chat (BG-7).
#[tokio::test]
#[serial]
async fn one_process_stops_and_the_turn_goes_on() {
    clean(&["6301", "6302"]);
    let root = repo("bg-stop-one", &[]);
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    let from = Instant::now();
    typ(&mut a, "background 6301 6302 slow");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the first agent message", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| {
                t.items
                    .iter()
                    .any(|i| matches!(i, core_app::Item::Agent(s) if s.contains("parser")))
            })
    })
    .await;
    scan_until(&mut a, "two processes", |a| {
        query::agent(a).process_groups().len() == 2
    });
    screen(&mut a);
    let first = query::agent(&a).process_groups()[0];
    let stop = a
        .screen()
        .bg_buttons()
        .iter()
        .find(|(_, g, x)| *g == first && *x)
        .map(|(r, ..)| *r)
        .expect("a × for the first process");
    click(&mut a, stop.x, stop.y);
    scan_until(&mut a, "one process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    assert_eq!(
        query::agent(&a).process_groups().len(),
        1,
        "only the first one ended"
    );
    assert_ne!(query::agent(&a).process_groups()[0], first);
    assert!(
        query::agent(&a)
            .threads()
            .get(&session_key(0))
            .unwrap()
            .busy
            .is_some(),
        "the turn still runs"
    );
    let s = screen(&mut a);
    assert!(
        shows_with_seconds(&s, "sleep 6301 ended · ", " s", most_since(from)),
        "{s}"
    );
    clean(&["6301", "6302"]);
    let _ = fs::remove_dir_all(&root);
}

// BG-4: the quit asks while a background process runs, and `enter` stops it.
#[tokio::test]
#[serial]
async fn quit_asks_about_background_processes() {
    clean(&["6401"]);
    let root = repo("bg-quit", &[]);
    let mut a = app(&root);
    ask(&mut a, "background 6401").await;
    scan_until(&mut a, "one process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    a.quit();
    assert!(!a.settle_quit(), "the first quit asks");
    assert!(
        query::status(&a).view().said.is_some_and(|m| m.contains(
            "1 background process runs: quit again or enter stops it, esc leaves it running"
        )),
        "{:?}",
        query::status(&a).view().said
    );
    key(&mut a, KeyCode::Enter);
    assert!(a.settle_quit(), "enter quits");
    let pgid = query::agent(&a).process_groups()[0];
    gone(pgid);
    let _ = fs::remove_dir_all(&root);
}

// BG-4: the key that answers the question of the quit is used up: it does not also reach the chat
// input, which keeps its draft and sends no question.
#[tokio::test]
#[serial]
async fn the_key_that_answers_the_quit_leaves_the_input() {
    clean(&["6403"]);
    let root = repo("bg-quit-input", &[]);
    let mut a = app(&root);
    ask(&mut a, "background 6403").await;
    scan_until(&mut a, "one process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    typ(&mut a, "a draft");
    assert_eq!(common::input::text(&a), "a draft");
    a.quit();
    assert!(!a.settle_quit(), "the first quit asks");
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        common::input::text(&a),
        "a draft",
        "the input keeps its draft"
    );
    assert!(a.settle_quit(), "enter quits");
    let pgid = query::agent(&a).process_groups()[0];
    gone(pgid);
    let _ = fs::remove_dir_all(&root);
}

// BG-4: the quit key a second time, as the question says, stops the process and quits.
#[tokio::test]
#[serial]
async fn quit_again_stops_background_processes() {
    clean(&["6402"]);
    let root = repo("bg-quit-again", &[]);
    let mut a = app(&root);
    ask(&mut a, "background 6402").await;
    scan_until(&mut a, "one process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    a.focus_on(Focus::Tree);
    ctrl(&mut a, 'q');
    assert!(!a.settle_quit(), "the first quit asks");
    ctrl(&mut a, 'q');
    assert!(query::quit(&a) && a.settle_quit(), "the second quit quits");
    let pgid = query::agent(&a).process_groups()[0];
    gone(pgid);
    let _ = fs::remove_dir_all(&root);
}

// BG-11: a click on `⏵` opens the list of all processes with their whole commands and a `×` in
// each row, and a click on `⏷` closes it.
#[tokio::test]
#[serial]
async fn the_mark_opens_the_list_of_all_processes() {
    clean(&["6501", "6502"]);
    let root = repo("bg-list", &[]);
    let mut a = app(&root);
    ask(&mut a, "background 6501 6502").await;
    scan_until(&mut a, "two processes", |a| {
        query::agent(a).process_groups().len() == 2
    });
    assert!(screen(&mut a).contains("⏵ 2 running"));
    let mark = a.screen().bg_toggle().expect("the mark of the line");
    click(&mut a, mark.x, mark.y);
    let s = screen(&mut a);
    assert!(s.contains("⏷ 2 running"), "{s}");
    assert!(
        s.contains("sleep 6501") && s.contains("sleep 6502"),
        "a row for each: {s}"
    );
    assert_eq!(
        a.screen()
            .bg_buttons()
            .iter()
            .filter(|(_, _, x)| *x)
            .count(),
        2,
        "a × in each row"
    );
    let mark = a.screen().bg_toggle().expect("the mark of the list");
    click(&mut a, mark.x, mark.y);
    let s = screen(&mut a);
    assert!(s.contains("⏵ 2 running") && !s.contains("⏷"), "{s}");
    clean(&["6501", "6502"]);
    let _ = fs::remove_dir_all(&root);
}

// BG-1, BG-12: a long command shows without its folders, and a process without room in the line
// shows as `+1`, so that the number and the names agree.
#[tokio::test]
#[serial]
async fn a_process_without_room_shows_as_more() {
    let root = repo("bg-more", &[]);
    let mut a = app(&root);
    a.open_panel();
    let long = "/home/u/.nvm/versions/node/v24.15.0/bin/node /home/u/.local/lib/node_modules/@x/codegraph/dist/very/long/path/server.js --stdio --watch --verbose".to_string();
    let procs = vec![
        proc(10, 1, "agent"),
        proc(21, 10, &format!("sh -c {long}")),
        proc(22, 10, "sh -c npm run dev"),
    ];
    a.agent_msg(agent::Msg::from(agent::Process::scanned(
        1,
        procs,
        Vec::new(),
    )));
    let s = draw(&mut a, 200, 30).join("\n");
    let line = s
        .lines()
        .find(|l| l.contains("2 running"))
        .expect("the background line")
        .to_string();
    assert!(!line.contains("/home/u"), "no folders: {line}");
    assert!(line.contains("node serv"), "{line}");
    assert!(
        line.contains("npm run dev") || line.contains("· +1"),
        "the second one shows, or +1: {line}"
    );
    let _ = fs::remove_dir_all(&root);
}

// BG-11: the list opens above the line, so the mark stays under the pointer: clicks at one place
// open and close the list, and no click there adds a line to the transcript (issue #93).
#[tokio::test]
#[serial]
async fn the_mark_stays_under_the_pointer() {
    let root = repo("bg-mark-stays", &[]);
    let mut a = app(&root);
    a.open_panel();
    let key = info::key(&a);
    let procs = vec![proc(10, 1, "agent"), proc(21, 10, "sh -c sleep 300")];
    a.agent_msg(agent::Msg::from(agent::Process::scanned(
        1,
        procs,
        Vec::new(),
    )));
    let items = |a: &App| {
        query::agent(a)
            .threads()
            .get(&key)
            .map_or(0, |t| t.items.len())
    };
    let before = items(&a);
    draw(&mut a, 200, 30);
    let mark = a.screen().bg_toggle().expect("the mark of the line");
    for open in [true, false, true] {
        click(&mut a, mark.x + 4, mark.y);
        let s = draw(&mut a, 200, 30).join("\n");
        assert_eq!(
            s.contains("⏷ 1 running"),
            open,
            "a click at the mark opens or closes the list: {s}"
        );
        assert_eq!(
            a.screen().bg_toggle(),
            Some(mark),
            "the mark stays in its place"
        );
    }
    let row = a
        .screen()
        .bg_buttons()
        .first()
        .map(|(r, ..)| *r)
        .expect("the row of the process");
    assert!(
        row.y < mark.y,
        "the list is above the line: {row:?} {mark:?}"
    );
    assert_eq!(items(&a), before, "the transcript does not change");
    let _ = fs::remove_dir_all(&root);
}

/// The note of the tests of the quit with a busy agent.
const NOTE: &str = "docs/notes/2026-12-23-quit.md";

/// Seam 7 of the flows between the subsystems: a note open in write mode with ` unsaved` typed and
/// not saved, a background process of the agent, and a turn of the agent that runs: its edit of
/// the note waits until the test makes the file of the second value.
async fn busy_everywhere(name: &str, secs: &str) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &[(NOTE, "# Quit\n\n- first\n\nThe paragraph.\n")]);
    let go = root.join("go");
    let mut cfg = core_app::Config {
        programs: core_app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    };
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_EDIT_UNTIL".into(), go.display().to_string());
    let mut a = App::new(cfg).unwrap();
    // The clock of the driver stands: no autosave writes the unsaved text, and the quits of the
    // test are one run of quits, each within the time of the question before it.
    a.freeze();
    a.open_file(root.join(NOTE));
    ask(&mut a, &format!("background {secs}")).await;
    scan_until(&mut a, "one background process", |a| {
        query::agent(a).process_groups().len() == 1
    });
    common::select_open_document(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "add a requirement");
    key(&mut a, KeyCode::Enter);
    // The F5 terminal runs a command that waits for its input.
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    a.term_write(shell(0), b"cat >/dev/null\r");
    wait_until("the command of the terminal runs", || {
        a.tick();
        query::agent(&a).terminal_busy(0)
    });
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(editor::Msg::Cursor { row: 4, col: 14 });
    typ(&mut a, " unsaved");
    assert!(
        query::agent(&a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy.is_some()),
        "the turn of the edit runs"
    );
    (root, go, a)
}

// BG-4, TERM-18, WRITE-7, UNDO-13, WRITE-12: the user quits with unsaved text, a background
// process, a terminal that runs a command and a turn of the agent that runs. The first quit asks;
// the edit of the agent comes; the user quits again until zendo quits, at most four times. Before
// the end, zendo asked about the process and about the command of the terminal; the process is
// stopped, and the file has the text of the user merged with the edit of the agent. The specs do
// not say how many quits it takes when both kinds run, nor which question comes first.
#[tokio::test(flavor = "multi_thread")]
#[serial]
async fn the_quit_with_unsaved_text_a_process_and_a_turn_keeps_every_text() {
    clean(&["6601"]);
    let (root, go, mut a) = busy_everywhere("bg-quit-busy", "6601").await;
    let pgid = query::agent(&a).process_groups()[0];
    let mut said = Vec::new();
    a.quit();
    assert!(!a.settle_quit(), "the first quit asks");
    said.extend(query::status(&a).view().said);
    fs::write(&go, "").unwrap();
    until(&mut a, "the edit of the agent in the editor", |a| {
        query::docs(a)
            .writer()
            .editor()
            .text()
            .contains("- WHEN the mock agent")
    })
    .await;
    let quits = (0..3).take_while(|_| {
        a.quit();
        let quits = a.settle_quit();
        said.extend(query::status(&a).view().said);
        !quits
    });
    assert!(quits.count() < 3, "zendo quits within four quits: {said:?}");
    for asked in ["1 background process runs", "terminal command runs"] {
        assert!(
            said.iter().any(|s| s.contains(asked)),
            "the quit asked `{asked}`: {said:?}"
        );
    }
    gone(pgid);
    let saved = fs::read_to_string(root.join(NOTE)).unwrap();
    assert!(
        saved.contains("- WHEN the mock agent")
            && saved.trim_end().ends_with("The paragraph. unsaved"),
        "the file has the edit of the agent and the text of the user: {saved}"
    );
    a.stop_all();
    clean(&["6601"]);
    let _ = fs::remove_dir_all(&root);
}
