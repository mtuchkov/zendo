//! The pointer in the app: the root gives it its messages and does what it tells (COMP-3,
//! COMP-5, COMP-6).
use super::*;

/// A message of the pointer: the edge scroll goes to the chat view, the text of the screen to
/// the chat input or to the clipboard, and the command to the runtime.
pub(crate) fn pointer_msg(app: &mut App, cmds: &mut Commands, msg: PointerMsg) {
    for out in app.pointer.update(msg) {
        match out {
            // The drag at the edge of the transcript scrolls it (PANES-52).
            PointerOut::EdgeScroll(by) => crate::core::app::events::agent_msg(
                app,
                cmds,
                crate::core::agent::Msg::View(ViewMsg::EdgeScroll(by)),
            ),
            PointerOut::Text { text, chat } => {
                crate::core::app::selection::selected(app, cmds, text, chat, false);
            }
            PointerOut::Do(ask) => cmds.push(Cmd::Pointer(ask)),
            // Only `paste_text` asks for a paste.
            PointerOut::Paste(_) => {}
        }
    }
}

/// The text of a paste: the text of the clipboard, else the last text that zendo copied
/// (TEXT-2).
pub(crate) fn paste_text(app: &mut App, text: Option<String>) -> Option<String> {
    let outs = app.pointer.update(PointerMsg::Clipboard(text));
    outs.into_iter().find_map(|out| match out {
        PointerOut::Paste(text) => text,
        _ => None,
    })
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
