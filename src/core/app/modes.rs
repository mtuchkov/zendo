//! The modes of the screen: the notes list, search and the theme picker.
use super::{App, Commands, Focus, KeyCode, KeyEvent, THEMES};
use crate::core::app::{cmd, fonts as app_fonts, info, tree, work};
use crate::core::{fonts as core_fonts, picker};
use crate::keys::ThemeAct;

/// The tree pane opens with the saved view, a new scan and the open document, and takes the focus;
/// or it closes.
pub fn toggle_tree(app: &mut App, cmds: &mut Commands) {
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
pub fn open_notes(app: &mut App, cmds: &mut Commands) {
    if !app.state.tree {
        toggle_tree(app, cmds);
    }
    tree::show_notes(app, cmds);
    app.focus = Focus::Tree;
}

/// What the theme picker did with a key or a click that reached it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The list is closed: the key or the click goes on to the root.
    Unused,
    /// The open list leaves a global key to the root.
    Passed,
    /// The click is in the open list, and no pane under it takes the focus.
    Held,
    /// The open list took the key or the click.
    Took,
}

/// A message of the theme picker: the parent looks at the fonts when it opens, and saves the
/// theme that the user keeps (COMP-3).
pub fn picker_msg(app: &mut App, cmds: &mut Commands, msg: picker::Msg) {
    react(app, cmds, msg);
}

/// A message of the theme picker, and what the root does with its outs (COMP-3, COMP-7): the key
/// that the picker offers goes to the font list first.
fn react(app: &mut App, cmds: &mut Commands, msg: picker::Msg) -> Route {
    use crate::core::picker::Out;
    let mut route = Route::Took;
    for out in app.picker.update(msg) {
        match out {
            Out::Unused => route = Route::Unused,
            Out::Pass => route = Route::Passed,
            Out::Held => route = Route::Held,
            Out::Opened => {
                app_fonts::fonts_msg(app, cmds, core_fonts::Msg::Look);
            }
            Out::Keep(index) => {
                app.state.theme = THEMES[index].name.to_string();
                cmd::save_state(app, cmds);
            }
            Out::Font => {
                app_fonts::fonts_msg(app, cmds, core_fonts::Msg::Open);
            }
            Out::PickFont(i) => {
                if !app_fonts::fonts_msg(app, cmds, core_fonts::Msg::Pick(i)) {
                    route = Route::Held;
                }
            }
            Out::Offer(key) => {
                if !app_fonts::fonts_msg(app, cmds, core_fonts::Msg::Key(app_fonts::font_key(key)))
                {
                    // The route of `Act` is dropped: it gives only the outs `Keep` and `Font`.
                    picker_msg(app, cmds, picker::Msg::Act(key));
                }
            }
        }
    }
    route
}

/// A click reaches the theme picker first; `hit` is what it hits.
pub(crate) fn picker_click(app: &mut App, cmds: &mut Commands, hit: picker::Hit) -> Route {
    react(app, cmds, picker::Msg::Click(hit))
}

/// A key reaches the theme picker (PANES-48): the keys of `[theme]` and `esc`, and the open font
/// list takes each key first (FONT-36). `global` says that the key is for the global actions
/// (KEYMAP-3): then the open list passes it back.
pub(crate) fn theme_key(app: &mut App, cmds: &mut Commands, k: &KeyEvent, global: bool) -> Route {
    let key = picker_key(k.code == KeyCode::Esc, app.keys.get::<ThemeAct>(k));
    react(app, cmds, picker::Msg::Key { key, global })
}

/// The key of the list for `esc` and the action of the keymap: the action `font` comes first, as
/// the font list takes it (PANES-48).
fn picker_key(esc: bool, act: Option<ThemeAct>) -> picker::Key {
    match (esc, act) {
        (_, Some(ThemeAct::Font)) => picker::Key::Font,
        (_, Some(ThemeAct::Down)) => picker::Key::Down,
        (_, Some(ThemeAct::Up)) => picker::Key::Up,
        (_, Some(ThemeAct::Keep)) => picker::Key::Keep,
        (true, _) | (_, Some(ThemeAct::Cancel)) => picker::Key::Cancel,
        _ => picker::Key::Other,
    }
}
