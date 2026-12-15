use super::ChatPane;
use crate::agent::Attachment;
use crate::core::app::{Commands, ComposerMsg, LinkMsg, Outgoing, chat_keys, events, info, session_key};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use crate::agent as crate_agent;
use crate::core::{agent as core_agent, images, transcript};
use crate::core::app::new::tests;
use crate::setup::state::InputDraft;

// CLAUDE-45: the drafts of the sessions go into the state and come back from it, with the chips,
// their contexts and their files.
#[test]
fn drafts_go_to_the_state_and_come_back() {
    let mut p = ChatPane::default();
    p.composer_mut(2).update(ComposerMsg::TypeStr("why ".into()));
    p.composer_mut(2).update(ComposerMsg::AddChip { base: "sel".into(), context: Some("> text".into()), attach: None, at_end: false });
    p.composer_mut(2).update(ComposerMsg::AddChip { base: "otes/b.md".into(), context: None, attach: Some(Attachment::File("/r/notes/b.md".into())), at_end: false });
    p.composer_mut(2).update(ComposerMsg::Context("Changes".into()));
    let drafts = p.drafts();
    assert_eq!(drafts.keys().copied().collect::<Vec<_>>(), [2], "only a session with something in it");
    let mut q = ChatPane::default();
    q.load(&drafts);
    let c = q.composer(2);
    assert_eq!(c.input().text(), "why ⟦sel⟧ ⟦otes/b.md⟧ ");
    assert_eq!(c.chips()[0].context.as_deref(), Some("> text"));
    assert!(matches!(&c.chips()[1].attach, Some(Attachment::File(f)) if f.ends_with("b.md")));
    assert!(c.has_context());
    assert_eq!(q.drafts(), drafts, "a load and a save give the same drafts");
}

// ADR 0011: the drafts go to the state 2 s after the last change, so a crash loses at most 2 s.
#[test]
fn the_drafts_are_due_two_seconds_after_the_last_change() {
    let mut p = ChatPane::default();
    let t0 = Instant::now();
    assert!(!p.due(t0), "nothing changed");
    p.composer_mut(0).update(ComposerMsg::TypeStr("a".into()));
    assert!(!p.due(t0));
    p.composer_mut(0).update(ComposerMsg::TypeStr("b".into()));
    assert!(!p.due(t0 + Duration::from_secs(1)), "a change starts the 2 s again");
    assert!(p.due(t0 + Duration::from_secs(3)));
    p.mark_saved();
    assert!(!p.due(t0 + Duration::from_secs(9)), "saved");
}

// CLAUDE-47: the queue of a thread goes back into the input of its session, and the name of a
// pasted image labels its chip in the session where the user pasted it, while another session is
// active.
#[test]
fn background_changes_go_to_the_input_of_their_session() {
    let mut a = tests::app();
    let mut cmds = Commands::default();
    let img = PathBuf::from("/tmp/zendo-test-paste.png");
    a.agent.update(core_agent::Msg::Input { session: 0, msg: ComposerMsg::AddChip { base: "Image #1".into(), context: None, attach: Some(Attachment::Image(img.clone())), at_end: false } }, a.now.instant);
    // A turn runs, so the next question waits in the queue.
    transcript::update(a.agent.threads_mut(), transcript::Msg::Send { key: session_key(0), out: Outgoing { question: "first".into(), text: String::new(), attach: Vec::new(), reads: Vec::new(), sent: None, command: false, n: 1, fresh: false }, known: None, now: a.now.instant });
    transcript::update(a.agent.threads_mut(), transcript::Msg::Ask { key: session_key(0), out: Outgoing { question: "queued".into(), text: String::new(), attach: Vec::new(), reads: Vec::new(), sent: None, command: false, n: 1, fresh: false } });
    a.state.session = 1;
    chat_keys::queue_to_input(&mut a, &mut cmds, &session_key(0));
    events::agent_msg(&mut a, &mut cmds, core_agent::Msg::Link(LinkMsg::Images(images::Msg::Answer { path: img.clone(), answer: "red car".into() })));
    assert_eq!(info::composer(&a).input().text(), "", "the active session does not change");
    let first = a.agent.chat().composer(0).input().text();
    assert!(first.contains("queued") && first.contains("⟦Image: red car⟧"), "{first}");
}

// CLAUDE-45: a draft that comes back at the start is the text that the user left, and opens no
// suggestion of the slash commands: `enter` sends it as it is (the review of S12 step 5, P14-7).
#[test]
fn a_draft_comes_back_without_suggestions() {
    let mut p = ChatPane::default();
    p.set_commands(vec![crate_agent::Command { name: "new".into(), description: "a new thread".into(), hint: None }]);
    let draft = InputDraft { text: "/ne".into(), ..Default::default() };
    p.load(&[(0, draft)].into());
    assert_eq!(p.composer(0).input().text(), "/ne");
    assert!(!p.composer(0).slash().open, "no suggestion opens by itself");
}
