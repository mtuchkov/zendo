//! The copy of a selection: the keys of `[selection]`, the clipboard and the copies.
use crate::core::app::{
    App, Cmd, Commands, KeyEvent, PointerMsg, chat, count, docs_calls, files_apply, info, pointer,
};
use crate::core::docs;
use crate::core::docs::editor;
use crate::core::screen::copies;
use crate::keys;

/// The text that a step put on the clipboard goes to the copies, and the status bar says so.
pub(in crate::core) fn clip_out(app: &mut App, cmds: &mut Commands) {
    let Some(text) = cmds.clip.take() else { return };
    copies_msg(app, cmds, copies::Msg::Copy(text.clone()));
    let n = text.chars().count();
    pointer::pointer_msg(app, cmds, PointerMsg::Copied(text));
    info::flash(
        app,
        format!("copied {n} character{}", if n == 1 { "" } else { "s" }),
    );
}

/// A message of the copies: their command goes to the runtime, and their words wait for the words
/// that show (COMP-3, FAIL-1, COMMAND-8).
pub(in crate::core) fn copies_msg(app: &mut App, cmds: &mut Commands, msg: copies::Msg) {
    for out in app.copies.update(msg) {
        match out {
            copies::Out::Do(ask) => cmds.push(Cmd::Copies(ask)),
            copies::Out::Tell(text) => info::flash_each(app, [text]),
        }
    }
}

/// While text is selected in the note in write mode or in the chat input, the keys of
/// `[selection]` come first: `c` copies and `x` cuts (PANES-37). True when the key did that.
pub(in crate::core) fn selection_key(
    app: &mut App,
    cmds: &mut Commands,
    pane: keys::Pane,
    k: &KeyEvent,
) -> bool {
    use crate::keys::Pane;
    use crate::keys::SelectedAct;
    let Some(act) = app.keys.get::<SelectedAct>(k) else {
        return false;
    };
    let cut = act == SelectedAct::Cut;
    let text = match pane {
        Pane::Write => {
            let outs = docs_calls::docs_update(
                app,
                cmds,
                docs::Msg::Editor(editor::Msg::Selected { cut }),
            );
            outs.into_iter().find_map(|o| {
                if let docs::Out::Editor(editor::Out::Copy(t)) = o {
                    Some(t)
                } else {
                    None
                }
            })
        }
        Pane::Chat => chat::selected(app, cmds, cut),
        _ => None,
    };
    let Some(text) = text else { return false };
    cmds.copy(text);
    if pane == Pane::Write && cut {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Touch));
    }
    count::did(app, cmds, Pane::Selected, act.name());
    true
}
