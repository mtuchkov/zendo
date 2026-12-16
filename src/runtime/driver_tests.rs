//! The start of the driver of the tests, and its quit with a terminal.
use crate::core::app::SafeCmd;
use super::Driver;
use crate::{atomic, session, test_folder};
use crate::core::{app, status, tips};
use crate::core::editor::{self, read};
use crate::core::app::{Task, fit};
use crate::setup::config;
use crate::testing::waits;
use ratatui::buffer;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::panic::{self, AssertUnwindSafe};
use std::{fs, mem, thread};
use std::path::Path;
use std::time::{Duration, Instant};

// WRITE-17, A3R-82: the driver of the tests reads the config and the keymap file at its start under
// the folder of the locks of its context, in the folder of the test. While a second zendo holds a
// file there halfway through a write, the start sees that it holds it: the keymap names the write,
// and the start names the held config; it reads no half of a text.
#[test]
fn the_start_of_the_driver_reads_under_the_locks_of_its_context() {
    let root = test_folder::temp("zendo-driver-locks");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let (config_file, keymap) = (root.join("zendo-config.toml"), root.join("keys.toml"));
    let named = format!("keymap = {:?}\n", keymap.display().to_string());
    fs::write(&config_file, &named).unwrap();
    fs::write(&keymap, "[read]\nask = [\"alt-x\"]\n").unwrap();
    let config = || app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: config_file.clone(), programs: Default::default() };
    let locks = super::Context::new(root.clone()).locks;
    // A second zendo holds `file` halfway through a write while a driver starts.
    let held_while_start = |file: &Path, partial: &str| {
        let held = atomic::lock(&locks, file).unwrap();
        let whole = fs::read(file).unwrap();
        fs::write(atomic::backup_for(file), &whole).unwrap();
        fs::write(file, partial).unwrap();
        let problems = Driver::new(config()).unwrap().key_help.problems().to_vec();
        fs::write(file, &whole).unwrap();
        fs::remove_file(atomic::backup_for(file)).unwrap();
        drop(held);
        problems
    };
    let problems = held_while_start(&keymap, "[read]\nas");
    assert!(problems.iter().any(|p| p.contains("a second zendo writes it now")), "the keymap is held: {problems:?}");
    let _ = held_while_start(&config_file, "keym");
    let path = config_file.display().to_string();
    assert!(config::held_notices().iter().any(|n| n.contains(&path)), "the config is held");
    let _ = fs::remove_dir_all(&root);
}

// S81-60: a frozen clock of the driver stands still while the machine runs; only `pass` moves it.
#[test]
fn a_frozen_clock_moves_only_when_the_test_lets_time_pass() {
    let root = test_folder::temp("zendo-driver-frozen");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let at = d.now().instant;
    thread::sleep(Duration::from_millis(20));
    assert_eq!(d.now().instant, at, "the clock stands still");
    d.pass(Duration::from_millis(200));
    assert_eq!(d.now().instant, at + Duration::from_millis(200));
    let _ = fs::remove_dir_all(&root);
}

// TABS-22: the program reads the global gitignore of the user for the colors of the tabs; the
// driver of the tests does not, so a rule of the developer's machine changes no test.
#[test]
fn the_driver_reads_no_global_gitignore() {
    let root = test_folder::temp("zendo-driver-global-ignore");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    assert!(super::Context::new(root.clone()).global_ignore, "the program");
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    assert!(!Driver::new(config).unwrap().context.global_ignore, "the driver of the tests");
    let _ = fs::remove_dir_all(&root);
}

// TICKET-8: in the program the executor takes a cancel before `perform` and sets the abort handle
// of the task of its request. The driver of the tests does each command at once, so no task waits
// when a cancel comes: the driver takes the cancel too, and the cancel changes nothing that the
// screen or the status bar shows. `perform` refuses a cancel with a panic, which the driver does
// not catch (issue #186).
#[test]
fn a_cancel_in_the_driver_does_nothing_and_does_not_reach_perform() {
    let root = test_folder::temp("zendo-driver-cancel");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.send(app::Msg::Resize { width: 100, height: 30 });
    let at = d.now();
    let shown = |d: &Driver| {
        let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| drop(fit::draw(d, f, at, &d.decor().lock().unwrap()))).unwrap();
        let screen: String = term.backend().buffer().content().iter().map(buffer::Cell::symbol).collect();
        (screen, d.status.view(), d.status.ends_at())
    };
    let before = shown(&d);
    let ticket = app::Latest::<()>::default().start().0;
    d.perform(vec![app::Cmd::Safe(SafeCmd::Cancel(Task::Preview, ticket))], at);
    assert_eq!(shown(&d), before, "the cancel changes nothing that shows");
    let _ = fs::remove_dir_all(&root);
}

// TERM-18, SESSIONS-6 (issue #233): the quit asks while a terminal runs a command that no look of
// the thread of the terminal saw yet. The test holds the looks of the terminal before the command
// starts, so only a look at the quit itself can see the command.
#[tokio::test(flavor = "multi_thread")]
async fn the_quit_asks_for_a_command_that_no_look_saw_yet() {
    let root = test_folder::temp("zendo-driver-quit-fresh");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let programs = app::Programs { shell: Some("/bin/sh".into()), home: Some(root.clone()), ..Default::default() };
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), programs, ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let n = session::shell(0);
    d.open_shell(0, &root);
    waits::wait_until("the shell runs", || {
        d.poll_terminals();
        d.agent.cli().running(n)
    });
    let gate = d.services.looks_gate(n).expect("the terminal of the shell");
    let held = gate.lock().unwrap();
    // The command prints only after the shell gave its group the terminal: when its output is on
    // the screen, the command runs in the foreground of the terminal.
    d.term_write(n, b"sh -c 'echo started-$((6*7)); exec cat >/dev/null'\r");
    waits::wait_until_telling("the output of the command", || d.terminal_text(n).contains("started-42"), || d.terminal_text(n));
    d.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
    let quits = d.settle_quit();
    drop(held);
    let said = d.status.view().said;
    d.stop_all();
    let _ = fs::remove_dir_all(&root);
    assert!(!quits, "the quit asks while the command runs");
    assert!(said.as_deref().is_some_and(|s| s.contains("quit again")), "{said:?}");
}

// CORE-3, COMP-5, MSG-8: the driver gives a message of the chat input to the core through
// `update`, wrapped by the root and the agent group: the text goes into the input of the active
// session, and leaves it. Only a message marks that the next draw sends `Frame` first, as the loop
// does; a step of the core alone does not. `tea_runtime_past_update` of the app graph checks that
// the driver names no function of the core for it.
#[test]
fn the_messages_of_the_driver_go_through_update() {
    let root = test_folder::temp("zendo-driver-sends");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.sent = false;
    let () = d.composer(app::ComposerMsg::TypeStr("a question".into()));
    assert!(d.sent, "the text came as a message: the next draw sends `Frame` first");
    assert_eq!(app::info::composer(&d).input().text(), "a question", "the input has the text");
    d.composer(app::ComposerMsg::TakeText);
    assert!(app::info::composer(&d).is_blank(), "the text left the input");
    let _ = fs::remove_dir_all(&root);
}

// S81-84: a message of a step of the driver takes no time: it goes at the time of the last
// message, so a later message of the test at a time that the test gives does not go before it,
// also when the clock of the driver moved on in between.
#[test]
fn a_step_of_the_driver_goes_at_the_time_of_the_last_message() {
    let root = test_folder::temp("zendo-driver-step-time");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let start = d.now();
    d.send_at(app::Msg::Tick, start);
    // The clock of the driver moves on with no message.
    d.passed += Duration::from_secs(1);
    d.composer(app::ComposerMsg::TypeStr("a question".into()));
    let mut later = start;
    later.instant += Duration::from_millis(100);
    d.send_at(app::Msg::Tick, later);
    assert_eq!(d.last, Some(later.instant), "the message of the test went at its own time");
    let _ = fs::remove_dir_all(&root);
}

// S81-84, MSG-3: the time of the model does not go back. A draw after the clock moved on does the
// commands that a step of the core alone left waiting at the time of the draw, and their answers
// set the time of the model there: a message of a step after them goes no earlier.
#[test]
fn a_message_after_a_step_of_the_driver_does_not_take_the_time_back() {
    let root = test_folder::temp("zendo-driver-step-answers");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let model_now = |d: &Driver| -> Instant { let model: &app::App = d; model.now.instant };
    d.freeze();
    d.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    term.draw(|f| d.draw(f)).unwrap();
    let start = model_now(&d);
    // The core asks for a move: its commands wait, as while the runtime works on them.
    d.move_asked(&root.join("docs/notes/b.md"), &root.join("docs/notes/c.md"));
    // The clock of the driver moves on with no message, and the next draw does the commands.
    d.passed += Duration::from_secs(5);
    term.draw(|f| d.draw(f)).unwrap();
    let after_draw = model_now(&d);
    assert!(after_draw > start, "the answer of the move came at the time of the draw");
    d.tips_msg(tips::Msg::Ok);
    assert!(model_now(&d) >= after_draw, "the time of the model went back {:?}", after_draw - model_now(&d));
    let _ = fs::remove_dir_all(&root);
}

// S81-84, MSG-3: a step of the driver, a settle and the commands of `perform_now` take no time:
// the answers to their commands go at the time of the last message, also when the clock of the
// driver moved on in between.
#[test]
fn the_steps_of_the_driver_answer_at_the_time_of_the_last_message() {
    let root = test_folder::temp("zendo-driver-step-paths");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let model_now = |d: &Driver| -> Instant { let model: &app::App = d; model.now.instant };
    d.freeze();
    d.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    let at = model_now(&d);
    let paths: Vec<Request<'_>> = vec![
        ("step", Box::new(|d| d.step(|_, _| ()))),
        ("settle", Box::new(Driver::settle)),
        ("perform_now", Box::new(|d| {
            let commands = mem::take(&mut d.waiting);
            d.perform_now(commands);
        })),
    ];
    for (name, path) in &paths {
        // The move waits; its answer goes through `update` and sets the time of the model.
        d.move_asked(&root.join("docs/notes/b.md"), &root.join("docs/notes/c.md"));
        d.passed += Duration::from_secs(5);
        path(&mut d);
        assert!(d.waiting().is_empty(), "{name} did the commands that waited");
        assert_eq!(model_now(&d), at, "{name} answers at the time of the last message, not of the clock");
    }
    let _ = fs::remove_dir_all(&root);
}

/// A request of the driver with no key, by its name.
type Request<'a> = (&'a str, Box<dyn Fn(&mut Driver) + 'a>);

// CORE-3, COMP-5 (decision D3 of #188): each request of the driver with no key comes to the core
// as a message of the child that owns the work, which passes it up to the root: only a message
// marks that the next draw sends `Frame` first, and the root does the work. `asks_now` and
// `move_asked` give their commands back, so they show the time of the message instead.
#[test]
fn the_requests_of_the_driver_come_as_messages() {
    let root = test_folder::temp("zendo-driver-requests");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(root.join("docs/notes/a.md"), "# A\n").unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let note = root.join("docs/notes/a.md");
    let requests: Vec<Request<'_>> = vec![
        ("open_file", Box::new(|d| d.open_file(note.clone()))),
        ("open_in_tab", Box::new(|d| d.open_in_tab(note.clone(), Some(1)))),
        ("save", Box::new(Driver::save)),
        ("reload", Box::new(Driver::reload)),
        ("scan_tree", Box::new(Driver::scan_tree)),
        ("load_structure", Box::new(Driver::load_structure)),
        ("sync_visit", Box::new(Driver::sync_visit)),
        ("end_visit", Box::new(Driver::end_visit)),
        ("toggle_tree", Box::new(Driver::toggle_tree)),
        ("focus_on", Box::new(|d| d.focus_on(app::Focus::Note))),
        ("open_find", Box::new(Driver::open_find)),
        ("open_panel", Box::new(Driver::open_panel)),
        ("switch_session", Box::new(|d| d.switch_session(1))),
        ("reader", Box::new(|d| d.reader(read::Msg::ToTop))),
        ("end_telemetry", Box::new(Driver::end_telemetry)),
        ("settle_quit", Box::new(|d| {
            let _ = d.settle_quit();
        })),
        ("quit", Box::new(Driver::quit)),
    ];
    for (name, request) in &requests {
        d.sent = false;
        request(&mut d);
        assert!(d.sent, "{name} came as a message");
    }
    assert_eq!(d.docs.library_view().current, Some(&note), "the note opened");
    assert_eq!(d.state.session, 1, "the chat shows agent session 1");
    // The steps whose commands the driver does not do come as messages too: a message has the
    // time that the driver gives it (MSG-3), and a step of the core alone leaves the time of the
    // model as it was.
    let (old, target) = (root.join("docs/notes/b.md"), root.join("docs/notes/c.md"));
    let asked: Vec<Request<'_>> = vec![
        ("asks_now", Box::new(|d| drop(d.asks_now()))),
        ("move_asked", Box::new(|d| d.move_asked(&old, &target))),
    ];
    d.freeze();
    for (name, request) in &asked {
        d.passed += Duration::from_secs(1);
        let at = d.now();
        d.went_to(at);
        request(&mut d);
        let model: &app::App = &d;
        assert_eq!(model.now.instant, at.instant, "{name} came as a message");
    }
    // The move that the core asks for waits, as while the runtime works on it.
    let moved = |c: &app::Cmd| matches!(c, app::Cmd::File(app::FileOp::Move { old: o, target: t, .. }) if *o == old && *t == target);
    assert!(d.waiting().iter().any(moved), "the move waits: {:?}", d.waiting());
    let _ = fs::remove_dir_all(&root);
}

// S81-84: before the first message of a test, a step of the driver goes at the time of the model,
// which the start of the driver gave it: a later message of the test at a time that it took after
// the start does not go before it.
#[test]
fn a_step_before_the_first_message_goes_at_the_start() {
    let root = test_folder::temp("zendo-driver-first-step");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let at = d.now();
    // The clock of the driver moves on with no message.
    d.passed += Duration::from_secs(1);
    d.toggle_tree();
    d.send_at(app::Msg::Tick, at);
    assert_eq!(d.last, Some(at.instant), "the message of the test went at its own time");
    let _ = fs::remove_dir_all(&root);
}

// CORE-3, TICKET-1: a message whose commands the executor still works on goes through `update`,
// and its commands wait until the next step of the driver: the file of an open waits for its read,
// and the next step reads it. A message of the status bar goes at the time of the steps.
#[test]
fn the_commands_of_a_waiting_message_wait_for_the_next_step() {
    let root = test_folder::temp("zendo-driver-waiting");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    for name in ["a", "b"] {
        fs::write(root.join(format!("docs/notes/{name}.md")), format!("# {name}\n")).unwrap();
    }
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let b = root.join("docs/notes/b.md");
    d.open_file(root.join("docs/notes/a.md"));
    d.sent = false;
    d.open_waiting(b.clone());
    assert!(d.sent, "it came as a message: the next draw sends `Frame` first");
    assert!(!d.waiting().is_empty(), "the read waits");
    assert_ne!(d.docs.library_view().current, Some(&b), "the file does not open before its read");
    d.settle();
    assert!(d.waiting().is_empty(), "the next step did the commands");
    assert_eq!(d.docs.library_view().current, Some(&b), "the file opened with its read");
    d.status_msg(status::Msg::Say("a message".into()));
    assert_eq!(d.status.view().said.as_deref(), Some("a message"), "the status bar shows it");
    let _ = fs::remove_dir_all(&root);
}

// CORE-3 (finding 1 of the critic of step 5 of #188): the probe of the critic. A test cannot make
// the editor start on, or hold, a forged text at a forged path and then save it: the driver
// refuses each message that only the core composes, and the save writes no file.
#[test]
fn a_forged_write_cannot_be_sent() {
    let root = test_folder::temp("zendo-driver-forged-write");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    let (path, text) = (root.join("docs/notes/forged.md"), "# Forged\n\nnot typed\n".to_string());
    let forged = [
        editor::Msg::StartOn { text: text.clone(), path: path.clone() },
        editor::Msg::Hold { path: path.clone(), text },
    ];
    for msg in forged {
        let sent = panic::catch_unwind(AssertUnwindSafe(|| d.editor(msg)));
        assert!(sent.is_err(), "the driver refuses the message");
    }
    d.save();
    assert!(!path.exists(), "no forged file");
    let _ = fs::remove_dir_all(&root);
}
