use super::board_send;
use crate::agent;
use crate::core::app::ALL_KEY;
use crate::core::app::cmd::Cmd;
use crate::core::transcript::session_key;
use crate::core::app::side_chat::sides_msg;

/// The prompts and the forks that the commands send to the agent: `F` for a fork, else the text.
fn to_agent(cmds: &[Cmd]) -> Vec<String> {
    cmds.iter()
        .filter_map(|c| match c {
            Cmd::Agent(agent::Cmd::Fork { key, .. }) => Some(format!("F {key}")),
            Cmd::Agent(agent::Cmd::Prompt { text, .. }) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

// FORK-1, FORK-18: a message of the board that comes while the first question of an empty fork
// waits for its copy waits behind it: one fork of the thread goes, then the question of the user,
// then the message.
#[test]
fn a_board_message_waits_behind_the_first_question_of_a_fork() {
    let mut app = crate::core::app::new::tests::app();
    let fork = crate::board::ids::fork(0, 0);
    let key = crate::core::side_chats::fork_key(fork);
    let (_, mut sent) = crate::core::app::step::run(&mut app, |app, cmds| {
        let session = crate::core::transcript::Msg::Session { key: session_key(0), id: "p".into(), resumed: false };
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(session));
        sides_msg(app, cmds, crate::core::side_chats::Msg::OpenFork { session: 0, id: fork, show: true });
        crate::core::app::chat::ask(app, cmds, "the question of the user".into(), ALL_KEY.into());
        let m = crate::board::Msg { id: "m1".into(), repo: "r".into(), from: 0, to: Some(crate::board::inbox(fork)), kind: crate::board::Kind::Task, status: None, in_reply_to: None, reply_to: None, text: "rebase it".into() };
        board_send(app, cmds, fork, &[m]);
    });
    let copied = crate::agent::Event::Session { key: key.clone(), id: "f".into(), resumed: false };
    sent.extend(crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::events::on_agent(app, cmds, copied)).1);
    let ended = crate::agent::Event::TurnEnd { key: key.clone(), stop: "end_turn".into() };
    sent.extend(crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::events::on_agent(app, cmds, ended)).1);
    let asked = to_agent(&sent);
    assert_eq!(asked.len(), 3, "{asked:#?}");
    assert_eq!(asked[0], format!("F {key}"), "one fork");
    assert!(asked[1].contains("the question of the user") && asked[1].starts_with("You are now zendo session 0-0"), "{asked:#?}");
    assert!(asked[2].contains("rebase it"), "{asked:#?}");
}
