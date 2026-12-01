//! The agent group without the root (COMP-4, COMP-7, COMP-8): the out-messages that one child
//! gives another stay in the group.
use super::*;
use crate::agent::Attachment;
use crate::core::{hold, images, transcript};
use std::time::Instant;

// COMP-7, CLAUDE-37, CLAUDE-38: the name of a pasted image goes from the link to the chip of the
// chat input, with no message to the root.
#[test]
fn the_name_of_an_image_reaches_its_chip_in_the_group() {
    let (mut g, path) = (Agent::default(), std::path::PathBuf::from("/tmp/a.png"));
    g.chat.composer_mut(0).add_chip("Image #1".into(), None, Some(Attachment::Image(path.clone())), false);
    let out = g.update(Msg::Link(crate::app::LinkMsg::Images(images::Msg::Answer { path, answer: "red car".into() })), Instant::now());
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(g.chat.composer_mut(0).chips()[0].label, "⟦Image: red car⟧");
}

// COMP-7, COMP-8, HANDOFF-3, HANDOFF-6, HANDOFF-11: a held turn that ends ends the hold; a stopped
// turn that does not end in time stops the thread, puts the queue back and starts Claude Code,
// then says so.
#[test]
fn the_waiting_view_and_the_transcript_talk_in_the_group() {
    let (mut g, t0) = (Agent::default(), Instant::now());
    let key = crate::app::session_key(0);
    g.hold = Some(hold::Hold { n: 0, pressed: t0, stopped: None });
    let out = g.update(Msg::Transcript(transcript::Msg::TurnEnd { key: key.clone(), stop: "end_turn".into(), held: true, now: crate::app::At { instant: t0, local: chrono::Local::now() } }), t0);
    assert!(matches!(&out[..], [Out::Reload, Out::StartCli { n: 0, stopped: false }]), "{out:?}");
    assert!(g.hold.is_none());
    g.hold = Some(hold::Hold { n: 0, pressed: t0, stopped: Some(t0) });
    g.threads.entry(&key).busy = Some(t0);
    let out = g.update(Msg::Hold(hold::Msg::Tick(t0 + std::time::Duration::from_secs(6))), t0);
    assert!(matches!(&out[..], [Out::StartCli { n: 0, stopped: true }, Out::Flash(_)]), "{out:?}");
    assert!(g.threads.get(&key).is_some_and(|t| t.busy.is_none() && t.dropped));
}

/// A group whose agent runs, and the commands for the agent that it gave.
fn running() -> Agent {
    let mut g = Agent::default();
    let start = crate::app::LinkMsg::Start { command: "agent".into(), env: Default::default(), root: "/r".into(), log: "/r/log".into(), now: Instant::now() };
    g.update(Msg::Link(start), Instant::now());
    g.link.take_out();
    g
}

fn agent_commands(g: &mut Agent) -> Vec<crate::agent::Cmd> {
    g.link.take_out().into_iter().filter_map(|c| if let crate::app::Cmd::Agent(c) = c { Some(c) } else { None }).collect()
}

/// A question of the agent, or of the board, with `request`, in the thread of session 0.
fn asked(g: &mut Agent, request: u64) {
    let q = crate::agent::Question { field: "f".into(), text: "which".into(), choices: vec![("1".into(), "one".into())], many: false, other: None };
    let item = crate::app::Item::Question(Box::new(crate::app::Ask::new(request, vec![q])));
    g.update(Msg::Transcript(transcript::Msg::Item { key: crate::app::session_key(0), item, now: Instant::now() }), Instant::now());
}

// COMP-7, ACT-4, BOARD-10: the answer to a question of the board goes to the board alone; the
// answer to a question of the agent goes to the agent.
#[test]
fn an_answer_goes_to_the_board_or_to_the_agent() {
    let mut g = running();
    let answer = |g: &mut Agent| g.update(Msg::Transcript(transcript::Msg::Choose { key: crate::app::session_key(0), choice: transcript::Choice::Answer(String::new()) }), Instant::now());
    asked(&mut g, crate::core::board_link::BOARD_REQUEST + 1);
    answer(&mut g);
    assert!(agent_commands(&mut g).is_empty(), "the board took it");
    asked(&mut g, 7);
    answer(&mut g);
    assert!(matches!(&agent_commands(&mut g)[..], [crate::agent::Cmd::Reply { request: 7, picks: Some(_) }]));
}

// COMP-7, HANDOFF-4, NAMES-12, CLAUDE-37: the hold stops the turn through the link; the name model
// is set before the prompt that names an image.
#[test]
fn the_group_asks_the_agent_in_order() {
    let (mut g, t0) = (running(), Instant::now());
    g.hold = Some(hold::Hold { n: 0, pressed: t0, stopped: None });
    g.update(Msg::Hold(hold::Msg::Again(t0)), t0);
    assert!(matches!(&agent_commands(&mut g)[..], [crate::agent::Cmd::Cancel { key }] if *key == crate::app::session_key(0)));
    let images = crate::app::LinkMsg::Ready { name: "claude".into(), images: true };
    g.update(Msg::Link(images), t0);
    g.update(Msg::Link(crate::app::LinkMsg::NameModel(Some("light".into()))), t0);
    g.update(Msg::Link(crate::app::LinkMsg::Images(images::Msg::Pasted { path: "/tmp/a.png".into(), api: false, sessions: true })), t0);
    assert!(matches!(&agent_commands(&mut g)[..], [crate::agent::Cmd::Model { model, .. }, crate::agent::Cmd::Prompt { .. }] if model == "light"));
}

// COMP-7, ADR 0008: the throwaway session of a job that ended goes at the agent, before the root
// gets the job.
#[test]
fn a_job_that_ended_forgets_its_session() {
    let mut g = running();
    let job = crate::app::RecapJob { rel: "a.md".into(), ..Default::default() };
    g.update(Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(job))), Instant::now());
    let out = g.update(Msg::Jobs(crate::core::jobs::Msg::Ended("(recap) a.md".into())), Instant::now());
    assert!(matches!(&out[..], [Out::Jobs(crate::core::jobs::Out::Ended { .. })]), "{out:?}");
    assert!(matches!(&agent_commands(&mut g)[..], [crate::agent::Cmd::Forget { key }] if key == "(recap) a.md"));
}
