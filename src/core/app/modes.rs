//! The modes of the screen; the delta, the notes list, search and the theme picker.
use super::*;
use crate::keys::DeltaAct;

/// The next base of the delta (WORK-6).
pub fn switch_base(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::SwitchBase));
}

pub(crate) fn key_delta(app: &mut App, cmds: &mut Commands, act: Option<DeltaAct>) {
    let page = crate::core::app::fit::view_height(app).saturating_sub(3).max(1);
    match act {
        Some(DeltaAct::Close) => {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Close));
            app.focus = Focus::Note;
        }
        Some(DeltaAct::Base) => crate::core::app::modes::switch_base(app, cmds),
        Some(DeltaAct::Ask) => crate::core::work::ask_about_delta(app, cmds),
        Some(DeltaAct::Recap) => crate::core::work::recap::recap_now(app, cmds),
        Some(DeltaAct::Write) if app.docs.writer().mode() == Mode::Read => crate::core::app::files::start_write(app, cmds, false),
        Some(DeltaAct::Down) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Scroll { up: false, n: 1 })),
        Some(DeltaAct::Up) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Scroll { up: true, n: 1 })),
        Some(DeltaAct::PageDown) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Scroll { up: false, n: page })),
        Some(DeltaAct::PageUp) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Scroll { up: true, n: page })),
        Some(DeltaAct::Top) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Top)),
        Some(DeltaAct::Bottom) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Bottom)),
        _ => return,
    }
    if matches!(act, Some(DeltaAct::Down | DeltaAct::Up | DeltaAct::PageDown | DeltaAct::PageUp)) {
        crate::core::work::interact(app, cmds, 1);
    }
}

/// `o`: the tree in the Notes view, with the focus in it (FILES-76).
pub fn open_notes(app: &mut App, cmds: &mut Commands) {
    if !app.state.tree {
        crate::core::app::tree::toggle_tree(app, cmds);
    }
    crate::core::app::tree::show_tree_view(app, cmds, crate::docs::tree::View::Notes);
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


