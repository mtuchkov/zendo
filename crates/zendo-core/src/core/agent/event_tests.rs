//! The events of the agent in the agent group, without the root (COMP-4, COMP-7): the group gives
//! each event to the child that owns it, and tells the root only what needs the root.
use super::super::{Agent, Cmd, Heard, Msg, Out};
use crate::core::agent::background_work as work;
use crate::core::agent::background_work::jobs::{self, RecapJob};
use crate::core::agent::connection::link;
use crate::core::agent::support;
use crate::core::agent::{connection, conversation::transcript};
use crate::core::app::session_key;
use crate::core::shared::agent::{
    Choice, Cmd as AgentCmd, DiffView, Event, ForkCmd, JobsOut, ToolInfo, ToolState, fork_key,
    side_key,
};
use crate::core::shared::{Item, RECAP_PREFIX};
use crate::core::times;
use crate::text::session_ids as ids;
use std::path::PathBuf;
use zendo_test_support::testing;

/// A group whose agent runs.
fn running() -> Agent {
    let mut g = Agent::default();
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(Msg::Connection(connection::Msg::Link(start)), times::now());
    g
}

/// The commands for the agent among the outs of the group.
fn agent_commands(outs: &[Out]) -> Vec<&AgentCmd> {
    outs.iter().filter_map(command).collect()
}

/// The command for the agent that the out carries, if any.
fn command(o: &Out) -> Option<&AgentCmd> {
    match o {
        Out::LinkAsk(Cmd::Send(c)) => Some(c),
        _ => None,
    }
}

/// A request for an edit, with a choice that allows it once and one that allows it always.
fn permission(key: &str) -> Event {
    let choice = |id: &str, always: bool| Choice {
        id: id.into(),
        name: id.into(),
        allow: true,
        always,
    };
    Event::Permission {
        key: key.into(),
        request: 7,
        title: "edit".into(),
        kind: "edit".into(),
        diffs: Vec::new(),
        choices: vec![choice("always", true), choice("once", false)],
    }
}

// ACT-2, CLAUDE-33, COMP-7, ADR 0008: an event of a thread is news of the thread and goes to the
// transcript; the agent may edit without a question, once; the agent tells its name to the link.
// None of them goes to the root.
#[test]
fn the_group_gives_an_event_of_a_thread_to_its_child() {
    let (mut g, now, key) = (running(), testing::now(), session_key(0));
    let text = Event::Text {
        key: key.clone(),
        text: "hello".into(),
    };
    assert!(g.update(Msg::from(text), times::at(now)).is_empty());
    assert!(g.threads().get(&key).is_some_and(|t| !t.items.is_empty()));
    let allowed = g.update(Msg::from(permission(&key)), times::at(now));
    assert!(
        matches!(agent_commands(&allowed)[..], [AgentCmd::Answer { request: 7, option: Some(o) }] if o == "once"),
        "{allowed:?}"
    );
    let ready = Event::Ready {
        agent: "claude".into(),
        can_load: false,
        can_image: true,
        can_fork: false,
    };
    assert!(g.update(Msg::from(ready), times::at(now)).is_empty());
    assert!(g.agent_ready() && g.takes_images());
}

// ADR 0008, COMP-7: the events of the throwaway session of a job stay in the group: its text goes
// to the job, a request gets no, and its end forgets the session and gives the job to the root.
#[test]
fn the_events_of_a_job_go_to_the_jobs() {
    let (mut g, now) = (running(), testing::now());
    let key = format!("{RECAP_PREFIX}a.md");
    let job = RecapJob {
        rel: "a.md".into(),
        ..Default::default()
    };
    g.update(
        Msg::Work(work::Msg::Jobs(jobs::Msg::Start {
            key: key.clone(),
            job: Box::new(job),
        })),
        times::at(now),
    );
    let text = Event::Text {
        key: key.clone(),
        text: "recap".into(),
    };
    assert!(g.update(Msg::from(text), times::at(now)).is_empty());
    let denied = g.update(Msg::from(permission(&key)), times::at(now));
    assert!(
        matches!(
            agent_commands(&denied)[..],
            [AgentCmd::Answer {
                request: 7,
                option: None
            }]
        ),
        "{denied:?}"
    );
    let end = Event::TurnEnd {
        key: key.clone(),
        stop: "end".into(),
    };
    let out = g.update(Msg::from(end), times::at(now));
    assert!(
        matches!(agent_commands(&out)[..], [AgentCmd::Forget { key: k }] if *k == key),
        "{out:?}"
    );
    assert!(
        matches!(out.last(), Some(Out::Jobs(JobsOut::RecapKeep { text, .. })) if text == "recap"),
        "{out:?}"
    );
    assert!(g.threads().get(&key).is_none(), "no thread in the chat");
}

// HANDOFF-6, ASIDE-2, ASIDE-4: a late request of a turn that the chat ended gets no, and the end
// of that turn makes the thread take messages again; a late request of a closed side chat gets no.
#[test]
fn a_late_event_of_a_dropped_turn_or_a_closed_side_chat_gets_no() {
    let (mut g, now, key) = (running(), testing::now(), session_key(0));
    let late = transcript::Msg::Late { key: key.clone() };
    g.update(support::to_thread(late), times::at(now));
    assert!(g.threads().get(&key).is_some_and(|t| t.dropped));
    let denied = g.update(Msg::from(permission(&key)), times::at(now));
    assert!(matches!(
        agent_commands(&denied)[..],
        [AgentCmd::Answer { option: None, .. }]
    ));
    let end = Event::TurnEnd {
        key: key.clone(),
        stop: "end".into(),
    };
    assert!(g.update(Msg::from(end), times::at(now)).is_empty());
    assert!(g.threads().get(&key).is_some_and(|t| !t.dropped));
    let side = Event::Question {
        key: side_key(0, 1),
        request: 9,
        questions: Vec::new(),
    };
    let replied = g.update(Msg::from(side), times::at(now));
    assert!(
        matches!(
            agent_commands(&replied)[..],
            [AgentCmd::Reply {
                request: 9,
                picks: None
            }]
        ),
        "{replied:?}"
    );
}

// COMP-3, COMMAND-7, CLAUDE-1: what needs the root goes up after the news of its thread: the end of
// a turn, the exit of the agent and a question that did not go.
#[test]
fn the_root_hears_the_events_that_need_it() {
    let (mut g, now, key) = (running(), testing::now(), session_key(0));
    let end = Event::TurnEnd {
        key: key.clone(),
        stop: "end".into(),
    };
    let out = g.update(Msg::from(end), times::at(now));
    assert!(
        matches!(&out[..], [Out::Heard(Heard::TurnEnd { key: k, stop })] if *k == key && stop == "end"),
        "{out:?}"
    );
    let exited = Event::Exited {
        text: "agent stopped".into(),
    };
    let out = g.update(Msg::from(exited), times::at(now));
    assert!(
        matches!(&out[..], [Out::Heard(Heard::Exited { text })] if text == "agent stopped"),
        "{out:?}"
    );
    let not_sent = Msg::from(super::super::NotSent::because(
        key.clone(),
        "no room".into(),
    ));
    let out = g.update(not_sent, times::at(now));
    // The thread says why first; the root takes the queue and ends the turn.
    assert!(
        matches!(&out[..], [
            Out::Heard(Heard::Error { key: Some(e), text }),
            Out::Heard(Heard::NotSent { key: k }),
        ] if *e == key && text.contains("(no room)") && *k == key),
        "{out:?}"
    );
}

// CLAUDE-84, COMP-4: a session that started without the start instructions shows one line in its
// thread that names the file; the root hears nothing of it. A new session goes up with whether it
// resumed, for the line of the old name (CLAUDE-85).
#[test]
fn a_session_without_the_start_instructions_says_so_in_its_thread() {
    let (mut g, now, key) = (running(), testing::now(), session_key(0));
    let session = Event::Session {
        key: key.clone(),
        id: "s-1".into(),
        resumed: false,
    };
    let out = g.update(Msg::from(session), times::at(now));
    assert!(
        matches!(&out[..], [Out::Heard(Heard::Session { key: k, resumed: false })] if *k == key),
        "{out:?}"
    );
    let none = Event::NoInstructions { key: key.clone() };
    assert!(g.update(Msg::from(none), times::at(now)).is_empty());
    let items = g
        .threads()
        .get(&key)
        .map(|t| t.items.to_vec())
        .unwrap_or_default();
    let line = "this agent takes no start instructions, so it did not get \
                .zendo/instructions_on_session_start.md";
    assert!(
        matches!(&items[..], [Item::Info(t)] if t == line),
        "{items:?}"
    );
}

// ACT-6, ACT-8: a tool call shows its file from the root of the repository, and the first line of
// its error; the group knows the root from the start of the run.
#[test]
fn a_tool_call_shows_its_file_from_the_root() {
    let (now, key) = (testing::now(), session_key(0));
    let mut g = Agent {
        root: PathBuf::from("/r"),
        ..running()
    };
    let info = ToolInfo {
        place: Some("/r/docs/a.md".into()),
        error: Some("\n  no such file \nmore".into()),
        ..Default::default()
    };
    let tool = Event::Tool {
        key: key.clone(),
        id: "t1".into(),
        title: "read".into(),
        kind: "read".into(),
        state: ToolState::default(),
        info,
    };
    assert!(g.update(Msg::from(tool), times::at(now)).is_empty());
    let last = g.threads().get(&key).and_then(|t| t.items.last().cloned());
    let Some(Item::Tools { uses, .. }) = last else {
        panic!("no tool in the thread: {last:?}");
    };
    assert_eq!(uses[0].info.place.as_deref(), Some("docs/a.md"));
    assert_eq!(uses[0].info.error.as_deref(), Some("no such file"));
}

// FORK-10: a fork asks for each edit, and the runtime tells whether the edit stays in the worktree
// of the fork: the question names the files and the worktree from the root of the repository.
#[test]
fn a_fork_asks_whether_its_edit_stays_in_its_worktree() {
    let now = testing::now();
    let mut g = Agent {
        root: PathBuf::from("/r"),
        ..running()
    };
    let id = ids::fork(1, 2);
    let edit = Event::Permission {
        key: fork_key(id),
        request: 4,
        title: "edit".into(),
        kind: "edit".into(),
        diffs: vec![DiffView {
            path: "docs/a.md".into(),
            old: None,
            new: "text".into(),
        }],
        choices: Vec::new(),
    };
    let out = g.update(Msg::from(edit), times::at(now));
    let tree = PathBuf::from("/r/.worktrees").join(ids::show(id));
    assert!(
        matches!(&out[..], [Out::Ask(Cmd::Forks(ForkCmd::Edit(e)))] if e.tree == tree && e.paths == [PathBuf::from("/r/docs/a.md")] && !e.blind && e.request == 4),
        "{out:?}"
    );
}
