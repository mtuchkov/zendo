//! The base window of the worktree changed view for the root (FILES-91 to FILES-95): the clicks,
//! the keys, the paste and the answers of git go to its model; a new base goes to the tree, which
//! lists the changes again, and to the delta, which reads its base again (WORK-16).
use super::*;
use crate::core::base_pick::{Label, Msg, Out};
use crate::docs::tree::View;

/// The name of the worktree changed view in the head of the tree, while the view shows.
fn label(app: &App) -> Option<Label> {
    let tree = app.docs.files().tree();
    tree.changes_dir()
        .filter(|_| tree.view == View::WorktreeChanged)
        .map(|dir| Label {
            root: app.cfg.root.clone(),
            dir,
        })
}

/// A click: on the name of the view, the first makes it a button and the second opens the window;
/// any other click takes the button back (FILES-91). True when the click was on the name: it takes
/// back the key button too (REKEY-1), and the tree has the focus.
pub(super) fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let on = p.on(&Target::TreeBase);
    base_msg(app, cmds, Msg::Click(label(app).filter(|_| on)));
    if on {
        crate::core::app::rekey::rekey_msg(app, cmds, crate::core::rekey::Msg::NoButton);
        crate::core::app::input::focus_on(app, cmds, Focus::Tree);
    }
    on
}

/// A key, or a change of the view: the name of the view is no button any more (FILES-91).
pub(super) fn disarm(app: &mut App) {
    app.base_pick.update(Msg::Disarm);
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
        Some(i) => base_msg(app, cmds, Msg::Row(i)),
        None if !p.on(&Target::Layer(Overlay::BasePick)) => base_msg(app, cmds, Msg::Close),
        None => {}
    }
}

/// A key in the window: the field takes the keys of `[textbox]` (TEXT-1).
pub(super) fn key(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    let field = app.keys.get::<crate::keys::FieldAct>(&k).map(|a| a.name());
    let (list, answer) = (
        app.keys.get::<crate::keys::ListAct>(&k),
        app.keys.get::<crate::keys::QuestionAct>(&k),
    );
    base_msg(
        app,
        cmds,
        Msg::Key {
            key: k,
            field,
            list,
            answer,
        },
    );
}

/// A paste goes into the field of the window, while it is open. True when it took it.
pub(crate) fn paste(app: &mut App, cmds: &mut Commands, text: &str) -> bool {
    if app.overlays.top() != Some(Overlay::BasePick) {
        return false;
    }
    base_msg(app, cmds, Msg::Paste(text.to_string()));
    true
}

/// A message of the window: the root gives it to the model and does what its out-messages tell
/// (COMP-5, COMP-7).
pub(crate) fn base_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    for out in app.base_pick.update(msg) {
        match out {
            Out::Ask(ask) => cmds.push(Cmd::Base(ask)),
            Out::Copy(text) => cmds.copy(text),
            Out::Paste => {
                // The text goes into the field when the runtime has read the clipboard.
                app.held.update(held::Ask::Hold(app.now.instant));
                cmds.push(Cmd::ReadClipboard {
                    into: PasteInto::Field,
                });
            }
            Out::SetBase { dir, name } => {
                crate::core::app::info::flash(
                    app,
                    format!(
                        "worktree Δ vs {}",
                        crate::core::base_pick::Found::short(&name)
                    ),
                );
                set_base(app, cmds, dir, name);
            }
            Out::Flash(text) => crate::core::app::info::flash(app, text),
        }
    }
}

/// The base of the checkout `dir` is `name`: the tree lists its changes again; when the base
/// changed, the delta reads its base again (WORK-16), and the recap of the worktree of the session
/// is made again at the next check (FILES-100).
fn set_base(app: &mut App, cmds: &mut Commands, dir: PathBuf, name: String) {
    let outs = super::tree::tree(
        app,
        cmds,
        TreeMsg::SetBase {
            dir: dir.clone(),
            name,
        },
    );
    if !outs.iter().any(|o| matches!(o, TreeOut::BaseSet)) {
        return;
    }
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Work(WorkMsg::BaseMoved),
    );
    if app.docs.files().tree().worktree.as_ref() == Some(&dir) {
        crate::core::app::files_apply::docs_msg(
            app,
            cmds,
            crate::core::docs::Msg::Files(FilesMsg::RecapAgain),
        );
    }
}

#[cfg(test)]
#[path = "base_pick_tests.rs"]
mod tests;
