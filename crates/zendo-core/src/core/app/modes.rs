//! The modes of the screen: the notes list, search and the theme picker.
use super::{App, Cmd, Commands, Focus, KeyCode, KeyEvent, SafeCmd, THEMES};
use crate::core::app::shown;
use crate::core::app::{cmd, info, tree, work};
use crate::core::screen::look::{self, Out};
use crate::keys::ThemeAct;

/// The tree pane opens with the saved view, a new scan and the open document, and takes the focus;
/// or it closes.
pub(in crate::core) fn toggle_tree(app: &mut App, cmds: &mut Commands) {
    app.state.tree = !app.state.tree;
    cmd::save_state(app, cmds);
    if app.state.tree {
        tree::apply_tree_view(app, cmds);
        info::scan_tree(app, cmds);
        work::mark_tree(app, cmds);
        tree::follow_open_file(app, cmds);
        app.focus = Focus::Tree;
    } else if app.focus == Focus::Tree {
        app.focus = Focus::Note;
    }
}

/// `o`: the tree in the Notes view, with the focus in it (FILES-76).
pub(in crate::core) fn open_notes(app: &mut App, cmds: &mut Commands) {
    if !app.state.tree {
        toggle_tree(app, cmds);
    }
    tree::show_notes(app, cmds);
    app.focus = Focus::Tree;
}

/// What the look group did with a key or a click that reached the theme picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::core) enum Route {
    /// The picker is closed: the key or the click goes on to the root.
    Unused,
    /// The open picker leaves a global key to the root.
    Passed,
    /// The click is in the open picker, and no pane under it takes the focus.
    Held,
    /// The open picker or its font list took the key or the click.
    Took,
}

/// A message of the look group (docs/zendo/fonts-tip.md), and what the root does with its outs
/// (COMP-3, COMP-6): it saves the theme that the user keeps, passes the commands to the runtime,
/// shows the lines in the flash line, and goes on with the key or the click that the group leaves
/// to it. The group decides the messages between the picker and its font list (COMP-8).
pub(in crate::core) fn look_msg(app: &mut App, cmds: &mut Commands, msg: look::Msg) -> Route {
    let mut route = Route::Took;
    for out in shown::look(app, msg) {
        match out {
            Out::Unused => route = Route::Unused,
            Out::Pass => route = Route::Passed,
            Out::Held => route = Route::Held,
            Out::Keep(index) => {
                app.state.theme = THEMES[index].name.to_string();
                cmd::save_state(app, cmds);
            }
            Out::Ask(ask) => cmds.push(Cmd::Look(ask)),
            Out::Safe(ask) => cmds.push(Cmd::Safe(SafeCmd::Look(ask))),
            Out::Flash(text) => info::flash(app, text),
            // `shown::look` keeps the record and gives it to no caller, so it never comes here (D-R1-2).
            Out::Shown(_) => {}
        }
    }
    route
}

/// A key reaches the theme picker (PANES-48): the keys of `[theme]` and `esc`, and the open font
/// list takes each key first (FONT-36). `global` says that the key is for the global actions
/// (KEYMAP-3): then the open picker passes it back.
pub(in crate::core) fn theme_key(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    global: bool,
) -> Route {
    let act = app.keys.get::<ThemeAct>(k);
    look_msg(
        app,
        cmds,
        look::Msg::key(k.code == KeyCode::Esc, act, global),
    )
}
