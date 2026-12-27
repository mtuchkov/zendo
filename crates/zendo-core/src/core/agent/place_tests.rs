//! The thread of a group of background processes and the scans of the process tree, in the agent
//! group (COMP-4, COMP-9).
use super::{SCAN_AFTER, exec_step, scan_wanted};
use crate::core::agent::background_work::background::Msg as BgMsg;
use crate::core::agent::{Agent, Msg, Out, Thread, Wish};
use crate::core::shared::Item;
use crate::core::shared::ToolUse;
use crate::core::shared::agent::ProcessesOut as Said;
use crate::core::shared::agent::ToolState;
use crate::core::shared::procs::Proc;
use crate::core::times;
use std::time::Duration;
use zendo_test_support::testing;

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

// COMP-9, BG-1: the agent group places a new group that no thread runs into the thread of the chat
// that the root gives: the processes count it there.
#[test]
fn a_group_that_no_thread_runs_goes_to_the_thread_of_the_chat() {
    let at = times::now();
    let mut g = Agent::default();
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
    let outs = g.update(Msg::Work(scan.into()), at);
    let Some(Out::Processes(Said::Place(groups))) = outs.into_iter().next() else {
        panic!("a place");
    };
    let place = Wish::Place {
        groups,
        fallback: "s2".into(),
    };
    g.update(Msg::Wish(place), at);
    assert_eq!((g.process_count("s2"), g.process_count("s0")), (1, 0));
}
