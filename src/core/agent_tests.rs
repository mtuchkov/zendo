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
