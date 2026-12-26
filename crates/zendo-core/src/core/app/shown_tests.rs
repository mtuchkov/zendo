//! The copy of the facts that choose a receiver (D-R1-2): it follows each change that a pillar
//! tells, and the functions of the root that pick a receiver read it, not the pillar.
use super::Shown;
use crate::core::agent;
use crate::core::app::new::tests;
use crate::core::app::{App, Commands, events, files, float, modes, sound};
use crate::core::media;
use crate::core::screen::look;

/// The copy as the pillars hold their facts now.
fn held_by_the_pillars(app: &App) -> (bool, Option<usize>, bool, bool, bool, bool) {
    (
        app.agent.chat_shown(),
        app.agent.full_screen(),
        app.docs.writing(),
        app.docs.float_open(),
        app.look.open(),
        app.sound.focused(),
    )
}

/// The facts of the copy, in the order of `held_by_the_pillars`.
fn kept(app: &App) -> (bool, Option<usize>, bool, bool, bool, bool) {
    let s = app.shown;
    let (a, d) = (s.agent, s.docs);
    (
        a.chat,
        a.full_screen,
        d.writing,
        d.float_open,
        s.look.open,
        s.sound.focused,
    )
}

// D-R1-2: the copy starts as the pillars start, and keeps each change that a pillar tells: the
// chat pane, write mode, the float, the theme picker and the focus of the terminal.
#[test]
fn the_copy_follows_each_change_that_a_pillar_tells() {
    let mut app = tests::app();
    let cmds = &mut Commands::default();
    assert_eq!(app.shown, Shown::default());
    assert_eq!(kept(&app), held_by_the_pillars(&app), "at the start");
    events::agent_msg(&mut app, cmds, agent::Msg::view_show());
    assert!(app.shown.agent.chat, "the chat pane");
    files::start_write(&mut app, cmds, true);
    assert!(app.shown.docs.writing, "write mode");
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after write mode");
    float::open_float(&mut app, cmds);
    assert!(app.shown.docs.float_open, "the float");
    modes::look_msg(&mut app, cmds, look::Msg::open());
    assert!(app.shown.look.open, "the theme picker");
    for msg in media::Msg::focus(false) {
        sound::sound_msg(&mut app, cmds, msg);
    }
    assert!(!app.shown.sound.focused, "the focus");
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after each change");
    events::agent_msg(&mut app, cmds, agent::Msg::view_hide());
    assert_eq!(kept(&app), held_by_the_pillars(&app), "after the hide");
}
