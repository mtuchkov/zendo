//! The messages of Claude Code and the ends of its sessions, in the order of one tick.
use super::*;
use crate::session::Message;

/// An app with the Claude session `id` kept for agent session 0, and its thread with a question.
fn kept(id: &str) -> App {
    let mut app = App::default();
    let mut cmds = crate::app::Commands::default();
    let key = session_key(0);
    app.state.set_session(&app.cfg.threads_key(), &key, id.into());
    let now = app.now.instant;
    crate::app::events::agent_msg(&mut app, &mut cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key, item: Item::User("q".into()), now }));
    app
}

// NAMES-1, NAMES-4: a `/clear` and the text of the new conversation in one tick: the text counts
// for the name of the new conversation.
#[test]
fn a_clear_and_its_text_in_one_tick_name_the_new_conversation() {
    let mut app = kept("s1");
    let mut cmds = crate::app::Commands::default();
    app.agent.cli.tick_told(vec![(0, Message::Session { id: "s2".into(), clear: true }), (0, Message::Text("the parser".into()))], vec![]);
    super::cli_tick(&mut app, &mut cmds);
    let t = app.agent.threads.get(&session_key(0)).expect("the thread");
    assert_eq!((t.name_from, t.items.len()), (1, 2), "the text comes after the start of the conversation");
}

// SESSIONS-13: a Claude session starts and its Claude Code session ends in one tick: the thread
// goes, and the chat opens the agent session again.
#[test]
fn a_start_and_an_end_in_one_tick_open_the_session_again() {
    let mut app = kept("s1");
    let mut cmds = crate::app::Commands::default();
    crate::app::events::agent_msg(&mut app, &mut cmds, crate::core::agent::Msg::View(crate::app::ViewMsg::Show));
    app.agent.cli.tick_told(vec![(0, Message::Session { id: "s3".into(), clear: false })], vec![0]);
    super::cli_tick(&mut app, &mut cmds);
    let t = app.agent.threads.get(&session_key(0)).expect("a new thread");
    assert!(t.opened && t.session.is_none(), "opened: {}, session: {:?}", t.opened, t.session);
}

// SESSIONS-12, COMP-7: a Claude Code session that ended goes at the agent too.
#[test]
fn an_ended_session_goes_at_the_agent() {
    let mut app = kept("s1");
    let mut cmds = crate::app::Commands::default();
    let start = crate::app::LinkMsg::Start { command: "agent".into(), env: Default::default(), root: "/r".into(), log: "/r/log".into(), now: app.now.instant };
    crate::app::events::agent_msg(&mut app, &mut cmds, crate::core::agent::Msg::Link(start));
    app.agent.link.take_out();
    app.agent.cli.tick_told(vec![], vec![0]);
    super::cli_tick(&mut app, &mut cmds);
    let forgot = app.agent.link.take_out().into_iter().any(|c| matches!(c, Cmd::Agent(agent::Cmd::Forget { key }) if key == session_key(0)));
    assert!(forgot, "the agent forgets the session");
}
