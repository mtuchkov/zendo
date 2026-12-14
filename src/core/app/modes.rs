//! The modes of the screen: the notes list, search and the theme picker.
use super::{App, Commands, Focus, KeyCode, KeyEvent, THEMES};

/// The tree pane opens with the saved view, a new scan and the open document, and takes the focus;
/// or it closes.
pub fn toggle_tree(app: &mut App, cmds: &mut Commands) {
    app.state.tree = !app.state.tree;
    crate::core::app::cmd::save_state(app, cmds);
    if app.state.tree {
        crate::core::app::tree::apply_tree_view(app, cmds);
        crate::core::app::info::scan_tree(app, cmds);
        crate::core::app::work::mark_tree(app, cmds);
        crate::core::app::tree::follow_open_file(app, cmds);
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
    crate::core::app::tree::show_notes(app, cmds);
    app.focus = Focus::Tree;
}

/// A message of the theme picker: the parent looks at the fonts when it opens, and saves the
/// theme that the user keeps (COMP-3).
pub fn picker_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::picker::Msg) {
    use crate::core::picker::Out;
    for out in app.picker.update(msg) {
        match out {
            Out::Opened => {
                crate::core::app::fonts::fonts_msg(app, cmds, crate::core::fonts::Msg::Look);
            }
            Out::Keep(index) => {
                app.state.theme = THEMES[index].name.to_string();
                crate::core::app::cmd::save_state(app, cmds);
            }
        }
    }
}

/// A key in the theme list: the keys of `[theme]`; `esc` is fixed (PANES-48).
/// The open font list takes each key first (FONT-36).
pub(crate) fn key_theme(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::core::app::fonts::{font_key, fonts_msg};
    use crate::core::picker::Msg as Picker;
    use crate::keys::ThemeAct;
    let act = app.keys.get::<ThemeAct>(&k);
    if fonts_msg(app, cmds, crate::core::fonts::Msg::Key(font_key(&k, act))) {
        return;
    }
    let msg = match (k.code, act) {
        (_, Some(ThemeAct::Font)) => {
            fonts_msg(app, cmds, crate::core::fonts::Msg::Open);
            return;
        }
        (_, Some(ThemeAct::Down)) => Picker::Next,
        (_, Some(ThemeAct::Up)) => Picker::Prev,
        (_, Some(ThemeAct::Keep)) => Picker::Keep,
        (KeyCode::Esc, _) | (_, Some(ThemeAct::Cancel)) => Picker::Cancel,
        _ => return,
    };
    picker_msg(app, cmds, msg);
}
