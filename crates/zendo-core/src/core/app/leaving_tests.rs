//! The quit flow through the root: the ending, the background processes and the log of the agent,
//! as the runtime and the keys give them, with the commands and the facts that the root gives.
use crate::core::agent;
use crate::core::app::cmd::Cmd;
use crate::core::app::msg::Msg;
use crate::core::app::new::{self, tests};
use crate::core::app::{App, Config, Item, Machine, leaving_group, query, session_key};
use crate::core::app::{side_info, step};
use crate::core::shared::procs::Proc;
use crate::core::shared::settings::Settings;
use crate::core::times;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo_test_support::testing;

/// The background process `pgid` of agent session 0, found by a scan of the process tree: it runs
/// under the agent, process 10.
fn running(app: &mut App, pgid: u32) {
    let at = app.now;
    let proc = |pid, ppid, args: String| Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args,
    };
    let procs = vec![
        proc(10, 1, "agent".into()),
        proc(pgid, 10, format!("sh -c job {pgid}")),
    ];
    let scan = agent::Msg::from(agent::Scan::scanned(1, procs, Vec::new()));
    step::update(app, Msg::agent(scan), at);
}

/// The writes of the exit ended: the steps of the quit run (WRITE-7).
fn settle(app: &mut App) -> Vec<Cmd> {
    let at = app.now;
    step::update(app, Msg::leaving(leaving_group::Msg::settle()), at)
}

/// The key `code`, as the terminal gives it.
fn key(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    let at = app.now;
    step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), at)
}

/// The process groups that `cmds` stop, with their force.
fn stops(cmds: &[Cmd]) -> Vec<(u32, bool)> {
    let stop = |c: &Cmd| match c {
        Cmd::Agent(agent::Cmd::Stop { pgid, force, .. }) => Some((*pgid, *force)),
        _ => None,
    };
    cmds.iter().filter_map(stop).collect()
}

fn said(app: &App) -> String {
    app.status.view().said.unwrap_or_default()
}

// BG-4, WRITE-7, KEYMAP-11: while a background process runs, the steps of the quit ask and keep
// zendo open; `ok` right after the question quits, and the next steps of the quit stop the process
// and end zendo.
#[test]
fn the_quit_asks_while_a_process_runs_and_ok_stops_it() {
    let mut app = tests::app();
    running(&mut app, 7);
    app.quit = true;
    assert_eq!(stops(&settle(&mut app)), []);
    assert!(!query::quits(&app), "the quit asks first");
    assert!(!app.quit, "the quit waits for the answer");
    let asked = said(&app);
    assert!(
        asked.starts_with("1 background process runs: quit again"),
        "{asked}"
    );
    assert_eq!(stops(&key(&mut app, KeyCode::Enter)), []);
    assert!(app.quit, "ok answers the question: the quit goes on");
    assert_eq!(stops(&settle(&mut app)), [(7, false)]);
    assert!(query::quits(&app), "the steps of the quit end zendo");
}

// BG-4, WRITE-7: `esc` right after the question leaves the process running: the quit goes on and
// stops nothing.
#[test]
fn esc_after_the_question_leaves_the_process_running() {
    let mut app = tests::app();
    running(&mut app, 7);
    app.quit = true;
    settle(&mut app);
    assert!(!query::quits(&app));
    assert_eq!(stops(&key(&mut app, KeyCode::Esc)), []);
    assert!(app.quit, "esc answers the question: the quit goes on");
    assert_eq!(stops(&settle(&mut app)), []);
    assert!(query::quits(&app));
    assert!(
        query::agent(&app).process_groups().is_empty(),
        "zendo forgets them"
    );
}

// BG-1, BG-6, BG-7, BG-13: a scan finds a new group under zendo, the root places it in the thread
// of the chat, the line counts it and the scans look for it; when a scan no longer finds it, the
// chat of its thread says that it ended.
#[test]
fn a_scan_places_a_new_group_and_tells_its_end() {
    let mut app = tests::app();
    let key = side_info::thread_key(&app);
    let proc = |pid, ppid, args: &str| Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args: args.into(),
    };
    let scan = |procs| agent::Msg::from(agent::Scan::scanned(1, procs, Vec::new()));
    let at = app.now;
    let found = scan(vec![proc(10, 1, "agent"), proc(20, 10, "sh -c sleep 9")]);
    step::update(&mut app, Msg::agent(found), at);
    assert_eq!(query::agent(&app).process_groups(), [20]);
    assert_eq!(query::agent(&app).process_count(&key), 1);
    assert!(query::agent(&app).processes_run());
    step::update(&mut app, Msg::agent(scan(Vec::new())), at);
    assert!(
        query::agent(&app).process_groups().is_empty(),
        "the group ended"
    );
    let thread = app
        .agent
        .threads()
        .get(&key)
        .expect("the thread of the chat");
    let ended = thread
        .items()
        .iter()
        .any(|it| matches!(it, Item::Info(text) if text.contains(" ended · ")));
    assert!(ended, "the chat says that the group ended");
}

// BG-3, BG-11: `×` stops the group with the stop signal, a second `×` sends nothing, and `⏵`
// opens the list, which adds a row to the background area.
#[test]
fn a_stop_signals_the_group_once_and_the_list_opens() {
    let mut app = tests::app();
    running(&mut app, 7);
    let at = app.now;
    let first = step::update(&mut app, Msg::agent(agent::Msg::stop_process(7)), at);
    assert_eq!(stops(&first), [(7, false)]);
    let again = step::update(&mut app, Msg::agent(agent::Msg::stop_process(7)), at);
    assert_eq!(stops(&again), [], "the group stops already");
    let key = session_key(0);
    assert_eq!(query::agent(&app).processes_height(&key), 1);
    step::update(&mut app, Msg::agent(agent::Msg::toggle_processes()), at);
    assert_eq!(
        query::agent(&app).processes_height(&key),
        2,
        "the open list adds a row"
    );
}

// TRUST-10, COMMAND-8: the start gives the records of the trust to the log of the agent, which
// asks the runtime to append them.
#[test]
fn the_start_logs_the_records_of_the_trust() {
    let mut cfg = Config::default();
    cfg.agent_env.trusted = vec!["trusted /repo".into()];
    let (_, cmds) = new::init(
        cfg,
        &Settings::default(),
        Machine::default(),
        times::now(),
        testing::identity(),
        false,
    );
    let logged: Vec<&[String]> = cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Agent(agent::Cmd::Log(lines)) => Some(&lines[..]),
            _ => None,
        })
        .collect();
    assert_eq!(logged, [&["zendo: trusted /repo".to_string()][..]]);
}
