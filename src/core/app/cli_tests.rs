//! The messages of Claude Code and the ends of its sessions, in the order of one tick.
use super::{App, Cmd, Item, agent, session_key};
use crate::core::app::new::tests;
use crate::core::app::{Commands, ViewMsg, events};
use crate::core::{agent as core_agent, link, terms_io, transcript};
use crate::session;
use crate::session::Message;

/// An app with the Claude session `id` kept for agent session 0, and its thread with a question.
fn kept(id: &str) -> App {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let key = session_key(0);
    app.state
        .set_session(&app.cfg.threads_key(), &key, id.into());
    let now = app.now.instant;
    events::agent_msg(
        &mut app,
        &mut cmds,
        core_agent::Msg::Transcript(transcript::Msg::Item {
            key,
            item: Item::User("q".into()),
            now,
        }),
    );
    app
}

/// What the runtime told in one tick: messages of Claude Code, and the slots that ended. The
/// root gives the news to the agent group, and the terminals tell the messages and the ends.
fn told(app: &mut App, cmds: &mut Commands, messages: Vec<(usize, Message)>, ended: Vec<usize>) {
    let news = session::News {
        facts: Vec::new(),
        ended,
        finished: Vec::new(),
        messages,
    };
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::from(terms_io::News::Terms(Box::new(news))),
    );
}

// NAMES-1, NAMES-4: a `/clear` and the text of the new conversation in one tick: the text counts
// for the name of the new conversation.
#[test]
fn a_clear_and_its_text_in_one_tick_name_the_new_conversation() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    told(
        &mut app,
        &mut cmds,
        vec![
            (
                0,
                Message::Session {
                    id: "s2".into(),
                    clear: true,
                },
            ),
            (0, Message::Text("the parser".into())),
        ],
        vec![],
    );
    let t = app
        .agent
        .threads()
        .get(&session_key(0))
        .expect("the thread");
    assert_eq!(
        (t.items.name_from(), t.items.len()),
        (1, 2),
        "the text comes after the start of the conversation"
    );
}

// SESSIONS-13: a Claude session starts and its Claude Code session ends in one tick: the thread
// goes, and the chat opens the agent session again.
#[test]
fn a_start_and_an_end_in_one_tick_open_the_session_again() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    events::agent_msg(&mut app, &mut cmds, core_agent::Msg::View(ViewMsg::Show));
    told(
        &mut app,
        &mut cmds,
        vec![(
            0,
            Message::Session {
                id: "s3".into(),
                clear: false,
            },
        )],
        vec![0],
    );
    let t = app
        .agent
        .threads()
        .get(&session_key(0))
        .expect("a new thread");
    assert!(
        t.opened && t.session.is_none(),
        "opened: {}, session: {:?}",
        t.opened,
        t.session
    );
}

// SESSIONS-12, COMP-7: a Claude Code session that ended goes at the agent too.
#[test]
fn an_ended_session_goes_at_the_agent() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    events::agent_msg(&mut app, &mut cmds, core_agent::Msg::Link(start));
    cmds.link.clear();
    told(&mut app, &mut cmds, vec![], vec![0]);
    let forgot = cmds
        .link
        .into_iter()
        .any(|c| matches!(c, Cmd::AgentGroup(core_agent::Cmd::Link(link::Cmd::Agent(agent::Cmd::Forget { key }))) if key == session_key(0)));
    assert!(forgot, "the agent forgets the session");
}
