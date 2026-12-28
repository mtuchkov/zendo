//! The timers of the core (VIEW-11, SUB-3, ASYNC-2): the program sends a timer message only at
//! `next_wake`. Each test here runs the model as the program does, by its timers alone, and
//! waits for one timed change; a timer that is not in `wake::timers` never fires in the program,
//! and its test fails.
use crate::common;
use common::{app, ask_slow, repo};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{env, fs};
use zendo::core::app::query;
use zendo::core::app::wake::{SETTLE_EVERY, next_wake, timers};
use zendo::core::app::{App as Core, At, Cmd, Focus, Msg, Own, info, new, step};
use zendo::core::shared::library_io;
use zendo::core::shared::settings::Settings;
use zendo::core::shared::tree_io;
use zendo::core::{app as core_app, docs};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime;
use zendo::runtime::Driver;
use zendo::runtime::platform::clock;
use zendo::setup::state::load as load_state;

/// The time of the timer `name` of the model; a timer that is not in the list fails the test.
fn timer(core: &Core, name: &str) -> Option<Instant> {
    timers(core)
        .into_iter()
        .find(|(timer, _)| *timer == name)
        .unwrap_or_else(|| panic!("no timer {name} in `wake::timers`"))
        .1
}

fn later(at: At, millis: u64) -> At {
    clock::at(at.instant + Duration::from_millis(millis))
}

/// The loop of the program with no input: a timer message at each `next_wake`, until the timer
/// `name` has another time or is over. The commands of these steps, and the time of the last.
fn run_out(a: &mut Driver, name: &str) -> (Vec<Cmd>, Instant) {
    let due = timer(a, name).unwrap_or_else(|| panic!("the timer {name} does not run"));
    let (mut commands, mut last) = (Vec::new(), query::now(a).instant);
    for _ in 0..50 {
        let Some(wake) = next_wake(a).filter(|_| timer(a, name) == Some(due)) else {
            break;
        };
        assert!(
            wake <= due.max(last) + Duration::from_millis(1),
            "the next wake, {:?} from now, is after the timer {name}",
            wake.saturating_duration_since(last)
        );
        last = wake.max(last);
        commands.extend(a.commands_of(Msg::Tick, clock::at(last)));
    }
    assert_ne!(
        timer(a, name),
        Some(due),
        "the wakes of the model did not end the timer {name}"
    );
    (commands, last)
}

fn chat_app(name: &str) -> (PathBuf, Driver) {
    let root = repo(name, &[("docs/notes/2026-11-18-a.md", "# A\n\nfirst\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    (root, a)
}

/// Each timer of `wake::timers` with the test that waits for its wake
/// (`each_timer_has_a_test_of_its_wake`).
const TESTED: [(&str, &str); 21] = [
    (
        "rewrap",
        "a_new_width_while_a_document_loads_wakes_for_its_wrap",
    ),
    (
        "settle",
        "the_steps_after_a_burst_of_messages_run_at_a_wake",
    ),
    (
        "edge",
        "a_drag_at_the_edge_scrolls_at_its_wakes (tests/chat/transcript_selection.rs)",
    ),
    (
        "flash",
        "the_core_waits_for_a_time_only_while_something_is_due (tests/sessions_term/core_messages.rs)",
    ),
    (
        "autosave",
        "the_core_waits_for_a_time_only_while_something_is_due (tests/sessions_term/core_messages.rs)",
    ),
    ("drafts", "a_draft_of_the_chat_is_saved_at_a_wake"),
    (
        "peek",
        "holding_m_and_u_shows_main_and_the_disk_until_the_key_goes_up (tests/tree_worktrees/worktree.rs)",
    ),
    ("tree", "a_tree_that_was_never_filled_is_scanned_at_a_wake"),
    (
        "worktree recap",
        "the_worktree_recap_refreshes_every_10_minutes_when_it_changed (tests/tree_worktrees/worktree.rs)",
    ),
    (
        "agent late",
        "an_agent_that_does_not_answer_is_late_at_a_wake",
    ),
    (
        "held input",
        "the_keys_do_not_wait_for_a_clipboard_that_gives_no_answer (tests/sessions_term/core_messages.rs)",
    ),
    (
        "tree hint",
        "the_end_of_the_view_hint_is_a_wake (tests/tree_worktrees/tree_views.rs)",
    ),
    ("quiet", "a_turn_with_no_news_wakes_when_it_gets_quiet"),
    (
        "status room",
        "a_quiet_turn_of_hours_keeps_its_time_whole_by_its_wakes (tests/sessions_term/activity.rs)",
    ),
    (
        "saving",
        "a_write_that_runs_shows_in_the_status_bar (tests/editor/write_conflicts.rs)",
    ),
    (
        "language server",
        "a_server_that_fails_starts_again_at_once_then_after_a_minute (tests/code_nav/language_servers.rs)",
    ),
    (
        "hover",
        "a_pause_on_a_name_shows_its_hover_and_a_move_hides_it (tests/code_nav/code_hover.rs)",
    ),
    (
        "occurrences",
        "the_occurrences_of_a_name_have_a_background (tests/code_nav/code_search.rs)",
    ),
    (
        "syntaxes",
        "the_question_waits_for_a_pause_of_the_keys (crates/zendo-core/src/core/app/syntax_question_tests.rs)",
    ),
    (
        "follow",
        "a_long_answer_scrolls_to_the_end_at_its_wakes (tests/chat/transcript_follow.rs)",
    ),
    (
        "steer answer",
        "an_unanswered_steer_is_held_by_zendo_after_its_time (crates/zendo-core/src/core/agent/conversation/transcript/steer_tests.rs)",
    ),
];

// VIEW-11: each timer has a test that waits for its wake. A new timer comes here with its test.
#[test]
fn each_timer_has_a_test_of_its_wake() {
    // These need a turn of the agent that runs: no test waits for their wake yet.
    let open = ["hold", "recap", "name"];
    let root = repo("wakes-list", &[]);
    let a = app(&root);
    let mut names: Vec<&str> = timers(&a).iter().map(|(name, _)| *name).collect();
    let mut listed: Vec<&str> = TESTED.iter().map(|(name, _)| *name).chain(open).collect();
    names.sort_unstable();
    listed.sort_unstable();
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        names, listed,
        "each timer of `wake::timers` is in the list of this test, with the test of its wake"
    );
}

// VIEW-11, ASYNC-2: messages that come in a burst run the steps that follow the state once; the
// model asks for a wake after the last one, and the wake runs them.
#[tokio::test]
async fn the_steps_after_a_burst_of_messages_run_at_a_wake() {
    let (root, mut a) = chat_app("wakes-settle");
    // The answers of the first commands are messages too: the model comes to rest first.
    let mut now = clock::now().instant;
    for _ in 0..20 {
        let Some(wake) = timer(&a, "settle") else {
            break;
        };
        now = wake.max(now);
        a.send_at(Msg::Tick, clock::at(now));
    }
    assert_eq!(timer(&a, "settle"), None, "a timer message runs the steps");
    a.send_at(Msg::Focus(true), clock::at(now + Duration::from_millis(10)));
    let due = timer(&a, "settle").expect("a message soon after the steps waits for the wake");
    assert!(
        due > now + Duration::from_millis(10) && due <= now + SETTLE_EVERY,
        "{:?}",
        due.saturating_duration_since(now)
    );
    run_out(&mut a, "settle");
    assert_eq!(timer(&a, "settle"), None);
    let _ = fs::remove_dir_all(&root);
}

// VIEW-11: a draft of the chat input is saved two seconds after its last change,
// with no key: the model asks for the wake.
#[tokio::test]
async fn a_draft_of_the_chat_is_saved_at_a_wake() {
    let (root, mut a) = chat_app("wakes-drafts");
    a.open_panel();
    a.focus_on(Focus::Claude);
    let typed = clock::now();
    a.send_at(
        Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        typed,
    );
    // The steps after the key see the draft; then its pause runs.
    for _ in 0..5 {
        if timer(&a, "drafts").is_some() {
            break;
        }
        let wake = next_wake(&a).expect("a wake for the steps after the key");
        a.send_at(Msg::Tick, clock::at(wake));
    }
    let (commands, at) = run_out(&mut a, "drafts");
    assert!(
        at.saturating_duration_since(typed.instant) >= Duration::from_secs(2),
        "after the pause of two seconds"
    );
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::Write {
                file: Own::State,
                ..
            }
        )),
        "the wake saves the draft: {commands:?}"
    );
    assert_eq!(timer(&a, "drafts"), None);
    let _ = fs::remove_dir_all(&root);
}

// VIEW-11, FILES-58: a tree that shows and was never filled is scanned at the next wake.
#[tokio::test]
async fn a_tree_that_was_never_filled_is_scanned_at_a_wake() {
    let (root, mut a) = chat_app("wakes-tree");
    // The start of the driver does its scan at once, so a tree that shows with no rows lasts only
    // while a scan runs, which the driver does not hold; the loaded state sets that moment.
    let mut state = load_state(&root);
    state.tree = true;
    let saved = core_app::Saved {
        state: Box::new(state),
        logs: Box::default(),
    };
    a.send_waiting(Msg::StateLoaded(saved));
    assert!(
        timer(&a, "tree").is_some(),
        "the tree shows and has no rows"
    );
    let (commands, _) = run_out(&mut a, "tree");
    assert!(
        commands
            .iter()
            .any(|c| matches!(c, Cmd::Docs(docs::Cmd::Tree(tree_io::Cmd::ScanTree(_))))),
        "the wake asks for the scan: {commands:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-11, DOC-14: a new width while a document loads asks for its wrap once the width stays:
// the model asks for the wake.
#[tokio::test]
async fn a_new_width_while_a_document_loads_wakes_for_its_wrap() {
    let root = repo(
        "wakes-rewrap",
        &[
            ("docs/a.md", "# A\n\ntext\n"),
            ("big/loads.md", "# Loads\n\ntext\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("docs/a.md"));
    a.tick();
    a.open_waiting(root.join("big/loads.md"));

    let resized = later(clock::at(query::now(&a).instant), 10);
    let _ = a.commands_of(
        Msg::Resize {
            width: 70,
            height: 30,
        },
        resized,
    );
    let due = timer(&a, "rewrap").expect("the new width waits");
    assert!(
        due > resized.instant && due < resized.instant + Duration::from_secs(1),
        "{:?}",
        due.saturating_duration_since(resized.instant)
    );
    let (commands, _) = run_out(&mut a, "rewrap");
    assert!(
        commands.iter().any(|c| matches!(
            c,
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { .. }))
        )),
        "the wake asks for the wrap: {commands:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-11, ZENDO-2: an agent that was asked for and does not tell its name is late after its
// time limit: the model asks for the wake, and the status bar says so.
#[test]
fn an_agent_that_does_not_answer_is_late_at_a_wake() {
    let root = env::temp_dir().join("zendo-wakes-no-such-repository");
    let config = core_app::Config {
        root: root.clone(),
        notes_dir: root.join("docs/notes"),
        agent: "no-such-agent".into(),
        user_config: root.join("config.toml"),
        ..Default::default()
    };
    let at = clock::now();
    let (mut core, _) = new::init(
        config,
        &Settings::default(),
        core_app::Machine::default(),
        at,
        runtime::terminal::app_identity(),
        true,
    );
    let due = timer(&core, "agent late").expect("the agent was asked for");
    assert!(
        due > at.instant + Duration::from_secs(59) && due < at.instant + Duration::from_secs(61),
        "{:?}",
        due.duration_since(at.instant)
    );
    let mut last = at.instant;
    for _ in 0..50 {
        let Some(wake) = next_wake(&core).filter(|_| timer(&core, "agent late").is_some()) else {
            break;
        };
        last = wake.max(last);
        step::update(&mut core, Msg::Tick, clock::at(last));
    }
    assert_eq!(
        timer(&core, "agent late"),
        None,
        "the wakes of the model reach the limit"
    );
    assert!(
        info::agent_late(&core),
        "the agent is late {:?} after its start",
        last.duration_since(at.instant)
    );
}

// VIEW-11, ACT-2 (S81-62): a turn that runs asks for a wake when it has had no news for a minute;
// at the wake its status line is laid again, and gives way to the time since the last news.
#[tokio::test]
async fn a_turn_with_no_news_wakes_when_it_gets_quiet() {
    let (root, mut a) = chat_app("wakes-quiet");
    a.open_panel();
    ask_slow(&mut a);
    let asked = query::agent(&a)
        .threads()
        .get(&info::key(&a))
        .and_then(|t| t.busy())
        .expect("the turn runs");
    let at = timer(&a, "quiet").expect("a wake when the turn gets quiet");
    assert!(
        at > asked + Duration::from_secs(59) && at <= asked + Duration::from_secs(61),
        "{:?}",
        at - asked
    );
    a.pass(Duration::from_secs(61));
    assert_eq!(timer(&a, "quiet"), None, "the turn is quiet: no more wake");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
