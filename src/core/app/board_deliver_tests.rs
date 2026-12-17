use super::board_send;
use crate::core::app::cmd::Cmd;
use crate::core::app::new::tests;
use crate::core::app::side_chat::sides_msg;
use crate::core::app::{ALL_KEY, chat, events, step};
use crate::core::shared::agent;
use crate::core::shared::board;
use crate::core::transcript::session_key;
use crate::core::{agent as core_agent, link, side_chats, transcript};
use crate::text::session_ids as ids;

/// The prompts and the forks that the commands send to the agent: `F` for a fork, else the text.
fn to_agent(cmds: &[Cmd]) -> Vec<String> {
    cmds.iter()
        .filter_map(|c| match c {
            Cmd::Agent(core_agent::Cmd::Link(link::Cmd::Agent(agent::Cmd::Fork {
                key, ..
            }))) => Some(format!("F {key}")),
            Cmd::Agent(core_agent::Cmd::Link(link::Cmd::Agent(agent::Cmd::Prompt {
                text,
                ..
            }))) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

// FORK-1, FORK-18: a message of the board that comes while the first question of an empty fork
// waits for its copy waits behind it: one fork of the thread goes, then the question of the user,
// then the message.
#[test]
fn a_board_message_waits_behind_the_first_question_of_a_fork() {
    let mut app = tests::app();
    let fork = ids::fork(0, 0);
    let key = side_chats::fork_key(fork);
    let (_, mut sent) = step::run(&mut app, |app, cmds| {
        let session = transcript::Msg::Session {
            key: session_key(0),
            id: "p".into(),
            resumed: false,
        };
        events::agent_msg(app, cmds, core_agent::Msg::Transcript(session));
        sides_msg(
            app,
            cmds,
            side_chats::Msg::OpenFork {
                session: 0,
                id: fork,
                show: true,
            },
        );
        chat::ask(app, cmds, "the question of the user".into(), ALL_KEY.into());
        let m = board::Msg {
            id: "m1".into(),
            repo: "r".into(),
            from: 0,
            to: Some(ids::inbox(fork)),
            kind: board::Kind::Task,
            status: None,
            in_reply_to: None,
            reply_to: None,
            text: "rebase it".into(),
        };
        board_send(app, cmds, fork, &[m]);
    });
    let copied = agent::Event::Session {
        key: key.clone(),
        id: "f".into(),
        resumed: false,
    };
    sent.extend(
        step::run(&mut app, |app, cmds| {
            events::agent_msg(app, cmds, core_agent::Msg::Event(copied))
        })
        .1,
    );
    let ended = agent::Event::TurnEnd {
        key: key.clone(),
        stop: "end_turn".into(),
    };
    sent.extend(
        step::run(&mut app, |app, cmds| {
            events::agent_msg(app, cmds, core_agent::Msg::Event(ended))
        })
        .1,
    );
    let asked = to_agent(&sent);
    assert_eq!(asked.len(), 3, "{asked:#?}");
    assert_eq!(asked[0], format!("F {key}"), "one fork");
    assert!(
        asked[1].contains("the question of the user")
            && asked[1].starts_with("You are now zendo session 0-0"),
        "{asked:#?}"
    );
    assert!(asked[2].contains("rebase it"), "{asked:#?}");
}
