//! The theme picker as a component (COMP-1, COMP-4; PANES-15): the list of the themes beside the
//! note. It owns whether it is open, the theme that shows and the theme before it opened; the
//! parent gives the number of the themes, saves the kept theme and looks at the fonts (COMP-3).

/// The theme picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePicker {
    /// The list is open (it takes the keys of `[theme]`).
    open: bool,
    /// The theme that shows: an index of the themes.
    index: usize,
    /// The theme before the list opened: `cancel` shows it again.
    before: usize,
    /// The number of the themes, from the parent: the list goes round at its ends.
    count: usize,
}

/// What the screen draws of the theme picker (VIEW-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The theme of the note and of the panes: an index of the themes.
    pub theme: usize,
    /// The list beside the note while it is open, with the row of the theme that shows.
    pub list: Option<usize>,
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
    /// Save this theme, an index of the themes, for the repository.
    Keep(usize),
}

impl ThemePicker {
    /// A closed picker on the first of `count` themes; `count` is at least 1.
    pub fn new(count: usize) -> Self {
        Self {
            open: false,
            index: 0,
            before: 0,
            count: count.max(1),
        }
    }

    pub fn open(&self) -> bool {
        self.open
    }

    /// What the screen draws: the theme, and the list while it is open (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown {
            theme: self.index,
            list: self.open.then_some(self.index),
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let n = self.count;
        match msg {
            Msg::Open => {
                (self.open, self.before) = (true, self.index);
                return vec![Out::Opened];
            }
            Msg::Next => self.index = (self.index + 1) % n,
            Msg::Prev => self.index = (self.index + n - 1) % n,
            Msg::Keep => {
                self.open = false;
                return vec![Out::Keep(self.index)];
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
