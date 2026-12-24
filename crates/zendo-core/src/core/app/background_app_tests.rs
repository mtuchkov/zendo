use super::{Duration, Item, SCAN_AFTER, Thread, exec_step, scan_wanted};
use crate::core::agent::background::ran;
use crate::core::shared::ToolUse;
use crate::core::shared::agent::ToolState;
use zendo_test_support::testing;

// BG-1, BG-7: the time of a process, as a line says it.
#[test]
fn the_time_of_a_process_reads_short() {
    assert_eq!(ran(Duration::from_secs(40)), "40 s");
    assert_eq!(ran(Duration::from_secs(14 * 60 + 5)), "14 min");
}

// BG-1: a command that a step runs now is not in the background; after the step it is.
#[test]
fn a_running_step_holds_its_command() {
    let now = testing::now();
    let mut t = Thread::default();
    let u = ToolUse {
        id: "b".into(),
        kind: "execute".into(),
        state: ToolState::Running,
        started: Some(now),
        ..Default::default()
    };
    t.push(
        Item::Tools {
            uses: vec![u],
            started: now,
            took: None,
        },
        now,
    );
    assert_eq!(exec_step(&t, now + Duration::from_secs(1), true), Some(now));
    t.items.change_last(
        |_| true,
        |it| {
            if let Item::Tools { uses, .. } = it {
                uses[0].state = ToolState::Done
            }
        },
    );
    assert_eq!(exec_step(&t, now + Duration::from_secs(1), true), None);
    assert_eq!(
        exec_step(&t, now + Duration::from_secs(1), false),
        Some(now),
        "the owner still finds the step"
    );
}

// BG-13, ADR 0023: zendo reads its process tree only while a command step runs, for `SCAN_AFTER`
// after the start of the last command step, or while a background process is in the line.
#[test]
fn the_tree_is_read_only_around_commands() {
    let now = testing::now();
    let idle = Thread::default();
    assert!(
        !scan_wanted([&idle], true, now),
        "no command, no background process"
    );
    assert!(
        scan_wanted([&idle], false, now),
        "a background process in the line"
    );
    let mut t = Thread::default();
    let u = ToolUse {
        id: "b".into(),
        kind: "execute".into(),
        state: ToolState::Done,
        started: Some(now),
        ..Default::default()
    };
    t.push(
        Item::Tools {
            uses: vec![u],
            started: now,
            took: None,
        },
        now,
    );
    assert!(
        scan_wanted([&t], true, now + Duration::from_secs(1)),
        "just after a command"
    );
    assert!(
        !scan_wanted([&t], true, now + SCAN_AFTER + Duration::from_secs(1)),
        "long after it"
    );
    t.items.change_last(
        |_| true,
        |it| {
            if let Item::Tools { uses, .. } = it {
                uses[0].state = ToolState::Running
            }
        },
    );
    assert!(
        scan_wanted([&t], true, now + SCAN_AFTER + Duration::from_secs(60)),
        "a command that runs"
    );
}

// BG-3, FAIL-1, COMMAND-8, #354: a refused stop whose line of the log fails: the refusal shows,
// and the failure of the log waits for it, so the user sees both.
#[test]
fn a_refused_stop_whose_log_fails_shows_both() {
    use super::{App, Commands};
    use crate::core::agent::background::Msg as BgMsg;
    use crate::core::app::leaving::leaving_msg;
    use crate::core::app::new::tests;
    use crate::core::screen::status::{self, FLASH};
    use crate::core::shared::LogFailure;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let refused = BgMsg::Refused {
        pgid: 1,
        label: "npm run dev".into(),
    };
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    leaving_msg(&mut app, &mut cmds, refused.into());
    leaving_msg(
        &mut app,
        &mut cmds,
        BgMsg::LogFailed(failure.clone()).into(),
    );
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    let text = "zendo did not stop npm run dev: its group 1 is not a background process";
    assert_eq!(said(&app), text, "the refusal stays in sight");
    let later = app.now.instant + FLASH + Duration::from_millis(1);
    app.status.update(status::Msg::Tick, later);
    assert_eq!(
        said(&app),
        failure.words(),
        "the failure of the log shows after it"
    );
}

// FAIL-1, COMMAND-8, COMP-3, #354: one broken log file shows once in a run: the failure of the
// log of the start shows, and the failure of the log of a stop, which the background processes
// pass up, shows nothing new.
#[test]
fn a_broken_log_shows_once_for_the_start_and_the_stops() {
    use super::{App, Commands};
    use crate::core::agent::agent_log;
    use crate::core::agent::background::Msg as BgMsg;
    use crate::core::app::leaving::leaving_msg;
    use crate::core::app::new::tests;
    use crate::core::screen::status::{self, FLASH};
    use crate::core::shared::LogFailure;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    leaving_msg(
        &mut app,
        &mut cmds,
        agent_log::Msg::Failed(failure.clone()).into(),
    );
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    assert_eq!(
        said(&app),
        failure.words(),
        "the failure of the start shows"
    );
    app.status
        .update(status::Msg::Say("one".into()), app.now.instant);
    leaving_msg(
        &mut app,
        &mut cmds,
        BgMsg::LogFailed(failure.clone()).into(),
    );
    let later = app.now.instant + FLASH + Duration::from_millis(1);
    app.status.update(status::Msg::Tick, later);
    assert_eq!(said(&app), "", "the failure of the stop shows nothing new");
}
