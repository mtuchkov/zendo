//! The start of the driver of the tests, and its quit with a terminal.
use super::Driver;
use super::steps::Terminal;
use crate::atomic;
use crate::core::agent;
use crate::core::app;
use crate::core::app::SafeCmd;
use crate::core::app::query;
use crate::core::app::testing;
use crate::core::app::{Task, fit};
use crate::core::docs::editor::{self, read};
use crate::core::docs::library;
use crate::core::docs::writes;
use crate::core::screen::pointer as core_pointer;
use crate::core::screen::{status, tips};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use crate::setup::config;
use crate::setup::state;
use crate::text::terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer;
use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, mem, thread};
use zendo_test_support::test_folder;
use zendo_test_support::test_folder::make_repo;
use zendo_test_support::testing::waits;

// WRITE-17, A3R-82, A3R-92: the driver of the tests reads the config and the keymap file at its start under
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
    let config = || app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: config_file.clone(),
        programs: Default::default(),
    };
    let locks = super::Context::new(root.clone()).locks;
    // A second zendo holds `file` halfway through a write while a driver starts.
    let held_while_start = |file: &Path, partial: &str| {
        let held = atomic::lock(&locks, file).unwrap();
        let whole = fs::read(file).unwrap();
        fs::write(atomic::backup_for(file), &whole).unwrap();
        fs::write(file, partial).unwrap();
        let problems = query::key_help(&Driver::new(config()).unwrap())
            .problems()
            .to_vec();
        fs::write(file, &whole).unwrap();
        fs::remove_file(atomic::backup_for(file)).unwrap();
        drop(held);
        problems
    };
    let problems = held_while_start(&keymap, "[read]\nas");
    assert!(
        problems
            .iter()
            .any(|p| p.contains("a second zendo writes it now")),
        "the keymap is held: {problems:?}"
    );
    let _ = held_while_start(&config_file, "keym");
    let path = config_file.display().to_string();
    assert!(
        config::held_notices().iter().any(|n| n.contains(&path)),
        "the config is held"
    );
    let _ = fs::remove_dir_all(&root);
}

// S81-60: a frozen clock of the driver stands still while the machine runs; only `pass` moves it.
#[test]
fn a_frozen_clock_moves_only_when_the_test_lets_time_pass() {
    let root = test_folder::temp("zendo-driver-frozen");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        agent_env: Default::default(),
        offline: true,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    };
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
    assert!(
        super::Context::new(root.clone()).global_ignore,
        "the program"
    );
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    assert!(
        !Driver::new(config).unwrap().context.global_ignore,
        "the driver of the tests"
    );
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
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.send(app::Msg::Resize {
        width: 100,
        height: 30,
    });
    let at = d.now();
    let shown = |d: &Driver| {
        let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| drop(fit::draw(d, f, at, &d.decor().lock().unwrap())))
            .unwrap();
        let screen: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(buffer::Cell::symbol)
            .collect();
        (screen, query::status(d).view(), query::status(d).ends_at())
    };
    let before = shown(&d);
    let ticket = app::Latest::<()>::default().start().0;
    d.perform(
        vec![app::Cmd::Safe(SafeCmd::Cancel(Task::Preview, ticket))],
        at,
    );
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
    let programs = app::Programs {
        shell: Some("/bin/sh".into()),
        home: Some(root.clone()),
        ..Default::default()
    };
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        programs,
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    let n = terminal::shell(0);
    d.open_shell(0, &root);
    waits::wait_until("the shell runs", || {
        d.poll_terminals();
        query::agent(&d).slot_runs(n)
    });
    let gate = d.services.looks_gate(n).expect("the terminal of the shell");
    let held = gate.lock().unwrap();
    // The command prints only after the shell gave its group the terminal: when its output is on
    // the screen, the command runs in the foreground of the terminal.
    d.term_write(n, b"sh -c 'echo started-$((6*7)); exec cat >/dev/null'\r");
    waits::wait_until_telling(
        "the output of the command",
        || d.terminal_text(n).contains("started-42"),
        || d.terminal_text(n),
    );
    d.on_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
    let quits = d.settle_quit();
    drop(held);
    let said = query::status(&d).view().said;
    d.stop_all();
    let _ = fs::remove_dir_all(&root);
    assert!(!quits, "the quit asks while the command runs");
    assert!(
        said.as_deref().is_some_and(|s| s.contains("quit again")),
        "{said:?}"
    );
}

// CORE-3, COMP-5, MSG-8: the driver gives a message of the chat input to the core through
// `update`, wrapped by the root and the agent group: the text goes into the input of the active
// session, and leaves it. Only a message marks that the next draw sends `Frame` first, as the loop
// does. `tea_runtime_past_update` of the app graph checks that the driver names no function of the
// core for it.
#[test]
fn the_messages_of_the_driver_go_through_update() {
    let root = test_folder::temp("zendo-driver-sends");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.sent = false;
    let () = d.composer(|n| agent::Msg::input_type(n, "a question".into()));
    assert!(
        d.sent,
        "the text came as a message: the next draw sends `Frame` first"
    );
    assert_eq!(
        query::agent(&d).input_text(app::side_info::input_slot(&d)),
        "a question",
        "the input has the text"
    );
    d.composer(agent::Msg::input_take_text);
    assert!(
        query::agent(&d).input_blank(app::side_info::input_slot(&d)),
        "the text left the input"
    );
    let _ = fs::remove_dir_all(&root);
}

// MSG-8, CORE-3 (finding 6 of the critic of step 7 of #188, finding 4 of the critic of its fix): a
// world that a test arranges is corrected by one message that changes nothing, which marks that
// the next draw sends `Frame` first, as each message does; a message of `commands_of` corrects it
// too, and then nothing is arranged and no command waits, which is all that a settle corrects.
#[test]
fn an_arranged_world_is_corrected_by_one_message() {
    let root = test_folder::temp("zendo-driver-arranged");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.sent = false;
    d.arrange(|_| ());
    d.settle();
    assert!(
        d.sent && !d.arranged,
        "the correction is a message: the next draw sends `Frame` first"
    );
    d.arrange(|_| ());
    drop(d.asks_now());
    assert!(
        !d.arranged,
        "the message of `commands_of` corrected the world"
    );
    assert!(
        d.waiting().is_empty(),
        "no second correction: a settle has nothing to do"
    );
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
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let start = d.now();
    d.send_at(app::Msg::Tick, start);
    // The clock of the driver moves on with no message.
    d.passed += Duration::from_secs(1);
    d.composer(|n| agent::Msg::input_type(n, "a question".into()));
    let mut later = start;
    later.instant += Duration::from_millis(100);
    d.send_at(app::Msg::Tick, later);
    assert_eq!(
        d.last,
        Some(later.instant),
        "the message of the test went at its own time"
    );
    let _ = fs::remove_dir_all(&root);
}

// S81-84, MSG-3: the time of the model does not go back. A draw after the clock moved on does the
// commands of a message that the driver did not do at the time of the draw, and their answers
// set the time of the model there: a message of a step after them goes no earlier.
#[test]
fn a_message_after_a_step_of_the_driver_does_not_take_the_time_back() {
    let root = test_folder::temp("zendo-driver-step-answers");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    let model_now = |d: &Driver| -> Instant { query::now(d).instant };
    d.freeze();
    d.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    term.draw(|f| d.draw(f)).unwrap();
    let start = model_now(&d);
    // The core asks for a move: its commands wait, as while the runtime works on them.
    move_waits(
        &mut d,
        &root.join("docs/notes/b.md"),
        &root.join("docs/notes/c.md"),
    );
    // The clock of the driver moves on with no message, and the next draw does the commands.
    d.passed += Duration::from_secs(5);
    term.draw(|f| d.draw(f)).unwrap();
    let after_draw = model_now(&d);
    assert!(
        after_draw > start,
        "the answer of the move came at the time of the draw"
    );
    d.tips_msg(tips::Msg::Ok);
    assert!(
        model_now(&d) >= after_draw,
        "the time of the model went back {:?}",
        after_draw - model_now(&d)
    );
    let _ = fs::remove_dir_all(&root);
}

// S81-84, MSG-3: a settle and the commands of `perform_now` take no time:
// the answers to their commands go at the time of the last message, also when the clock of the
// driver moved on in between.
#[test]
fn the_steps_of_the_driver_answer_at_the_time_of_the_last_message() {
    let root = test_folder::temp("zendo-driver-step-paths");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    let model_now = |d: &Driver| -> Instant { query::now(d).instant };
    d.freeze();
    d.on_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    let at = model_now(&d);
    let paths: Vec<Request<'_>> = vec![
        ("settle", Box::new(Driver::settle)),
        (
            "perform_now",
            Box::new(|d| {
                let commands = mem::take(&mut d.waiting);
                d.perform_now(commands);
            }),
        ),
    ];
    for (name, path) in &paths {
        // The move waits; its answer goes through `update` and sets the time of the model.
        move_waits(
            &mut d,
            &root.join("docs/notes/b.md"),
            &root.join("docs/notes/c.md"),
        );
        d.passed += Duration::from_secs(5);
        path(&mut d);
        assert!(
            d.waiting().is_empty(),
            "{name} did the commands that waited"
        );
        assert_eq!(
            model_now(&d),
            at,
            "{name} answers at the time of the last message, not of the clock"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// The core moves `old` to `target`, as the title of a closed float does (FLOAT-20): a step that
/// only a unit test takes (`app::testing::move_as_title`). Its commands wait until the next step,
/// as while the runtime works on them.
fn move_waits(d: &mut Driver, old: &Path, target: &Path) {
    let at = d.step_time();
    d.went_to(at);
    (d.touched, d.arranged) = (true, false);
    let commands = testing::move_as_title(&mut d.app, old, target, at);
    d.waiting.extend(commands);
}

/// A request of the driver with no key, by its name.
type Request<'a> = (&'a str, Box<dyn Fn(&mut Driver) + 'a>);

/// The requests of the driver with no key whose commands the driver does, on the note `note`.
fn requests(note: &Path) -> Vec<Request<'_>> {
    vec![
        ("open_file", Box::new(|d| d.open_file(note.to_path_buf()))),
        (
            "open_in_tab",
            Box::new(|d| d.open_in_tab(note.to_path_buf(), Some(1))),
        ),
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
        (
            "settle_quit",
            Box::new(|d| {
                let _ = d.settle_quit();
            }),
        ),
        ("quit", Box::new(Driver::quit)),
    ]
}

// CORE-3, COMP-5 (decision D3 of #188): each request of the driver with no key comes to the core
// as a message of the child that owns the work, which passes it up to the root: only a message
// marks that the next draw sends `Frame` first, and the root does the work. `asks_now` gives its
// commands back, and the commands of a move wait, so they show the time of the message instead.
#[test]
fn the_requests_of_the_driver_come_as_messages() {
    let (root, mut d) = on_notes("zendo-driver-requests", &[("a.md", "# A\n")]);
    let note = root.join("docs/notes/a.md");
    for (name, request) in &requests(&note) {
        d.sent = false;
        request(&mut d);
        assert!(d.sent, "{name} came as a message");
    }
    assert_eq!(
        query::docs(&d).library_view().current,
        Some(&note),
        "the note opened"
    );
    assert_eq!(
        query::state(&d).session,
        1,
        "the chat shows agent session 1"
    );
    // The steps whose commands the driver does not do come as messages too: a message has the
    // time that the driver gives it (MSG-3).
    let (old, target) = (root.join("docs/notes/b.md"), root.join("docs/notes/c.md"));
    let asked: Vec<Request<'_>> = vec![
        ("asks_now", Box::new(|d| drop(d.asks_now()))),
        ("move_waits", Box::new(|d| move_waits(d, &old, &target))),
    ];
    d.freeze();
    for (name, request) in &asked {
        d.passed += Duration::from_secs(1);
        let at = d.now();
        d.went_to(at);
        request(&mut d);
        assert_eq!(
            query::now(&d).instant,
            at.instant,
            "{name} came as a message"
        );
    }
    // The move that the core asks for waits, as while the runtime works on it.
    let moved = |c: &app::Cmd| matches!(c, app::Cmd::File(app::FileOp::Move { old: o, target: t, .. }) if *o == old && *t == target);
    assert!(
        d.waiting().iter().any(moved),
        "the move waits: {:?}",
        d.waiting()
    );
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
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let at = d.now();
    // The clock of the driver moves on with no message.
    d.passed += Duration::from_secs(1);
    d.toggle_tree();
    d.send_at(app::Msg::Tick, at);
    assert_eq!(
        d.last,
        Some(at.instant),
        "the message of the test went at its own time"
    );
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
        fs::write(
            root.join(format!("docs/notes/{name}.md")),
            format!("# {name}\n"),
        )
        .unwrap();
    }
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    let b = root.join("docs/notes/b.md");
    d.open_file(root.join("docs/notes/a.md"));
    d.sent = false;
    d.open_waiting(b.clone());
    assert!(
        d.sent,
        "it came as a message: the next draw sends `Frame` first"
    );
    assert!(!d.waiting().is_empty(), "the read waits");
    assert_ne!(
        query::docs(&d).library_view().current,
        Some(&b),
        "the file does not open before its read"
    );
    d.settle();
    assert!(d.waiting().is_empty(), "the next step did the commands");
    assert_eq!(
        query::docs(&d).library_view().current,
        Some(&b),
        "the file opened with its read"
    );
    d.status_msg(status::Msg::Say("a message".into()));
    assert_eq!(
        query::status(&d).view().said.as_deref(),
        Some("a message"),
        "the status bar shows it"
    );
    let _ = fs::remove_dir_all(&root);
}

// CORE-3 (finding 1 of the critics of step 5 of #188, findings 1 and 2 of the critic of its fix):
// the probes of the critics. A test cannot make the editor start on, or hold, a forged text at a
// forged path, set a title or a line that it did not type, or put a text in read mode (Q2, Q3),
// and then save it: the driver refuses each message that only the core composes, and the save
// changes no file, in read mode, on a note or on a file of code that the test opened. Nor can it
// give the file action of the tree a path of its own: a delete or a move of a file outside the
// repository (Q1, Q4) is refused, and the keys that would confirm it change no file.
#[test]
fn a_forged_write_cannot_be_sent() {
    let root = test_folder::temp("zendo-driver-forged-write");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    let (note, code) = (root.join("docs/notes/a.md"), root.join("src/forged.rs"));
    fs::write(&note, "# A\n\nfirst\n").unwrap();
    fs::write(&code, "fn main() {}\n").unwrap();
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    let (path, text) = (
        root.join("docs/notes/forged.md"),
        "# Forged\n\nnot typed\n".to_string(),
    );
    let forged = |text: &str| {
        [
            editor::Msg::StartOn {
                text: text.to_string(),
                path: path.clone(),
            },
            editor::Msg::Hold {
                path: path.clone(),
                text: text.to_string(),
            },
            editor::Msg::Retitle(text.to_string()),
            editor::Msg::Line {
                row: 2,
                text: "FORGED LINE".into(),
            },
            editor::Msg::TypeStr(text.to_string()),
        ]
    };
    let refused = |d: &mut Driver, text: &str| {
        for msg in forged(text) {
            let sent = panic::catch_unwind(AssertUnwindSafe(|| d.editor(msg)));
            assert!(sent.is_err(), "the driver refuses the message");
        }
        d.save();
    };
    refused(&mut d, &text);
    assert!(!path.exists(), "no forged file");
    d.open_file(note.clone());
    d.editor(editor::Msg::Cursor { row: 2, col: 0 });
    refused(&mut d, "FORGED ");
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "# A\n\nfirst\n",
        "the note keeps its text"
    );
    d.open_file(code.clone());
    refused(&mut d, "// forged\n");
    assert_eq!(
        fs::read_to_string(&code).unwrap(),
        "fn main() {}\n",
        "the file of code keeps its text"
    );
    forged_file_acts(&mut d, &root);
    let _ = fs::remove_dir_all(&root);
}

/// Q1 and Q4 of the critic: the file action of the tree on a file outside the repository `root`,
/// a delete confirmed with `y` and a move into `docs/notes` confirmed with `enter`.
fn forged_file_acts(d: &mut Driver, root: &Path) {
    let outside = root.with_file_name(format!(
        "{}-outside.md",
        root.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&outside, "outside\n").unwrap();
    let keys: [(char, &str); 2] = [('d', "y"), ('m', "docs/notes\n")];
    for (what, typed) in keys {
        let act = library::Msg::FileAct {
            rel: Some(outside.clone()),
            what,
            works: false,
            at: String::new(),
        };
        let sent = panic::catch_unwind(AssertUnwindSafe(|| d.files(act)));
        assert!(
            sent.is_err(),
            "the driver refuses a path of the test for `{what}`"
        );
        typed.chars().for_each(|c| {
            d.on_key(KeyEvent::new(
                if c == '\n' {
                    KeyCode::Enter
                } else {
                    KeyCode::Char(c)
                },
                KeyModifiers::NONE,
            ))
        });
        assert_eq!(
            fs::read_to_string(&outside).ok().as_deref(),
            Some("outside\n"),
            "the file outside stays after `{what}`"
        );
    }
    assert!(
        !root
            .join("docs/notes")
            .join(outside.file_name().unwrap())
            .exists(),
        "no file moved in"
    );
    let _ = fs::remove_file(&outside);
}

/// A driver on a repository of its own with the notes `files`, each a name in `docs/notes` and
/// its text.
fn on_notes(name: &str, files: &[(&str, &str)]) -> (PathBuf, Driver) {
    let root = test_folder::temp(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    for (file, text) in files {
        fs::write(root.join("docs/notes").join(file), text).unwrap();
    }
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: true,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    (root, Driver::new(config).unwrap())
}

/// The texts of the notes of `root`, by the name of their file.
fn note_texts(root: &Path) -> BTreeMap<String, String> {
    let texts = fs::read_dir(root.join("docs/notes")).unwrap().flatten();
    texts
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                fs::read_to_string(e.path()).unwrap(),
            )
        })
        .collect()
}

/// The keys of `text`, one after the other.
fn type_keys(d: &mut Driver, text: &str) {
    text.chars()
        .for_each(|c| d.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
}

// NOTE-35, WRITE-10, FLOAT-20 (S76-27): the core asked for the move of a note, and before the
// answer a new note gets the old name of that note and is saved: the moved note keeps its text,
// and the new note goes into a file of its own; nothing is lost. The move is a request that only a
// unit test sends: no key of the user makes the commands of a move of the core wait.
#[test]
fn a_new_note_at_the_name_of_a_waiting_move_loses_nothing() {
    let today = super::clock::now().today().format("%Y-%m-%d").to_string();
    let name = format!("{today}-plan.md");
    let (root, mut d) = on_notes(
        "zendo-driver-new-note-moving",
        &[(&name, "# Plan\n\nthe first plan\n")],
    );
    let moved = root.join(format!("docs/notes/{today}-the-first-plan.md"));
    d.editor(editor::Msg::WriteNew);
    d.focus_on(app::Focus::Note);
    type_keys(&mut d, "# Plan");
    d.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    type_keys(&mut d, "mine");
    // The move waits while the new note is saved; the runtime does the move first, then the
    // write, in the order of its lane.
    move_waits(&mut d, &root.join("docs/notes").join(&name), &moved);
    d.save();
    let texts = note_texts(&root);
    assert_eq!(
        fs::read_to_string(&moved).ok().as_deref(),
        Some("# Plan\n\nthe first plan\n"),
        "the moved note keeps its text: {texts:?}"
    );
    let mine: Vec<&String> = texts
        .iter()
        .filter(|(_, text)| text.contains("mine"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        mine.len(),
        1,
        "the new note is in a file of its own: {texts:?}"
    );
    assert_ne!(root.join("docs/notes").join(mine[0]), moved);
    let _ = fs::remove_dir_all(&root);
}

// FILES-13, NOTE-35 (S76-35): two moves of a note in one step, and the first is refused, as another
// program made a file under the second name after the last load: that file is not moved, and the
// note keeps its file.
#[test]
fn a_refused_move_takes_its_second_move_back_with_it() {
    let (root, mut d) = on_notes("zendo-driver-moves-refused", &[("a.md", "# A\n")]);
    let folder = root.join("docs/notes");
    fs::write(folder.join("b.md"), "# Foreign\n").unwrap();
    move_waits(&mut d, &folder.join("a.md"), &folder.join("b.md"));
    move_waits(&mut d, &folder.join("b.md"), &folder.join("c.md"));
    d.reload();
    let texts = note_texts(&root);
    assert_eq!(
        texts.get("a.md").map(String::as_str),
        Some("# A\n"),
        "{texts:?}"
    );
    assert_eq!(
        texts.get("b.md").map(String::as_str),
        Some("# Foreign\n"),
        "the file of the other program stays: {texts:?}"
    );
    assert!(!texts.contains_key("c.md"), "{texts:?}");
    let _ = fs::remove_dir_all(&root);
}

/// A driver on a git repository of its own with the files `files`, each a path from the root
/// and its text, with the document `docs/a.md` open. The chat shows: no question starts the agent.
fn on_repo(name: &str, files: &[(&str, &str)]) -> (PathBuf, Driver) {
    let root = test_folder::temp(name);
    let _ = fs::remove_dir_all(&root);
    make_repo(&root);
    for (file, text) in [("docs/a.md", "# A\n")].iter().chain(files) {
        fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        fs::write(root.join(file), text).unwrap();
    }
    let config = app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "true".into(),
        offline: false,
        user_config: root.join("zendo-config.toml"),
        ..Default::default()
    };
    let mut d = Driver::new(config).unwrap();
    d.open_file(root.join("docs/a.md"));
    d.focus_on(app::Focus::Note);
    d.tick();
    (root, d)
}

/// The rows of the screen of the driver at `width` × `height`.
fn rows(d: &mut Driver, (width, height): (u16, u16)) -> Vec<String> {
    let mut term = ratatui::Terminal::new(TestBackend::new(width, height)).unwrap();
    term.draw(|f| d.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

/// The rename of the folder `docs/f` of `root` to `docs/g`, as the question of the tree asks for
/// it: the key of the tree renames only a file (FILES-13), so only a unit test asks for it.
fn rename_folder(d: &mut Driver, root: &Path) {
    let (old, target) = (root.join("docs/f"), root.join("docs/g"));
    let op = app::FileOp::Move {
        old,
        target,
        done: Some("renamed"),
    };
    let at = d.step_time();
    d.went_to(at);
    (d.touched, d.arranged) = (true, false);
    let commands = testing::tree_file(&mut d.app, op, at);
    d.waiting.extend(commands);
    d.settle();
    d.tick();
}

// TABS-14, FIND-8 (B4B-223): a rename of a folder in zendo changes the paths of the tabs and of
// the recent files under it, as the editor follows its document; the state file has the new
// paths.
#[tokio::test]
async fn a_rename_of_a_folder_changes_the_paths_of_its_tabs() {
    let (root, mut d) = on_repo(
        "zendo-driver-folder-tabs",
        &[("docs/f/x.md", "# X\n"), ("docs/f/y.md", "# Y\n")],
    );
    let tabs = |d: &Driver| {
        app::note_tabs::tabs(d)
            .map(|t| {
                t.docs()
                    .iter()
                    .map(|doc| doc.path.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    for name in ["docs/f/x.md", "docs/f/y.md"] {
        d.open_in_tab(root.join(name), None);
        d.tick();
    }
    assert_eq!(tabs(&d), ["docs/a.md", "docs/f/x.md", "docs/f/y.md"]);
    rename_folder(&mut d, &root);
    assert!(
        root.join("docs/g/y.md").is_file(),
        "the folder has its new name"
    );
    assert_eq!(tabs(&d), ["docs/a.md", "docs/g/x.md", "docs/g/y.md"]);
    let recent: Vec<String> = query::state(&d)
        .recent
        .iter()
        .map(|o| o.path.clone())
        .collect();
    assert!(
        !recent.iter().any(|p| p.starts_with("docs/f/"))
            && recent.iter().any(|p| p == "docs/g/y.md"),
        "{recent:?}"
    );
    let saved = state::load(&root);
    let saved: Vec<String> = saved
        .session_tabs
        .get(&0)
        .map(|t| t.docs.iter().map(|doc| doc.path.clone()).collect())
        .unwrap_or_default();
    assert_eq!(
        saved,
        ["docs/a.md", "docs/g/x.md", "docs/g/y.md"],
        "the state file has the new paths"
    );
    let _ = fs::remove_dir_all(&root);
}

// TOOLS-5: a rename of the folder of the selected document keeps the choice of the tool `open
// document`.
#[tokio::test]
async fn a_rename_of_the_folder_keeps_the_choice() {
    let (root, mut d) = on_repo(
        "zendo-driver-folder-choice",
        &[("docs/f/x.md", "# X\n\ntext\n")],
    );
    d.open_file(root.join("docs/f/x.md"));
    d.open_panel();
    d.focus_on(app::Focus::Claude);
    let tool = |d: &mut Driver| {
        rows(d, (160, 40))
            .into_iter()
            .find(|r| r.contains("open document"))
            .unwrap_or_default()
    };
    drop(rows(&mut d, (160, 40)));
    let r = d
        .screen()
        .doc_line()
        .expect("the tool `open document` under the chat input");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        d.on_mouse(MouseEvent {
            kind,
            column: r.x,
            row: r.y,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert!(
        tool(&mut d).contains("[x] open document"),
        "the tool is selected"
    );
    rename_folder(&mut d, &root);
    assert_eq!(
        query::docs(&d).library_view().current,
        Some(&root.join("docs/g/x.md")),
        "the moved document shows"
    );
    d.focus_on(app::Focus::Claude);
    assert!(
        tool(&mut d).contains("[x] open document"),
        "the folder rename keeps the choice"
    );
    let _ = fs::remove_dir_all(&root);
}

// FAIL-1, FAIL-4, FAIL-6 (#217, S71-24): an open of a note whose file a second zendo holds waits for the lock
// once, the wait of one read: the load that follows the open of an unknown file does not read the
// refused file again. The message names the file once (FAIL-6, S71-24). The pauses are steps of the
// test, not time.
#[tokio::test]
async fn a_busy_open_waits_for_the_lock_once() {
    let (root, mut d) = on_repo(
        "zendo-driver-busy-open-once",
        &[("docs/plan.md", "# Plan\n")],
    );
    let plan = root.join("docs/plan.md");
    let held = atomic::lock(&d.context.locks, &plan).unwrap();
    fs::write(atomic::backup_for(&plan), "# Plan\n").unwrap();
    waits::on_pause(|| true);
    let before = atomic::pauses();
    assert!(
        atomic::read(&d.context.locks, &plan).is_err(),
        "the read of the held file is busy"
    );
    let one_read = atomic::pauses() - before;
    assert!(one_read > 0, "the read waited");
    let before = atomic::pauses();
    d.open_file(plan);
    let said = query::status(&d).view().said.unwrap_or_default();
    assert_eq!(
        atomic::pauses() - before,
        one_read,
        "the open waited for the lock once"
    );
    assert_eq!(said.matches("plan.md").count(), 1, "{said}");
    drop(held);
    let _ = fs::remove_dir_all(&root);
}

// FAIL-1, FAIL-4 (#217, S71-27): a file outside the library that an open refused as busy asks for
// no load; when the second zendo ends its write, the look of the disk finds the file and the note
// is read and shows. The pauses are steps of the test, not time.
#[tokio::test]
async fn a_file_refused_as_busy_at_its_open_is_read_after_the_write() {
    let (root, mut d) = on_repo(
        "zendo-driver-busy-open-read",
        &[("docs/plan.md", "# Plan\n\nsecond\n")],
    );
    let plan = root.join("docs/plan.md");
    let held = atomic::lock(&d.context.locks, &plan).unwrap();
    let backup = atomic::backup_for(&plan);
    fs::write(&backup, "# Plan\n\nfirst\n").unwrap();
    waits::on_pause(|| true);
    d.open_file(plan.clone());
    assert!(
        query::docs(&d).library_view().refused.is_some(),
        "the open is refused as busy"
    );
    fs::remove_file(&backup).unwrap();
    drop(held);
    d.look();
    assert_eq!(
        query::docs(&d).body_of(&plan),
        Some("# Plan\n\nsecond\n"),
        "read after the write"
    );
    assert!(
        query::docs(&d).library_view().refused.is_none(),
        "the reason ended"
    );
    let _ = fs::remove_dir_all(&root);
}

// ADR 0043, COMP-6: the terminal of a test answers a command of the pointer with the message of
// the pointer, and the end of the writes of a path is the news of the writes; the loop of the
// driver wraps each once.
type Taken = Result<Option<core_pointer::Msg>, Box<app::Cmd>>;
const _: fn(&mut Terminal, app::Cmd) -> Taken = Terminal::take;
const _: fn(&mut Driver, &app::Cmd) -> Option<writes::News> = Driver::ended_of;
