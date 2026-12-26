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
    /// A key reaches the picker: `key` is what the keymap made of it (KEYMAP-5), and `global`
    /// says that it is a global key that the list leaves to the parent: a key with `ctrl` or
    /// `alt` that the list has no action for, or the key to quit (KEYMAP-3).
    Key {
        key: Key,
        global: bool,
    },
    /// The key that the picker offered, which the font list did not take: the picker acts on it.
    Act(Key),
    /// A click reaches the picker, on this target.
    Click(Hit),
}

/// A key of the open list, as the picker maps the keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Down,
    Up,
    Keep,
    /// `esc` or the action `cancel`.
    Cancel,
    /// The action `font`.
    Font,
    /// A key that the list has no action for.
    Other,
}

/// What a click hits, as far as the picker has to tell: a font of the font list, the button of the
/// font list, or the rest of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Font(usize),
    Button,
    Else,
}

/// What the theme picker tells its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// The list opened: the font tip looks at the fonts (FONT-37).
    Opened,
    /// Save this theme, an index of the themes, for the repository.
    Keep(usize),
    /// The list is closed: the key or the click is for the parent (COMP-3).
    Unused,
    /// The list is open and leaves the key to the global actions of the parent.
    Pass,
    /// The list is open and offers the key to the font list first; when the font list does not
    /// take it, the parent sends `Msg::Act` (COMP-7).
    Offer(Key),
    /// The list opens the font list (FONT-36).
    Font,
    /// The click is on this font of the font list (FONT-36).
    PickFont(usize),
    /// The click is in the list: no pane under it takes the focus (PANES-15).
    Held,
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

    /// The outs of a click in the open list.
    fn click(hit: Hit) -> Vec<Out> {
        match hit {
            Hit::Font(i) => vec![Out::PickFont(i)],
            Hit::Button => vec![Out::Font],
            Hit::Else => vec![Out::Held],
        }
    }

    /// The open list acts on a key that the font list did not take (PANES-48).
    fn act(&mut self, key: Key) -> Vec<Out> {
        match key {
            Key::Font => return vec![Out::Font],
            Key::Down => return self.update(Msg::Next),
            Key::Up => return self.update(Msg::Prev),
            Key::Keep => return self.update(Msg::Keep),
            Key::Cancel => return self.update(Msg::Cancel),
            Key::Other => {}
        }
        Vec::new()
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
            Msg::Key { .. } | Msg::Click(_) if !self.open => return vec![Out::Unused],
            Msg::Key { global: true, .. } => return vec![Out::Pass],
            Msg::Key { key, .. } => return vec![Out::Offer(key)],
            Msg::Click(hit) => return Self::click(hit),
            Msg::Act(key) => return self.act(key),
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
