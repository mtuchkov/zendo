//! The theme picker as a component (COMP-1, COMP-4; PANES-15): the list of the themes beside the
//! note. It owns whether it is open, the theme that shows and the theme before it opened; the
//! parent saves the kept theme and looks at the fonts (COMP-3).
use crate::core::ui::theme::THEMES;

/// The theme picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemePicker {
    /// The list is open (it takes the keys of `[theme]`).
    open: bool,
    /// The theme that shows: an index of `THEMES`.
    index: usize,
    /// The theme before the list opened: `cancel` shows it again.
    before: usize,
}

/// A message of the theme picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    Open,
    /// The next or the theme before: the note changes as the user moves (PANES-15).
    Next,
    Prev,
    /// Keep the theme that shows, and close.
    Keep,
    /// The theme before comes back, and the list closes.
    Cancel,
    /// The list closes, and the theme that shows stays, not saved: another panel takes the
    /// screen (PANES-15).
    Close,
    /// The saved state names this theme.
    Show(usize),
}

/// What the theme picker tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// The list opened: the font tip looks at the fonts (FONT-37).
    Opened,
    /// Save this theme for the repository.
    Keep(&'static str),
}

impl ThemePicker {
    pub fn open(&self) -> bool {
        self.open
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let n = THEMES.len();
        match msg {
            Msg::Open => {
                (self.open, self.before) = (true, self.index);
                return vec![Out::Opened];
            }
            Msg::Next => self.index = (self.index + 1) % n,
            Msg::Prev => self.index = (self.index + n - 1) % n,
            Msg::Keep => {
                self.open = false;
                return vec![Out::Keep(THEMES[self.index].name)];
            }
            Msg::Cancel => (self.open, self.index) = (false, self.before),
            Msg::Close => self.open = false,
            Msg::Show(index) => (self.index, self.before) = (index % n, index % n),
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
