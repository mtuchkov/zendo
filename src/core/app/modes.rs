//! The modes of the screen; the delta, the notes list, search and the theme picker.
use super::*;
use crate::keys::DeltaAct;

/// What the screen shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Read,
    Write,
}

impl App {
    pub(crate) fn key_delta(&mut self, act: Option<DeltaAct>) {
        let page = self.view_height().saturating_sub(3).max(1);
        match act {
            Some(DeltaAct::Close) => {
                self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Close));
                self.focus = Focus::Note;
            }
            Some(DeltaAct::Base) => self.switch_base(),
            Some(DeltaAct::Ask) => self.ask_about_delta(),
            Some(DeltaAct::Recap) => crate::agent::work::recap::recap_now(self),
            Some(DeltaAct::Write) if self.docs.writer.mode() == Mode::Read => self.start_write(false),
            Some(DeltaAct::Down) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Scroll { up: false, n: 1 })),
            Some(DeltaAct::Up) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Scroll { up: true, n: 1 })),
            Some(DeltaAct::PageDown) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Scroll { up: false, n: page })),
            Some(DeltaAct::PageUp) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Scroll { up: true, n: page })),
            Some(DeltaAct::Top) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Top)),
            Some(DeltaAct::Bottom) => self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Bottom)),
            _ => return,
        }
        if matches!(act, Some(DeltaAct::Down | DeltaAct::Up | DeltaAct::PageDown | DeltaAct::PageUp)) {
            self.interact(1);
        }
    }

    /// `o`: the tree in the Notes view, with the focus in it (FILES-76).
    pub fn open_notes(&mut self) {
        if !self.state.tree {
            self.toggle_tree();
        }
        self.show_tree_view(crate::docs::tree::View::Notes);
        self.focus = Focus::Tree;
    }

    /// A message of the theme picker: the parent looks at the fonts when it opens, and saves the
    /// theme that the user keeps (COMP-3).
    pub fn picker_msg(&mut self, msg: crate::core::picker::Msg) {
        use crate::core::picker::Out;
        for out in self.picker.update(msg) {
            match out {
                Out::Opened => self.look_at_fonts(),
                Out::Keep(name) => {
                    self.state.theme = name.to_string();
                    crate::app::cmd::save_state(self);
                }
            }
        }
    }
}

/// A key in the theme list: the keys of `[theme]`; `esc` is fixed (PANES-48).
pub(crate) fn key_theme(app: &mut App, k: KeyEvent) {
    if let Some(i) = app.font_tip.list {
        return app.key_font_list(k, i);
    }
    use crate::core::picker::Msg as Picker;
    use crate::keys::ThemeAct;
    let msg = match (k.code, app.keys.get::<ThemeAct>(&k)) {
        (_, Some(ThemeAct::Font)) => return app.open_font_list(),
        (_, Some(ThemeAct::Down)) => Picker::Next,
        (_, Some(ThemeAct::Up)) => Picker::Prev,
        (_, Some(ThemeAct::Keep)) => Picker::Keep,
        (KeyCode::Esc, _) | (_, Some(ThemeAct::Cancel)) => Picker::Cancel,
        _ => return,
    };
    app.picker_msg(msg);
}


