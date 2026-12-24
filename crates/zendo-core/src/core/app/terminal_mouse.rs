//! The mouse over a terminal or a Claude Code session, in the chat pane or on the full screen
//! (docs/zendo/terminal/terminal-mouse.md).
use super::{
    App, Commands, Focus, MouseButton, MouseEventKind, Pointed, PointerMsg, Rect, Region,
    Selection, Under,
};
use crate::core::agent;
use crate::core::agent::terms_io;
use crate::core::app::{events, pointer, selection};

/// Give the event to the program of the session under the pointer: the terminals decide whether
/// the program takes it (TERM-43), and the wheel over a program on the alternate screen is arrow
/// keys, as many as the pointer counts for the turn (TERM-44). False: the program does not take
/// the event, it is for zendo.
pub(in crate::core) fn mouse_to_program(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let over = p
        .region()
        .filter(|(region, _)| *region == Region::Panel)
        .map(|(_, at)| (at.x, at.y, at.width, at.height));
    let mouse = terms_io::Msg::Mouse {
        kind: p.kind,
        mods: p.mods,
        moved: p.moved,
        over,
    };
    let outs = events::agent_update(app, cmds, agent::Msg::Terms(mouse));
    // The answer of the terminals to the mouse; `Msg::Mouse` gives no other out.
    let answer = outs
        .into_iter()
        .find(|o| matches!(o, agent::Out::MouseTaken { .. } | agent::Out::Wheel { .. }));
    match answer {
        Some(agent::Out::MouseTaken { pressed }) => {
            if pressed {
                press_in_session(app, cmds);
            }
            true
        }
        Some(agent::Out::Wheel { n, up }) => {
            let lines = pointer::scroll_lines(app, cmds);
            events::agent_msg(
                app,
                cmds,
                agent::Msg::Terms(terms_io::Msg::Arrows { n, up, lines }),
            );
            true
        }
        _ => false,
    }
}

/// The mouse on the full screen of a session whose program does not take it: the wheel scrolls
/// through the lines that left the screen (TERM-45), and a drag selects text (TERM-46).
pub(in crate::core) fn mouse_cli(app: &mut App, cmds: &mut Commands, n: usize, p: &Pointed) {
    match p.kind {
        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
            pointer::pointer_msg(app, cmds, PointerMsg::Clear);
            events::agent_msg(
                app,
                cmds,
                agent::Msg::Terms(terms_io::Msg::Scroll {
                    n,
                    up: p.kind == MouseEventKind::ScrollUp,
                }),
            );
        }
        MouseEventKind::Down(MouseButton::Left) => {
            let start = |(region, at): (Region, &Under)| {
                Selection::start(region, Rect::new(0, 0, at.width, at.height), at.x, at.y)
                    .with(p.mods)
            };
            pointer::pointer_msg(app, cmds, PointerMsg::Press(p.region().map(start)));
        }
        MouseEventKind::Drag(MouseButton::Left) => selection::drag_selection(app, cmds, p),
        MouseEventKind::Up(MouseButton::Left) => selection::end_selection(app, cmds, p.mods),
        _ => {}
    }
}

/// The program of a session got the press of a button: it has the mouse until the release, and a
/// terminal in the chat pane gets the keys, as after a click in the transcript (TERM-47).
fn press_in_session(app: &mut App, cmds: &mut Commands) {
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    if app.agent.full_screen().is_none() && !app.look.open() {
        app.focus = Focus::Claude;
    }
}
