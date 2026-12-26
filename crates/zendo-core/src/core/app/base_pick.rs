//! The base window of the worktree changed view for the root (FILES-91 to FILES-95): the clicks,
//! the keys, the paste and the answers of git go to its model; a new base goes to the tree, which
//! lists the changes again, and to the delta, which reads its base again (WORK-16).
use super::{
    App, Cmd, Commands, Focus, KeyEvent, Overlay, PasteInto, PathBuf, Pointed, Target, held,
};
use crate::core::app::shown;
use crate::core::app::{files_apply, input, rekey as app_rekey};
use crate::core::docs;
use crate::core::docs::Msg;
use crate::core::screen::rekey as core_rekey;
use crate::core::shared::field_msg::FieldMsg;
use crate::keys::{FieldAct, ListAct, QuestionAct};

/// The name of the worktree changed view in the head of the tree, while the view shows: the
/// repository and the checkout whose changes the view shows.
fn label(app: &App) -> Option<(PathBuf, PathBuf)> {
    super::tree::changes_shown(app).map(|dir| (app.cfg.root.clone(), dir))
}

/// A click: on the name of the view, the first makes it a button and the second opens the window;
/// any other click takes the button back (FILES-91). True when the click was on the name: it takes
/// back the key button too (REKEY-1), and the tree has the focus.
pub(super) fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let on = p.on(&Target::TreeBase);
    base_msg(app, cmds, Msg::base_click(label(app).filter(|_| on)));
    if on {
        app_rekey::rekey_msg(app, cmds, core_rekey::Msg::NoButton);
        input::focus_on(app, cmds, Focus::Tree);
    }
    on
}

/// A key, or a change of the view: the name of the view is no button any more (FILES-91).
pub(super) fn disarm(app: &mut App) {
    let outs = shown::docs(app, Msg::base_disarm());
    debug_assert!(outs.is_empty(), "a disarm tells nothing: {outs:?}");
}

/// A click while the window is open: a row takes its branch; a click off the window closes it.
pub(super) fn click_window(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    match p.find(|t| {
        if let Target::BaseRow(i) = t {
            Some(*i)
        } else {
            None
        }
    }) {
        Some(i) => base_msg(app, cmds, Msg::base_row(i)),
        None if !p.on(&Target::Layer(Overlay::BasePick)) => base_msg(app, cmds, Msg::base_close()),
        None => {}
    }
}

/// A key in the window: the field takes the keys of `[textbox]` (TEXT-1).
pub(super) fn key(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let field = app.keys.get::<FieldAct>(&k).map(|a| a.name());
    let (list, answer) = (app.keys.get::<ListAct>(&k), app.keys.get::<QuestionAct>(&k));
    let key = FieldMsg::Key { act: field, key: k };
    base_msg(app, cmds, Msg::base_key(key, list, answer));
}

/// A paste goes into the field of the window, while it is open. True when it took it.
pub(in crate::core) fn paste(app: &mut App, cmds: &mut Commands, text: &str) -> bool {
    if app.overlays.top() != Some(Overlay::BasePick) {
        return false;
    }
    let paste = FieldMsg::Paste(text.to_string());
    base_msg(app, cmds, Msg::base_key(paste, None, None));
    true
}

/// A message of the window: the root gives it to the docs group, which holds the window and
/// decides on the base that the user takes (COMP-5, COMP-7, D-S6-1).
pub(in crate::core) fn base_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    files_apply::docs_msg(app, cmds, msg);
}

/// What the window tells the root: a copy, or the read of the clipboard into its field.
pub(in crate::core) fn base_said(app: &mut App, cmds: &mut Commands, out: docs::Out) {
    match out {
        docs::Out::BaseCopy(text) => cmds.copy(text),
        docs::Out::BasePaste => {
            // The text goes into the field when the runtime has read the clipboard.
            app.held.update(held::Ask::Hold(app.now.instant));
            cmds.push(Cmd::ReadClipboard {
                into: PasteInto::Field,
            });
        }
        out => files_apply::docs_said(app, cmds, out),
    }
}

#[cfg(test)]
#[path = "base_pick_tests.rs"]
mod tests;
