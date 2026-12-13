//! The attention in the app: the root gives it its messages and does what it tells (COMP-5,
//! COMP-6).
use super::*;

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

// ATTN-1, ATTN-2: the root counts the slots of the sessions and the terminals for the attention,
// without the forks after them: the unseen end of a fork rings, and its slot does not blink by
// its id (a fork has no slot button; its tab shows it).
#[test]
fn the_end_of_a_fork_rings_and_does_not_blink() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let fork = SESSIONS + crate::session::TERMINALS;
    assert!(!sees(&app, fork), "the user does not see the fork");
    turn_ended(&mut app, &mut cmds, fork);
    assert_eq!(app.attention.bells(), 1, "the end of the fork rings");
    assert_eq!(app.attention.blinks().count(), 0, "no slot blinks");
}
