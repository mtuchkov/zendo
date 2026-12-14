//! The attention in the app: the root gives it its messages and does what it tells (COMP-5,
//! COMP-6).
use super::{
    App, AttentionMsg, Cmd, Commands, attention_tick, blinks, button_since, sees, sees_fork,
    tab_since, turn_ended,
};
use crate::core::app::msg::Msg;
use crate::core::side_chats::Msg as SidesMsg;

// COMP-5, COMP-6, ATTN-1, LOFI-13: an end that the user does not see calls the user; the music
// does not play, so the call rings the bell: the root gives the message of the attention to it,
// and the command of the attention goes to the runtime.
#[test]
fn the_root_gives_the_bell_of_the_attention_to_the_runtime() {
    let mut app = crate::core::app::new::tests::app();
    let at = app.now;
    let ended = AttentionMsg::Ended {
        slot: 1,
        seen: false,
        at: at.instant,
    };
    let cmds = crate::core::app::step::update(&mut app, Msg::Attention(ended), at);
    let rings = cmds
        .iter()
        .filter(|c| matches!(c, Cmd::Attention(crate::core::attention::Cmd::Ring)))
        .count();
    assert_eq!((rings, app.attention.bells()), (1, 1), "one bell: {cmds:?}");
    assert!(app.attention.since(1).is_some(), "the slot blinks");
}

/// The app with the chat on agent session `shown`, and the fork `0-0` of agent session 0 as a tab
/// that does not show; the fork.
fn with_fork(shown: usize) -> (App, usize) {
    let mut app = crate::core::app::new::tests::app();
    let fork = crate::board::ids::fork(0, 0);
    crate::core::app::step::run(&mut app, |app, cmds| {
        crate::core::app::chat::open_panel(app, cmds);
        let open = SidesMsg::OpenFork {
            session: 0,
            id: fork,
            show: false,
        };
        crate::core::app::side_chat::sides_msg(app, cmds, open);
        crate::core::app::chat::switch_session(app, cmds, shown);
    });
    (app, fork)
}

/// The answer of the agent of `fork` ends in its chat.
fn fork_answer_ends(app: &mut App, fork: usize) {
    let key = crate::core::side_chats::fork_key(fork);
    let ended = crate::agent::Event::TurnEnd {
        key,
        stop: "end_turn".into(),
    };
    crate::core::app::step::run(app, |app, cmds| {
        crate::core::app::events::on_agent(app, cmds, ended)
    });
}

/// A step of the root alone.
fn step(app: &mut App, f: impl FnOnce(&mut App, &mut Commands)) {
    crate::core::app::step::run(app, f);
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
        let n = crate::core::app::cli::fork_slot(app, cmds, fork).expect("a slot");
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
        key: Some(crate::core::side_chats::fork_key(fork)),
    };
    step(&mut app, |app, cmds| {
        crate::core::app::side_chat::sides_msg(app, cmds, show);
    });
    assert!(sees_fork(&app, fork), "the tab of the fork is open");
    step(&mut app, |app, cmds| {
        let n = crate::core::app::cli::fork_slot(app, cmds, fork).expect("a slot");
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
    let key = crate::core::side_chats::fork_key(fork);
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
    step(&mut app, |app, cmds| {
        crate::core::app::chat::switch_session(app, cmds, 1)
    });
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
        crate::core::app::chat::switch_session(app, cmds, 0);
        let show = SidesMsg::Show {
            session: 0,
            key: Some(key.clone()),
        };
        crate::core::app::side_chat::sides_msg(app, cmds, show);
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
        crate::core::app::wake::frame_wait(&app),
        Some(std::time::Duration::from_millis(100)),
        "the button of the parent blinks"
    );
    let key = crate::core::side_chats::fork_key(fork);
    step(&mut app, |app, cmds| {
        crate::core::app::side_chat::sides_msg(app, cmds, SidesMsg::Close(key));
        attention_tick(app, cmds);
    });
    assert_eq!(app.attention.fork_since(fork), None, "the fork closed");
    assert_eq!(button_since(&app, 0), None);
    assert_ne!(
        crate::core::app::wake::frame_wait(&app),
        Some(std::time::Duration::from_millis(100)),
        "no frames for a blink"
    );
}
