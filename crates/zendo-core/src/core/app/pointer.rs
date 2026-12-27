//! The pointer in the app: the root gives it its messages and does what it tells (COMP-3,
//! COMP-5, COMP-6).
use super::{App, Cmd, Commands, PointerMsg, PointerOut};
use crate::core::agent;
use crate::core::app::{cmd, events, input, link_open, mouse, selection, wake};

/// A message of the pointer: the root does what it tells, and gives back the answers that the
/// caller asked for (`Lines`, `Paste`, `Dragging`).
pub(in crate::core) fn pointer_msg(
    app: &mut App,
    cmds: &mut Commands,
    msg: PointerMsg,
) -> Vec<PointerOut> {
    let mut answers = Vec::new();
    for out in app.pointer.update(msg) {
        match out {
            PointerOut::Do(ask) => cmds.push(Cmd::Pointer(ask)),
            PointerOut::Resize { pane, width } => mouse::drag_to(app, pane, width),
            PointerOut::LetGo => cmd::save_state(app, cmds),
            PointerOut::Click { x, y, height, rows } => {
                link_open::clicked(app, cmds, (x, y, height), rows)
            }
            PointerOut::Released { sel, rows } => selection::released(app, cmds, sel, rows),
            PointerOut::Unselect => view_msg(app, cmds, agent::Msg::view_unselect()),
            PointerOut::RowsDrag { y, h, x, free } => {
                view_msg(app, cmds, agent::Msg::view_drag(y, h, x, free))
            }
            // The drag at the edge of the transcript scrolls it (PANES-52).
            PointerOut::EdgeScroll(by) => view_msg(app, cmds, agent::Msg::view_edge_scroll(by)),
            PointerOut::Edge(edge) => wake::edge_drag(app, edge),
            PointerOut::Text { text, chat } => selection::selected(app, cmds, text, chat, false),
            PointerOut::Focus(pane) => input::focus_on(app, cmds, pane),
            answer @ (PointerOut::Lines(_) | PointerOut::Paste(_) | PointerOut::Dragging) => {
                answers.push(answer)
            }
        }
    }
    answers
}

/// A message of the pointer from the runtime or from a test, such as the timer of the edge
/// scroll and the text of the screen. Only the root asks the pointer for an answer (`Scrolled`,
/// `Wheel`, `PasteText`), and it waits for it in its own call: a message from outside gets none.
pub(in crate::core) fn outside_msg(app: &mut App, cmds: &mut Commands, msg: PointerMsg) {
    let answers = pointer_msg(app, cmds, msg);
    debug_assert!(
        answers.is_empty(),
        "a message of the pointer from outside asks for no answer: no function waits for it"
    );
}

fn view_msg(app: &mut App, cmds: &mut Commands, msg: agent::Msg) {
    events::agent_msg(app, cmds, msg);
}

/// The lines of a scroll event now: 3 for a wheel notch, 1 inside a fast run of events.
pub(in crate::core) fn scroll_lines(app: &mut App, cmds: &mut Commands) -> usize {
    let answers = pointer_msg(app, cmds, PointerMsg::Scrolled(app.now.instant));
    // The pointer answers each scroll event; a wheel notch is the lines of one without a run.
    answers
        .into_iter()
        .find_map(|out| {
            if let PointerOut::Lines(n) = out {
                Some(n)
            } else {
                None
            }
        })
        .unwrap_or(3)
}

/// The text of a paste: the text of the clipboard, else the last text that zendo copied
/// (TEXT-2).
pub(in crate::core) fn paste_text(
    app: &mut App,
    cmds: &mut Commands,
    text: Option<String>,
) -> Option<String> {
    let answers = pointer_msg(app, cmds, PointerMsg::PasteText(text));
    answers.into_iter().find_map(|out| {
        if let PointerOut::Paste(text) = out {
            text
        } else {
            None
        }
    })
}

/// The wheel during a drag in the transcript: true when the drag goes on (PANES-52).
pub(in crate::core) fn wheel_drags(app: &mut App, cmds: &mut Commands) -> bool {
    let ctx = selection::pointer_context(app);
    pointer_msg(app, cmds, PointerMsg::Wheel(ctx)).contains(&PointerOut::Dragging)
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
