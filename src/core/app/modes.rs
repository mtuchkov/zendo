//! The modes of the screen; the delta, the notes list, search and the theme picker.
use super::*;
use crate::keys::DeltaAct;

/// What the screen shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Read,
    Write,
    Theme,
}

impl App {
    pub(crate) fn key_delta(&mut self, act: Option<DeltaAct>) {
        let page = self.view_height().saturating_sub(3).max(1);
        match act {
            Some(DeltaAct::Close) => {
                self.work.close_delta();
                self.focus = Focus::Note;
            }
            Some(DeltaAct::Base) => self.switch_base(),
            Some(DeltaAct::Ask) => self.ask_about_delta(),
            Some(DeltaAct::Recap) => self.recap_now(),
            Some(DeltaAct::Layout) => self.toggle_layout(),
            Some(DeltaAct::Write) if self.writer.mode() == Mode::Read => self.start_write(false),
            Some(DeltaAct::Down) => self.work.scroll_delta(false, 1),
            Some(DeltaAct::Up) => self.work.scroll_delta(true, 1),
            Some(DeltaAct::PageDown) => self.work.scroll_delta(false, page),
            Some(DeltaAct::PageUp) => self.work.scroll_delta(true, page),
            Some(DeltaAct::Top) => self.work.delta_top(),
            Some(DeltaAct::Bottom) => self.work.delta_bottom(),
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

    /// A key in the theme list: the keys of `[theme]`; `esc` is fixed (PANES-48).
    pub(crate) fn key_theme(&mut self, k: KeyEvent) {
        if let Some(i) = self.font_tip.list {
            return self.key_font_list(k, i);
        }
        let n = THEMES.len();
        match (k.code, self.keys.get::<crate::keys::ThemeAct>(&k)) {
            (_, Some(crate::keys::ThemeAct::Font)) => self.open_font_list(),
            (_, Some(crate::keys::ThemeAct::Down)) => self.theme = (self.theme + 1) % n,
            (_, Some(crate::keys::ThemeAct::Up)) => self.theme = (self.theme + n - 1) % n,
            (_, Some(crate::keys::ThemeAct::Keep)) => {
                self.state.theme = THEMES[self.theme].name.to_string();
                self.save_state();
                self.writer.set_mode(Mode::Read);
            }
            (KeyCode::Esc, _) | (_, Some(crate::keys::ThemeAct::Cancel)) => {
                self.theme = self.theme_before;
                self.writer.set_mode(Mode::Read);
            }
            _ => {}
        }
    }
}
