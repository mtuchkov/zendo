//! The leaving group alone: a model and a message, and its model, its commands and its
//! out-messages (COMP-4), with no other component.
use super::{Cmd, Leaving, Msg, Out};
use crate::core::agent::Bg;
use crate::core::agent::BgCmd;
use crate::core::agent::BgMsg;
use crate::core::agent::LogCmd;
use crate::core::agent::LogMsg;
use crate::core::shared::LogFailure;
use crate::core::shared::procs::Proc;
use std::time::Instant;
use zendo_test_support::testing;

/// The failure of a line of the log file of the tests.
fn failure() -> LogFailure {
    LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    }
}

/// The background processes did not write the line of a stop into the log.
fn stop_log_failed() -> Msg {
    BgMsg::LogFailed(failure()).into()
}

/// The group with the background process `pgid` in the thread `key`.
fn running(pgid: u32, key: &str, at: Instant) -> Leaving {
    let mut leaving = Leaving::default();
    let found = Bg {
        pgid,
        label: format!("job {pgid}"),
        started: at,
        key: key.into(),
        stopping: None,
    };
    leaving.update(BgMsg::Found(vec![found]).into(), at, &[]);
    leaving
}

// COMP-8, BG-3, COMMAND-8, FAIL-1, #354: the failure of the log of a stop goes to the log of the
// agent inside the group, which shows it once in a run: a second failure shows nothing new.
#[test]
fn the_group_gives_the_failure_of_a_stop_to_the_log() {
    let mut leaving = Leaving::default();
    let at = testing::now();
    assert_eq!(
        leaving.update(stop_log_failed(), at, &[]),
        [Out::Tell(failure().words())],
        "the log of the agent shows the failure"
    );
    assert_eq!(
        leaving.update(stop_log_failed(), at, &[]),
        [],
        "the second failure shows nothing new"
    );
}

// COMP-8, TRUST-10, COMMAND-8, FAIL-1, #354: one broken log file shows once in a run: after the
// failure of the log of the start, the failure of the log of a stop shows nothing new.
#[test]
fn a_failure_of_the_start_hides_the_failure_of_a_stop() {
    let mut leaving = Leaving::default();
    let at = testing::now();
    let start: Msg = LogMsg::Failed(failure()).into();
    assert_eq!(
        leaving.update(start, at, &[]),
        [Out::Tell(failure().words())]
    );
    assert_eq!(leaving.update(stop_log_failed(), at, &[]), []);
}

// COMP-4, COMP-6, BG-3, TRUST-10: the signal of a stop and the lines of the start go to the
// runtime as the commands of the group.
#[test]
fn the_stop_and_the_lines_of_the_start_ask_the_runtime() {
    let at = testing::now();
    let mut leaving = running(7, "s0", at);
    let stop = BgCmd::Stop {
        pgid: 7,
        force: false,
        label: "job 7".into(),
    };
    assert_eq!(
        leaving.update(Msg::stop(7), at, &[]),
        [Out::Ask(Cmd::Stop(stop))]
    );
    let lines = vec!["zendo: trusted".to_string()];
    assert_eq!(
        leaving.update(Msg::append(lines.clone()), at, &[]),
        [Out::Ask(Cmd::Log(LogCmd::Append(lines)))]
    );
}

// COMP-4, WRITE-7, CORE-3: the ending asks the parent for the steps of the quit and keeps what
// they decided, which the loop reads through the group.
#[test]
fn the_ending_asks_for_the_steps_of_the_quit_and_keeps_their_end() {
    let mut leaving = Leaving::default();
    let at = testing::now();
    assert_eq!(leaving.update(Msg::settle(), at, &[]), [Out::Settle]);
    assert!(!leaving.ends(), "no end before the steps decide");
    assert_eq!(leaving.update(Msg::settled(true), at, &[]), []);
    assert!(leaving.ends(), "the steps of the quit ended zendo");
    assert_eq!(leaving.update(Msg::settle(), at, &[]), [Out::Settle]);
    assert!(!leaving.ends(), "a new settle waits for its steps again");
}

// COMP-4, WRITE-7, RESP-9: the way out, the quit of a test and the end of the actions go out of
// the group to the parent.
#[test]
fn the_quits_of_the_ending_go_to_the_parent() {
    let mut leaving = Leaving::default();
    let at = testing::now();
    let mut outs = |msg| leaving.update(msg, at, &[]);
    assert_eq!(outs(Msg::way_out()), [Out::Quit { again: false }]);
    assert_eq!(outs(Msg::quit()), [Out::Quit { again: true }]);
    assert_eq!(outs(Msg::end_actions()), [Out::EndActions]);
}

// COMP-4, BG-4, KEYMAP-11: while a background process runs, the first quit asks, and `ok` right
// after the question quits; with no process, the quit goes on.
#[test]
fn the_quit_asks_while_a_background_process_runs() {
    let at = testing::now();
    let mut idle = Leaving::default();
    assert_eq!(
        idle.update(Msg::quit_processes(None), at, &[]),
        [Out::MayQuit(true)]
    );
    let mut leaving = running(7, "s0", at);
    let outs = leaving.update(Msg::quit_processes(Some("enter".into())), at, &[]);
    let text = "1 background process runs: quit again or enter stops it, esc leaves it running";
    assert_eq!(outs, [Out::Flash(text.into()), Out::MayQuit(false)]);
    assert_eq!(
        leaving.update(Msg::answer(true, false), at, &[]),
        [Out::Answered]
    );
}

// COMP-4, BG-1, BG-6, BG-11: a scan asks the parent to place its new group; the queries give the
// groups, the count of a thread, and the line, which the list opens under.
#[test]
fn a_scan_asks_to_place_and_the_queries_give_the_processes() {
    let at = testing::now();
    let mut leaving = Leaving::default();
    let proc = |pid, ppid, args: &str| Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args: args.into(),
    };
    let scan = BgMsg::Procs {
        me: 1,
        procs: vec![proc(10, 1, "agent"), proc(20, 10, "sh -c sleep 9")],
        exist: Vec::new(),
    };
    assert_eq!(
        leaving.update(scan.into(), at, &[]),
        [Out::Place(vec![(10, at)])],
        "the parent finds the thread by the process 10"
    );
    assert!(!leaving.runs(), "a group runs only once it is placed");
    assert_eq!(
        leaving.update(Msg::placed(vec![Some("s0".into())]), at, &[]),
        []
    );
    assert_eq!(leaving.pgids(), [20]);
    assert_eq!((leaving.count("s0"), leaving.count("s1")), (1, 0));
    assert!(leaving.runs());
    assert_eq!(leaving.height("s0"), 1);
    leaving.update(Msg::toggle_list(), at, &[]);
    assert_eq!(leaving.height("s0"), 2, "the open list adds a row");
}
