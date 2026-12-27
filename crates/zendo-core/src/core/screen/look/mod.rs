//! The look group, the parent of the theme picker and of its font list (COMP-1, COMP-8, COMP-10):
//! the picker opens the font list and offers it each key first, and the font list gives back the
//! key that it does not take (PANES-48, FONT-36). They send each other out-messages, so they have
//! one parent below the root, which decides these messages; the root gets only what goes out of
//! the group: the theme to save, the line of the flash line, the commands for the runtime, and
//! the key or the click that the group leaves to it (COMP-3).
pub mod fonts;
pub(in crate::core::screen::look) mod picker;

use crate::core::shared::shown::LookShown;
use crate::keys::ThemeAct;
use fonts::FontTip;
use picker::ThemePicker;
use std::path::PathBuf;

/// The models of the look group.
pub struct Look {
    /// The theme picker and the theme that shows (PANES-15).
    picker: ThemePicker,
    /// The font list of the theme picker (FONT-34 to FONT-38).
    fonts: FontTip,
}

/// A message of the look group: the message of one child (COMP-5). The root builds it with the
/// functions below and names no type of a child of the group (COMP-2).
#[derive(Clone, Debug)]
pub enum Msg {
    Picker(picker::Msg),
    Fonts(fonts::Msg),
}

impl Msg {
    /// The theme picker opens, and the font list looks at the fonts (PANES-15, FONT-34).
    pub fn open() -> Self {
        Msg::Picker(picker::Msg::Open)
    }

    /// The theme picker closes, and the theme that shows stays, not saved: another panel takes
    /// the screen (PANES-15).
    pub fn close() -> Self {
        Msg::Picker(picker::Msg::Close)
    }

    /// The saved state names the theme `index`, an index of the themes.
    pub fn show(index: usize) -> Self {
        Msg::Picker(picker::Msg::Show(index))
    }

    /// A key reaches the theme picker (PANES-48): `esc`, and the action of the keymap for it
    /// (KEYMAP-5); `global` says that the key is for the global actions of the parent (KEYMAP-3).
    pub fn key(esc: bool, act: Option<ThemeAct>, global: bool) -> Self {
        let key = picker_key(esc, act);
        Msg::Picker(picker::Msg::Key { key, global })
    }

    /// A click reaches the theme picker: on the font `font` of the font list, on the button of
    /// the font list, or else on the rest of the screen (FONT-36).
    pub fn click(font: Option<usize>, button: bool) -> Self {
        let hit = match font {
            Some(i) => picker::Hit::Font(i),
            None if button => picker::Hit::Button,
            None => picker::Hit::Else,
        };
        Msg::Picker(picker::Msg::Click(hit))
    }

    /// Where the fonts and the recipes are on this machine, and the name of its terminal
    /// (FONT-34, FONT-42).
    pub fn place(dirs: Vec<PathBuf>, recipes: PathBuf, terminal: String) -> Self {
        Msg::Fonts(fonts::Msg::Place {
            dirs,
            recipes,
            terminal,
        })
    }
}

impl From<picker::Msg> for Msg {
    fn from(msg: picker::Msg) -> Self {
        Msg::Picker(msg)
    }
}

impl From<fonts::Msg> for Msg {
    fn from(msg: fonts::Msg) -> Self {
        Msg::Fonts(msg)
    }
}

/// The key of the picker for `esc` and the action of the keymap: the action `font` comes first,
/// as the font list takes it (PANES-48).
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

/// A key of the theme picker as the font list takes it: the keys of the theme picker move, keep
/// and close the open list (FONT-36).
fn font_key(key: picker::Key) -> fonts::Key {
    match key {
        picker::Key::Down => fonts::Key::Down,
        picker::Key::Up => fonts::Key::Up,
        picker::Key::Keep => fonts::Key::Keep,
        picker::Key::Cancel | picker::Key::Font => fonts::Key::Close,
        picker::Key::Other => fonts::Key::Other,
    }
}

/// A command of the group for the runtime (COMP-6): a command of the font list, under the kind
/// that the parent needs for the order of its commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Look at the fonts and at the recipe of the terminal (FONT-34): it only reads.
    Look(fonts::Cmd),
    /// Set a font by the recipe (FONT-35): it writes the file of the recipes, so it keeps its
    /// order among the writes.
    Set(fonts::Cmd),
}

/// A command of the group that gets no answer (COMMAND-9, ADR 0042).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeCmd {
    /// An escape sequence of the recipe, which the loop writes to the terminal between two
    /// frames (FONT-35).
    Fonts(fonts::SafeCmd),
}

/// What the screen draws of the theme picker (VIEW-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The theme of the note and of the panes: an index of the themes.
    pub theme: usize,
    /// The list beside the note while it is open, with the row of the theme that shows.
    pub list: Option<usize>,
}

/// What the screen shows of the font list under the themes (VIEW-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonts {
    /// The tip with `zendo setup fonts`: a font is missing or the recipe does not work (FONT-37).
    pub tip: bool,
    /// The button of the list with the font that zendo set last, while the list can show
    /// (FONT-34).
    pub button: Option<String>,
    /// The names of the fonts of the open list; none while it is closed (FONT-36).
    pub items: Vec<String>,
    /// The selected font of the open list, an index of `items`.
    pub selected: Option<usize>,
}

/// What the look group tells its parent: what its children tell, but the messages between them,
/// which the group decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Save this theme, an index of the themes, for the repository.
    Keep(usize),
    /// Give the command to the runtime (COMP-6).
    Ask(Cmd),
    /// Give the safe command to the runtime (COMP-6, COMMAND-9).
    Safe(SafeCmd),
    /// A line for the flash line (FONT-38).
    Flash(String),
    /// The picker is closed: the key or the click is for the parent (COMP-3).
    Unused,
    /// The picker is open and leaves the key to the global actions of the parent (KEYMAP-3).
    Pass,
    /// The click is in the open picker: no pane under it takes the focus (PANES-15).
    Held,
    /// The picker opened or closed: the fact that chooses the receiver of a key or a click, which
    /// the root keeps (D-R1-2).
    Shown(LookShown),
}

impl Look {
    /// A closed picker on the first of `count` themes, and a font list with no place yet.
    pub fn new(count: usize) -> Self {
        Look {
            picker: ThemePicker::new(count),
            fonts: FontTip::default(),
        }
    }

    /// The theme picker is open: it takes the keys of `[theme]` (PANES-15).
    pub fn open(&self) -> bool {
        self.picker.open()
    }

    /// What the screen draws of the theme picker: the theme, and the list while it is open
    /// (VIEW-1).
    pub fn view(&self) -> Shown {
        let shown = self.picker.view();
        Shown {
            theme: shown.theme,
            list: shown.list,
        }
    }

    /// What the screen shows of the font list: the tip, the button, and the open list (VIEW-1,
    /// FONT-34, FONT-36, FONT-37).
    pub fn fonts(&self) -> Fonts {
        let shown = self.fonts.view();
        Fonts {
            tip: shown.tip,
            button: shown.button,
            items: shown.items,
            selected: shown.selected,
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let before = self.open();
        let mut outs = match msg {
            Msg::Picker(msg) => self.picker_msg(msg),
            Msg::Fonts(msg) => self.fonts_msg(msg).unwrap_or_default(),
        };
        if self.open() != before {
            outs.push(Out::Shown(LookShown { open: self.open() }));
        }
        outs
    }

    /// A message of the theme picker: its open makes the font list look at the fonts (FONT-34),
    /// its key goes to the font list first and comes back to the picker when the font list does
    /// not take it (PANES-48, COMP-7), and its click on a font or on the button goes to the font
    /// list (FONT-36).
    fn picker_msg(&mut self, msg: picker::Msg) -> Vec<Out> {
        let outs = self.picker.update(msg).into_iter();
        outs.flat_map(|out| match out {
            picker::Out::Opened => self.fonts_msg(fonts::Msg::Look).unwrap_or_default(),
            picker::Out::Font => self.fonts_msg(fonts::Msg::Open).unwrap_or_default(),
            picker::Out::PickFont(i) => self
                .fonts_msg(fonts::Msg::Pick(i))
                .unwrap_or_else(|| vec![Out::Held]),
            picker::Out::Offer(key) => self
                .fonts_msg(fonts::Msg::Key(font_key(key)))
                .unwrap_or_else(|| self.picker_msg(picker::Msg::Act(key))),
            picker::Out::Keep(index) => vec![Out::Keep(index)],
            picker::Out::Unused => vec![Out::Unused],
            picker::Out::Pass => vec![Out::Pass],
            picker::Out::Held => vec![Out::Held],
        })
        .collect()
    }

    /// A message of the font list, and its outs for the parent; none when the closed list leaves
    /// the key or the click (COMP-3).
    fn fonts_msg(&mut self, msg: fonts::Msg) -> Option<Vec<Out>> {
        let outs = self.fonts.update(msg);
        if outs.contains(&fonts::Out::Unused) {
            return None;
        }
        let out = |out: fonts::Out| match out {
            // Each command of the font list gets its kind here, with no arm for the rest: a new
            // command has to say whether it only reads or keeps its order as a write.
            fonts::Out::Do(ask @ fonts::Cmd::Look { .. }) => Some(Out::Ask(Cmd::Look(ask))),
            fonts::Out::Do(ask @ fonts::Cmd::Set { .. }) => Some(Out::Ask(Cmd::Set(ask))),
            fonts::Out::Safe(ask) => Some(Out::Safe(SafeCmd::Fonts(ask))),
            fonts::Out::Flash(text) => Some(Out::Flash(text)),
            fonts::Out::Unused => None,
        };
        Some(outs.into_iter().filter_map(out).collect())
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
