//! The attention in the app: the root gives it its messages and does what it tells (COMP-5,
//! COMP-6).
use super::{
    App, AttentionMsg, Cmd, Commands, attention_tick, blinks, button_since, sees, sees_fork,
    tab_since, turn_ended,
};
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{SafeCmd, chat, cli, events, side_chat, step as app_step, wake};
use crate::core::shared::agent;
use crate::core::side_chats::Msg as SidesMsg;
use crate::core::{agent as core_agent, attention, side_chats};
use crate::text::session_ids as ids;
use std::time::Duration;

// COMP-5, COMP-6, ATTN-1, LOFI-13: an end that the user does not see calls the user; the music
// does not play, so the call rings the bell: the root gives the message of the attention to it,
// and the command of the attention goes to the runtime.
#[test]
fn the_root_gives_the_bell_of_the_attention_to_the_runtime() {
    let mut app = tests::app();
    let at = app.now;
    let ended = AttentionMsg::Ended {
        slot: 1,
        seen: false,
        at: at.instant,
    };
    let cmds = app_step::update(&mut app, Msg::Attention(ended), at);
    let rings = cmds
        .iter()
        .filter(|c| matches!(c, Cmd::Safe(SafeCmd::Attention(attention::SafeCmd::Ring))))
        .count();
    assert_eq!((rings, app.attention.bells()), (1, 1), "one bell: {cmds:?}");
    assert!(app.attention.since(1).is_some(), "the slot blinks");
}

/// The app with the chat on agent session `shown`, and the fork `0-0` of agent session 0 as a tab
/// that does not show; the fork.
fn with_fork(shown: usize) -> (App, usize) {
    let mut app = tests::app();
    let fork = ids::fork(0, 0);
    app_step::run(&mut app, |app, cmds| {
        chat::open_panel(app, cmds);
        let open = SidesMsg::OpenFork {
            session: 0,
            id: fork,
            show: false,
        };
        side_chat::sides_msg(app, cmds, open);
        chat::switch_session(app, cmds, shown);
    });
    (app, fork)
}

/// The answer of the agent of `fork` ends in its chat.
fn fork_answer_ends(app: &mut App, fork: usize) {
    let key = side_chats::fork_key(fork);
    let ended = agent::Event::TurnEnd {
        key,
        stop: "end_turn".into(),
    };
    let ended = core_agent::Msg::Event(ended);
    app_step::run(app, |app, cmds| events::agent_msg(app, cmds, ended));
}

/// A step of the root alone.
fn step(app: &mut App, f: impl FnOnce(&mut App, &mut Commands)) {
    app_step::run(app, f);
}

// ATTN-13, ATTN-10, ATTN-1: while the chat of the parent is not on the screen, the end of the
// answer of a fork rings nothing and blinks the button of its parent, and the top line has the
// parent, not the fork; the end of its turn in its terminal rings, and the blink keeps its start.
#[test]
fn the_end_of_a_hidden_fork_blinks_its_parent() {
    let (mut app, fork) = with_fork(1);
    assert!(!sees_fork(&app, fork), "the user does not see the fork");
    fork_answer_ends(&mut app, fork);
    assert_eq!(
        app.attention.bells(),
        0,
        "the answer of a fork rings nothing"
    );
    let since = app.attention.fork_since(fork);
    assert!(since.is_some(), "the fork blinks");
    assert_eq!(
        button_since(&app, 0),
        since,
        "the button of the parent blinks"
    );
    assert_eq!(
        app.attention.since(0),
        None,
        "the parent has no end of its own"
    );
    assert_eq!(
        blinks(&app),
        [0],
        "the top line has the parent, not the fork"
    );
    step(&mut app, |app, cmds| {
        let n = cli::fork_slot(app, cmds, fork).expect("a slot");
        turn_ended(app, cmds, n);
    });
    assert_eq!(app.attention.bells(), 1, "the end in the terminal rings");
    assert_eq!(
        app.attention.fork_since(fork),
        since,
        "the blink keeps its start"
    );
}

// ATTN-1, ATTN-13: the bell of the turn of a fork in its terminal follows the terminal, and the
// blink follows the fork: with the tab of the fork open and its terminal not on the screen, the
// end of the turn rings once and blinks nothing.
#[test]
fn a_terminal_turn_of_an_open_fork_rings_and_does_not_blink() {
    let (mut app, fork) = with_fork(0);
    let show = SidesMsg::Show {
        session: 0,
        key: Some(side_chats::fork_key(fork)),
    };
    step(&mut app, |app, cmds| {
        side_chat::sides_msg(app, cmds, show);
    });
    assert!(sees_fork(&app, fork), "the tab of the fork is open");
    step(&mut app, |app, cmds| {
        let n = cli::fork_slot(app, cmds, fork).expect("a slot");
        assert!(
            !sees(app, n),
            "the terminal of the fork is not on the screen"
        );
        turn_ended(app, cmds, n);
    });
    assert_eq!(app.attention.bells(), 1, "the terminal rings");
    assert_eq!(
        (app.attention.fork_since(fork), app.attention.blinking()),
        (None, false),
        "the user sees the fork"
    );
}

// ATTN-13, ATTN-4: while the chat of the parent is on the screen, the tab of the fork blinks in
// place of the button of the parent; away from the parent, the button blinks again; the open tab
// of the fork ends the blink.
#[test]
fn a_shown_parent_blinks_the_tab_of_the_fork() {
    let (mut app, fork) = with_fork(0);
    fork_answer_ends(&mut app, fork);
    let key = side_chats::fork_key(fork);
    assert_eq!(
        button_since(&app, 0),
        None,
        "the button of the parent does not blink"
    );
    assert!(
        tab_since(&app, &key).is_some(),
        "the tab of the fork blinks"
    );
    step(&mut app, attention_tick);
    assert!(
        app.attention.fork_since(fork).is_some(),
        "the thread tab shows, not the fork"
    );
    step(&mut app, |app, cmds| chat::switch_session(app, cmds, 1));
    assert!(
        button_since(&app, 0).is_some(),
        "away from the parent its button blinks"
    );
    assert_eq!(
        tab_since(&app, &key),
        None,
        "the chat of the parent is not on the screen"
    );
    step(&mut app, |app, cmds| {
        chat::switch_session(app, cmds, 0);
        let show = SidesMsg::Show {
            session: 0,
            key: Some(key.clone()),
        };
        side_chat::sides_msg(app, cmds, show);
    });
    assert!(sees_fork(&app, fork), "the user sees the fork");
    step(&mut app, attention_tick);
    assert_eq!(
        (app.attention.fork_since(fork), app.attention.blinking()),
        (None, false)
    );
}

// ATTN-13, VIEW-9: a fork that closes unseen blinks no more, and the screen stops its frames of
// the blink.
#[test]
fn a_closed_fork_ends_its_blink() {
    let (mut app, fork) = with_fork(1);
    fork_answer_ends(&mut app, fork);
    assert_eq!(
        wake::frame_wait(&app),
        Some(Duration::from_millis(100)),
        "the button of the parent blinks"
    );
    let key = side_chats::fork_key(fork);
    step(&mut app, |app, cmds| {
        side_chat::sides_msg(app, cmds, SidesMsg::Close(key));
        attention_tick(app, cmds);
    });
    assert_eq!(app.attention.fork_since(fork), None, "the fork closed");
    assert_eq!(button_since(&app, 0), None);
    assert_ne!(
        wake::frame_wait(&app),
        Some(Duration::from_millis(100)),
        "no frames for a blink"
    );
}

/// The agent of `fork` asks the user in its chat (ACT-4).
fn fork_asks(app: &mut App, fork: usize) {
    let q = agent::Question {
        field: "pick".into(),
        text: "Which one?".into(),
        choices: vec![("a".into(), "A".into())],
        many: false,
        other: None,
    };
    let asked = agent::Event::Question {
        key: side_chats::fork_key(fork),
        request: 7,
        questions: vec![q],
    };
    let asked = core_agent::Msg::Event(asked);
    app_step::run(app, |app, cmds| events::agent_msg(app, cmds, asked));
}

/// A question of the agent waits in the chat of `fork`: its tab shows `!` (ASIDE-20).
fn fork_waits(app: &App, fork: usize) -> bool {
    let key = side_chats::fork_key(fork);
    let thread = app.agent.threads().get(&key);
    thread.and_then(|t| t.asking()).is_some()
}

// ACT-11, ATTN-13, ATTN-4, ASIDE-20: a question of a fork that the user does not see blinks as the
// end of its turn does: the button of its parent while the chat of the parent is not on the
// screen, then the tab of the fork, which keeps its `!`; the open tab of the fork ends the blink,
// and the `!` stays while the question waits. No bell: the kept default of the open point of
// ADR 0046 (whether a question of a fork rings), not a settled reading of ACT-11.
#[test]
fn a_question_of_a_hidden_fork_blinks_its_parent_and_then_its_tab() {
    let (mut app, fork) = with_fork(1);
    fork_asks(&mut app, fork);
    assert!(fork_waits(&app, fork), "the tab of the fork shows `!`");
    assert_eq!(app.attention.bells(), 0, "the kept default: no bell");
    let since = app.attention.fork_since(fork);
    assert!(since.is_some(), "the fork blinks");
    assert_eq!(
        button_since(&app, 0),
        since,
        "the button of the parent blinks"
    );
    assert_eq!(
        blinks(&app),
        [0],
        "the top line has the parent, not the fork"
    );
    step(&mut app, |app, cmds| chat::switch_session(app, cmds, 0));
    let key = side_chats::fork_key(fork);
    assert_eq!(button_since(&app, 0), None, "the chat of the parent shows");
    assert_eq!(tab_since(&app, &key), since, "the tab of the fork blinks");
    assert!(fork_waits(&app, fork), "the tab keeps its `!`");
    step(&mut app, |app, cmds| {
        let show = SidesMsg::Show {
            session: 0,
            key: Some(key.clone()),
        };
        side_chat::sides_msg(app, cmds, show);
        attention_tick(app, cmds);
    });
    assert!(sees_fork(&app, fork), "the user sees the fork");
    assert_eq!(
        (app.attention.fork_since(fork), app.attention.blinking()),
        (None, false),
        "the open tab ends the blink"
    );
    assert!(
        fork_waits(&app, fork),
        "the `!` stays while the question waits"
    );
}

// ACT-11, ATTN-13, ASIDE-20: a question of a fork that the user sees blinks nothing; its tab shows
// `!`. No bell: the kept default of the open point of ADR 0046, not a settled reading of ACT-11.
#[test]
fn a_question_of_a_seen_fork_does_not_blink() {
    let (mut app, fork) = with_fork(0);
    let show = SidesMsg::Show {
        session: 0,
        key: Some(side_chats::fork_key(fork)),
    };
    step(&mut app, |app, cmds| {
        side_chat::sides_msg(app, cmds, show);
    });
    assert!(sees_fork(&app, fork), "the tab of the fork is open");
    fork_asks(&mut app, fork);
    assert!(fork_waits(&app, fork), "the tab of the fork shows `!`");
    assert_eq!(
        (app.attention.bells(), app.attention.blinking()),
        (0, false),
        "the user sees the fork"
    );
}
