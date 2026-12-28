//! The background processes and the log of the agent in the group: a model and a message, and its
//! model, its commands and its out-messages (COMP-4), with no other component.
use super::{Agent, Cmd, Msg, Out, Said};
use crate::core::agent::background_work::background::{Bg, Msg as BgMsg};
use crate::core::agent::{LogLines, Scan};
use crate::core::shared::procs::Proc;
use crate::core::shared::{At, Item, LogFailure};
use crate::core::times;
use std::time::Duration;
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
    Msg::Work(BgMsg::LogFailed(failure()).into())
}

/// The group with the background process `pgid` in the thread `key`.
fn running(pgid: u32, key: &str, at: At) -> Agent {
    let mut g = Agent::default();
    let found = Bg {
        pgid,
        label: format!("job {pgid}"),
        started: at.instant,
        key: key.into(),
        stopping: None,
    };
    let outs = g.update(Msg::Work(BgMsg::Found(vec![found]).into()), at);
    assert!(outs.is_empty(), "{outs:?}");
    g
}

/// The words for the status bar among `outs`.
fn told(outs: &[Out]) -> Vec<&str> {
    fn words(o: &Out) -> Option<&str> {
        match o {
            Out::Processes(Said::Tell(text)) => Some(text.as_str()),
            _ => None,
        }
    }
    outs.iter().filter_map(words).collect()
}

// COMP-8, BG-3, COMMAND-8, FAIL-1, #354: the failure of the log of a stop goes to the log of the
// agent inside the group, which shows it once in a run: a second failure shows nothing new.
#[test]
fn the_group_gives_the_failure_of_a_stop_to_the_log() {
    let (mut g, at) = (Agent::default(), times::now());
    assert!(!g.log_failed());
    let first = g.update(stop_log_failed(), at);
    assert!(g.log_failed(), "the log keeps the failure of the run");
    assert_eq!(told(&first), [failure().words()], "{first:?}");
    assert_eq!(first.len(), 1, "{first:?}");
    let second = g.update(stop_log_failed(), at);
    assert!(second.is_empty(), "the second failure shows nothing new");
}

// COMP-8, TRUST-10, COMMAND-8, FAIL-1, #354: one broken log file shows once in a run: after the
// failure of the log of the start, the failure of the log of a stop shows nothing new.
#[test]
fn a_failure_of_the_start_hides_the_failure_of_a_stop() {
    let (mut g, at) = (Agent::default(), times::now());
    let start = g.update(Msg::from(LogLines::failed(failure())), at);
    assert_eq!(told(&start), [failure().words()]);
    assert!(g.update(stop_log_failed(), at).is_empty());
}

// COMP-4, COMP-6, BG-3, TRUST-10: the signal of a stop and the lines of the start go to the
// runtime as the commands of the group.
#[test]
fn the_stop_and_the_lines_of_the_start_ask_the_runtime() {
    let at = times::now();
    let mut g = running(7, "s0", at);
    let outs = g.update(Msg::stop_process(7), at);
    assert!(
        matches!(&outs[..], [Out::Ask(Cmd::Stop { pgid: 7, force: false, label })] if label == "job 7"),
        "{outs:?}"
    );
    let lines = vec!["zendo: trusted".to_string()];
    let outs = g.update(Msg::log_lines(lines.clone()), at);
    assert!(
        matches!(&outs[..], [Out::Ask(Cmd::Log(l))] if *l == lines),
        "{outs:?}"
    );
}

// COMP-6, BG-9: a stopped group that still runs 5 s after its stop gets the kill signal: the group
// gives the runtime the stop with `force`, as the background processes asked.
#[test]
fn a_stop_that_does_not_end_asks_the_runtime_for_the_kill() {
    let at = times::now();
    let mut g = running(7, "s0", at);
    g.update(Msg::stop_process(7), at);
    let later = times::at(at.instant + Duration::from_secs(5));
    let outs = g.update(Msg::from(Scan::scanned(1, Vec::new(), vec![7])), later);
    assert!(
        matches!(&outs[..], [Out::Ask(Cmd::Stop { pgid: 7, force: true, label })] if label == "job 7"),
        "{outs:?}"
    );
}

// COMP-4, BG-4, KEYMAP-11: while a background process runs, the first quit asks, and `ok` right
// after the question quits; with no process, the quit goes on.
#[test]
fn the_quit_asks_while_a_background_process_runs() {
    let at = times::now();
    let mut idle = Agent::default();
    let outs = idle.update(Msg::quit_processes(None), at);
    assert!(
        matches!(&outs[..], [Out::Processes(Said::MayQuit(true))]),
        "{outs:?}"
    );
    let mut g = running(7, "s0", at);
    let outs = g.update(Msg::quit_processes(Some("enter".into())), at);
    let text = "1 background process runs: quit again or enter stops it, esc leaves it running";
    assert!(
        matches!(&outs[..], [Out::Processes(Said::Flash(t)), Out::Processes(Said::MayQuit(false))] if t == text),
        "{outs:?}"
    );
    let outs = g.update(Msg::quit_answer(true, false), at);
    assert!(
        matches!(&outs[..], [Out::Processes(Said::Answered)]),
        "{outs:?}"
    );
}

// COMP-4, BG-1, BG-6, BG-11: a scan asks the parent to place its new group; the facts give the
// groups, the count of a thread, and the line, which the list opens under.
#[test]
fn a_scan_asks_to_place_and_the_facts_give_the_processes() {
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
    assert!(
        matches!(&outs[..], [Out::Processes(Said::Place(groups))] if *groups == [(10, at.instant)]),
        "the parent finds the thread by the process 10: {outs:?}"
    );
    assert!(!g.processes_run(), "a group runs only once it is placed");
    let outs = g.update(Msg::processes_placed(vec![Some("s0".into())]), at);
    assert!(outs.is_empty(), "{outs:?}");
    assert_eq!(g.process_groups(), [20]);
    assert_eq!((g.process_count("s0"), g.process_count("s1")), (1, 0));
    assert!(g.processes_run());
    assert_eq!(g.processes_height("s0"), 1);
    g.update(Msg::toggle_processes(), at);
    assert_eq!(g.processes_height("s0"), 2, "the open list adds a row");
}

// COMP-7, BG-8: a click on the name of a process puts its whole command in the chat of its thread
// inside the group: no line goes to the root.
#[test]
fn the_line_of_a_process_goes_to_its_thread_in_the_group() {
    let at = times::now();
    let mut g = running(7, "s0", at);
    let outs = g.update(Msg::show_process(7), times::at(testing::now()));
    assert!(
        outs.iter().all(|o| !matches!(o, Out::Processes(_))),
        "{outs:?}"
    );
    let thread = g.threads().get("s0").expect("the thread of the process");
    let line = thread.items.last();
    assert!(
        matches!(line, Some(Item::Info(text)) if text.contains("job 7")),
        "{line:?}"
    );
}

// BG-2: a scan skips the subtree of a terminal of the user: a command that runs under its shell is
// no background process, and the group places nothing; the same command under the agent is one.
#[test]
fn the_scans_skip_the_terminals_of_the_user() {
    use crate::core::agent::Scan;
    use crate::core::shared::session::{Fact, News, SLOTS, State, TermNews};
    use crate::text::terminal::shell;

    let at = times::now();
    let proc = |pid, ppid, args: &str| Proc {
        pid,
        ppid,
        pgid: pid,
        secs: 0,
        args: args.into(),
    };
    let scan = || {
        let procs = vec![proc(100, 1, "zsh"), proc(200, 100, "sh -c sleep 9")];
        Msg::from(Scan::scanned(1, procs, Vec::new()))
    };
    let placed = |outs: &[Out]| {
        outs.iter()
            .any(|o| matches!(o, Out::Processes(Said::Place(_))))
    };
    let mut free = Agent::default();
    assert!(
        placed(&free.update(scan(), at)),
        "under the agent it is one"
    );
    let mut g = Agent::default();
    g.update(Msg::term_open_shell(0, "/repo".into()), at);
    let mut facts: Vec<Option<Fact>> = vec![None; SLOTS];
    facts[shell(0)] = Some(Fact {
        state: State::Works,
        pid: Some(100),
        busy: true,
        pending: None,
        result: None,
    });
    let news = News {
        facts,
        ..News::default()
    };
    g.update(Msg::from(TermNews::Terms(Box::new(news))), at);
    let outs = g.update(scan(), at);
    assert!(!placed(&outs), "{outs:?}");
    assert!(g.process_groups().is_empty());
}

// COMP-7, BG-15, #94: a process that the user stopped ends: the group gives the note of the
// background processes to the thread of the process, and the next question of that thread takes
// it to the agent.
#[test]
fn the_next_question_tells_the_agent_of_a_stopped_process() {
    use crate::core::agent::connection::{self, link};
    use crate::core::shared::{Outgoing, agent};
    let at = times::now();
    let mut g = running(7, "s0", at);
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(Msg::Connection(connection::Msg::Link(start)), at);
    g.update(Msg::stop_process(7), at);
    g.update(Msg::from(Scan::scanned(1, Vec::new(), Vec::new())), at);
    let why = Outgoing {
        question: "why".into(),
        text: "why".into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
    };
    let outs = g.update(Msg::thread_send("s0".into(), why, None), at);
    let note =
        "The user stopped the background process `job 7` in zendo: it did not end by itself.";
    let text = format!("{note}\n\nwhy");
    assert!(
        outs.iter().any(|o| matches!(o, Out::LinkAsk(Cmd::Send(agent::Cmd::Prompt { key, text: t, .. })) if key == "s0" && *t == text)),
        "{outs:?}"
    );
}
