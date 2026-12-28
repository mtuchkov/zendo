//! The tabs of the second row while the `F5` terminal is in the chat pane (ASIDE-11).
use super::{click_side_tab, sides_msg, step_tab};
use crate::core::agent;
use crate::core::app::new::tests;
use crate::core::app::{App, info, step, terminal};
use crate::core::shared::agent::fork_key;
use crate::text::session_ids as ids;
use crate::text::terminal::shell;

/// An app with the fork `0-1` of agent session 0 as a tab that does not show, and the `F5`
/// terminal in the chat pane; the key of the fork.
fn fork_behind_terminal() -> (App, String) {
    let mut app = tests::app();
    let id = ids::fork(0, 1);
    step::run(&mut app, |app, cmds| {
        sides_msg(app, cmds, agent::Msg::side_open_fork(0, id, false));
        terminal::open_terminal(app, cmds, 0);
    });
    assert_eq!(
        app.agent.pane_slot(),
        Some(shell(0)),
        "the F5 terminal is in the chat pane"
    );
    (app, fork_key(id))
}

// ASIDE-11: a click on a tab of the second row shows the chat of that tab, also while the `F5`
// terminal is in the chat pane.
#[test]
fn a_click_on_a_tab_shows_its_chat_over_the_terminal() {
    let (mut app, fork) = fork_behind_terminal();
    step::run(&mut app, |app, cmds| {
        click_side_tab(app, cmds, Some(fork.clone()), false)
    });
    assert_eq!(
        (info::key(&app), app.agent.pane_slot()),
        (fork, None),
        "the chat of the fork shows in place of the terminal"
    );
}

// ASIDE-11: `chat.side_next` shows the chat of the next tab, also while the `F5` terminal is in
// the chat pane.
#[test]
fn the_next_tab_shows_its_chat_over_the_terminal() {
    let (mut app, fork) = fork_behind_terminal();
    step::run(&mut app, |app, cmds| step_tab(app, cmds, false));
    assert_eq!(
        (info::key(&app), app.agent.pane_slot()),
        (fork, None),
        "the chat of the fork shows in place of the terminal"
    );
}
