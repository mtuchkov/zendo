use super::{board_ask, board_held, board_send};
use crate::core::agent as core_agent;
use crate::core::agent::transcript::session_key;
use crate::core::agent::{side_chats, transcript};
use crate::core::app::cmd::Cmd;
use crate::core::app::new::tests;
use crate::core::app::new::tests::{fork_waits, with_fork};
use crate::core::app::side_chat::sides_msg;
use crate::core::app::{ALL_KEY, chat, events, step};
use crate::core::shared::agent;
use crate::core::shared::board;
use crate::text::session_ids as ids;

/// The prompts and the forks that the commands send to the agent: `F` for a fork, else the text.
fn to_agent(cmds: &[Cmd]) -> Vec<String> {
    cmds.iter()
        .filter_map(|c| match c {
            Cmd::Agent(c) => c.to_agent(),
            _ => None,
        })
        .filter_map(|c| match c {
            agent::Cmd::Fork { key, .. } => Some(format!("F {key}")),
            agent::Cmd::Prompt { text, .. } => Some(text.clone()),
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

/// A message of the board from `from` to `to`, a task with no target when `to` is none.
fn task(from: usize, to: Option<usize>) -> board::Msg {
    board::Msg {
        id: "m1".into(),
        repo: "r".into(),
        from,
        to: to.map(ids::inbox),
        kind: board::Kind::Task,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "rebase it".into(),
    }
}

// BOARD-10, ACT-11, ATTN-13, ASIDE-20: a task without a target of a fork asks the user in the chat
// of the fork; the user does not see the fork, so the button of its parent blinks, and the tab of
// the fork shows `!`. No bell: the kept default of the open point of ADR 0046 (whether a question
// of a fork rings), not a settled reading of ACT-11.
#[test]
fn a_task_without_a_target_of_a_hidden_fork_blinks_its_parent() {
    let (mut app, fork) = with_fork(1);
    step::run(&mut app, |app, cmds| {
        board_ask(app, cmds, 1 << 40, &task(fork, None));
    });
    assert!(fork_waits(&app, fork), "the tab of the fork shows `!`");
    assert_eq!(
        app.sound.attention().bells(),
        0,
        "the kept default: no bell"
    );
    assert!(
        app.sound.attention().fork_since(fork).is_some(),
        "the fork blinks through its parent"
    );
}

// BOARD-2, ATTN-13, ASIDE-20: a message of the board to a fork that the user does not see blinks
// the button of its parent, as a message to a session blinks its button. No bell, as for a
// session: its blink of a message of the board makes no call (`Msg::Blink`). No question of the
// agent waits, so the tab shows no `!` of ASIDE-20.
#[test]
fn a_board_message_to_a_hidden_fork_blinks_its_parent() {
    let (mut app, fork) = with_fork(1);
    step::run(&mut app, |app, cmds| {
        board_send(app, cmds, fork, &[task(1, Some(fork))]);
    });
    assert!(!fork_waits(&app, fork), "no question of the agent waits");
    assert_eq!(
        app.sound.attention().bells(),
        0,
        "no bell, as for a session"
    );
    assert!(
        app.sound.attention().fork_since(fork).is_some(),
        "the fork blinks through its parent"
    );
}

// BOARD-37, ATTN-13, ASIDE-20: the fuse holds the messages of a fork that the user does not see:
// its chat tells it, and the button of its parent blinks. No bell, as at the end of the answer of
// a fork, which rings nothing (ATTN-13). No question of the agent waits, so the tab shows no `!`
// of ASIDE-20; the `!` of BOARD-37 comes from the marks of the board, which
// `the_fuse_holds_a_chain_until_the_user_asks` checks.
#[test]
fn a_held_delivery_to_a_hidden_fork_blinks_its_parent() {
    let (mut app, fork) = with_fork(1);
    step::run(&mut app, |app, cmds| board_held(app, cmds, fork));
    assert!(!fork_waits(&app, fork), "no question of the agent waits");
    assert_eq!(
        app.sound.attention().bells(),
        0,
        "no bell, as at the end of a fork's answer"
    );
    assert!(
        app.sound.attention().fork_since(fork).is_some(),
        "the fork blinks through its parent"
    );
}

// BOARD-37, ATTN-1, ATTN-2: the fuse holds the messages of an agent session that the user does
// not see: it rings once and its button blinks, as at the end of a turn.
#[test]
fn a_held_delivery_to_a_hidden_session_rings_and_blinks() {
    let (mut app, _) = with_fork(1);
    step::run(&mut app, |app, cmds| board_held(app, cmds, 2));
    assert_eq!(app.sound.attention().bells(), 1, "one bell");
    assert!(
        app.sound.attention().since(2).is_some(),
        "the button blinks"
    );
}

// BOARD-2, BOARD-37, ATTN-13: a message of the board and a held delivery to a fork that the user
// sees blink nothing.
#[test]
fn a_board_message_or_a_held_delivery_to_a_seen_fork_does_not_blink() {
    let (mut app, fork) = with_fork(0);
    step::run(&mut app, |app, cmds| {
        let show = side_chats::Msg::Show {
            session: 0,
            key: Some(side_chats::fork_key(fork)),
        };
        sides_msg(app, cmds, show);
        board_send(app, cmds, fork, &[task(1, Some(fork))]);
        board_held(app, cmds, fork);
    });
    assert_eq!(
        (
            app.sound.attention().bells(),
            app.sound.attention().blinking()
        ),
        (0, false),
        "the user sees the fork"
    );
}

/// A task of the board from session 0 to session `r`.
fn task_to(r: usize) -> board::Msg {
    board::Msg {
        id: format!("t{r}"),
        repo: "r".into(),
        from: 0,
        to: Some(ids::inbox(r)),
        kind: board::Kind::Task,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "look at it".into(),
    }
}

// BOARD-2, ATTN-11, seam 5: a message of the board to an agent session that the user sees blinks
// no button; one to a session that the screen does not show blinks its button.
#[test]
fn a_board_message_blinks_only_a_session_that_the_user_does_not_see() {
    let (mut app, _) = with_fork(1);
    step::run(&mut app, |app, cmds| {
        board_send(app, cmds, 1, &[task_to(1)])
    });
    assert_eq!(
        app.sound.attention().since(1),
        None,
        "the user sees session 1"
    );
    step::run(&mut app, |app, cmds| {
        board_send(app, cmds, 2, &[task_to(2)])
    });
    assert!(app.sound.attention().since(2).is_some(), "session 2 blinks");
}
