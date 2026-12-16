//! The font list of the theme picker as a component (COMP-1, COMP-4; docs/zendo/fonts-tip.md): the
//! recommended fonts on the machine, set in the terminal by the recipe of the terminal, without
//! the agent. It asks the runtime with its own commands, which the root wraps in `Cmd::Fonts`, and
//! the runtime answers with its messages (COMP-5, COMP-6); the root wraps its safe command in
//! `SafeCmd::Fonts`, which gets no answer (COMMAND-9). A key or a click that the closed list
//! does not take goes back to the parent (COMP-3).
use std::iter;
use std::path::PathBuf;

/// A recommended font on the machine, as the runtime found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    /// The family name, which the recipe sets in the terminal.
    pub family: String,
    /// The name that the list shows.
    pub name: String,
}

/// The state of the font list.
#[derive(Default)]
pub struct FontTip {
    /// The folders where fonts are on the machine; a test sets its own.
    dirs: Vec<PathBuf>,
    /// The file of the recipes; a test sets its own.
    recipes: PathBuf,
    /// The name of the current terminal (FONT-42).
    terminal: String,
    /// The recommended fonts on the machine; zendo looks when the picker opens.
    installed: Vec<Font>,
    /// A recommended font is not on the machine.
    missing: bool,
    /// The recipe of the terminal is there and passes its check (FONT-34).
    works: bool,
    /// The font that zendo set last, from the recipe.
    current: Option<String>,
    /// The open list, and its selected font (FONT-36).
    list: Option<usize>,
}

/// A key of the theme picker, as the open list takes it: the parent maps the keymap to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The next font of the list.
    Down,
    /// The previous font of the list.
    Up,
    /// Set the selected font.
    Keep,
    /// Close the list.
    Close,
    /// Any other key: the open list takes it and does nothing.
    Other,
}

/// A message of the font list.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Where the fonts and the recipes are on this machine, and the name of its terminal.
    Place {
        dirs: Vec<PathBuf>,
        recipes: PathBuf,
        terminal: String,
    },
    /// The theme picker opened: the list closes, and the runtime looks at the fonts (FONT-34).
    Look,
    /// What the runtime found: the recommended fonts on the machine, whether one is missing,
    /// whether the recipe of the terminal works, and the font that it set last (FONT-34).
    Seen {
        installed: Vec<Font>,
        missing: bool,
        works: bool,
        current: Option<String>,
    },
    /// `f` or a click on the button: the list opens at the current font (FONT-36).
    Open,
    /// A key while the theme picker has the focus.
    Key(Key),
    /// A click on the font of the list at this index (FONT-36).
    Pick(usize),
    /// The answer of the runtime: the recipe set the font `family`, named `name` in the list,
    /// with an escape sequence that the terminal has to get, or it failed (FONT-35, FONT-38).
    Set {
        family: String,
        name: String,
        result: Result<Option<String>, String>,
    },
}

/// A command of the font list for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Look at the fonts in `dirs` and at the recipe of `terminal` in the file `recipes`; the
    /// answer is `Msg::Seen` (FONT-34).
    Look {
        dirs: Vec<PathBuf>,
        recipes: PathBuf,
        terminal: String,
    },
    /// Set the font `family` in `terminal` by its recipe; the answer is `Msg::Set` (FONT-35).
    Set {
        recipes: PathBuf,
        terminal: String,
        family: String,
        name: String,
    },
}

/// A command of the font list that gets no answer: the writer of the frames owns its work
/// (COMMAND-9, ADR 0042).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeCmd {
    /// An escape sequence of the recipe for the terminal of zendo: the loop writes it between
    /// two frames.
    Escape(String),
}

/// What the font list tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// A safe command for the runtime (COMP-6, COMMAND-9).
    Safe(SafeCmd),
    /// A line for the flash line (FONT-38).
    Flash(String),
    /// The list is closed: the key or the click is for the parent (COMP-3).
    Unused,
}

/// What the screen shows of the font list under the themes (VIEW-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The tip with `zendo setup fonts`: a font is missing or the recipe does not work (FONT-37).
    pub tip: bool,
    /// The button of the list with the font that zendo set last, while the list can show
    /// (FONT-34).
    pub button: Option<String>,
    /// The fonts of the open list; none while it is closed (FONT-36).
    pub items: Vec<Item>,
}

/// A font of the open list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub selected: bool,
}

impl FontTip {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Place {
                dirs,
                recipes,
                terminal,
            } => (self.dirs, self.recipes, self.terminal) = (dirs, recipes, terminal),
            Msg::Look => return vec![self.look()],
            Msg::Seen {
                installed,
                missing,
                works,
                current,
            } => {
                (self.installed, self.missing, self.works, self.current) =
                    (installed, missing, works, current)
            }
            Msg::Open => self.open(),
            Msg::Key(key) => return self.key(key),
            Msg::Pick(i) if self.list.is_some() => return self.set(i).into_iter().collect(),
            Msg::Pick(_) => return vec![Out::Unused],
            Msg::Set {
                family,
                name,
                result,
            } => return self.done(family, &name, result),
        }
        Vec::new()
    }

    /// The list closes, and the runtime looks at the fonts of the place (FONT-34).
    fn look(&mut self) -> Out {
        self.list = None;
        Out::Do(Cmd::Look {
            dirs: self.dirs.clone(),
            recipes: self.recipes.clone(),
            terminal: self.terminal.clone(),
        })
    }

    /// The list opens at the current font, while it can show (FONT-36).
    fn open(&mut self) {
        if self.shows_list() {
            let at = self
                .installed
                .iter()
                .position(|f| Some(&f.family) == self.current.as_ref());
            self.list = Some(at.unwrap_or(0));
        }
    }

    /// A key: the open list moves, keeps and closes; a closed list leaves it to the parent.
    fn key(&mut self, key: Key) -> Vec<Out> {
        let Some(i) = self.list else {
            return vec![Out::Unused];
        };
        let n = self.installed.len().max(1);
        match key {
            Key::Down => self.list = Some((i + 1) % n),
            Key::Up => self.list = Some((i + n - 1) % n),
            Key::Keep => return self.set(i).into_iter().collect(),
            Key::Close => self.list = None,
            Key::Other => {}
        }
        Vec::new()
    }

    /// The list closes, and the runtime sets the font `i` by the recipe, without the agent
    /// (FONT-35).
    fn set(&mut self, i: usize) -> Option<Out> {
        self.list = None;
        let font = self.installed.get(i)?;
        Some(Out::Do(Cmd::Set {
            recipes: self.recipes.clone(),
            terminal: self.terminal.clone(),
            family: font.family.clone(),
            name: font.name.clone(),
        }))
    }

    /// The recipe set the font, with an escape sequence that the terminal has to get, or it
    /// failed: the failure goes to the flash line with the repair (FONT-38).
    fn done(
        &mut self,
        family: String,
        name: &str,
        result: Result<Option<String>, String>,
    ) -> Vec<Out> {
        match result {
            Ok(escape) => {
                self.current = Some(family);
                let flash = Out::Flash(format!("Font: {name}"));
                iter::once(flash)
                    .chain(escape.map(|e| Out::Safe(SafeCmd::Escape(e))))
                    .collect()
            }
            Err(e) => vec![Out::Flash(format!(
                "The font recipe failed: {e}. Run `zendo doctor --fix --agent`."
            ))],
        }
    }

    /// The font list shows: a working recipe and a recommended font on the machine (FONT-34).
    fn shows_list(&self) -> bool {
        self.works && !self.installed.is_empty()
    }

    /// What the screen shows (VIEW-1): the tip, the button, and the open list.
    pub fn view(&self) -> Shown {
        let label = || {
            format!(
                "Font  [ {} ▾ ]",
                self.current.as_deref().unwrap_or("choose")
            )
        };
        let item = |(i, f): (usize, &Font)| Item {
            name: f.name.clone(),
            selected: Some(i) == self.list,
        };
        let items = match self.list {
            Some(_) => self.installed.iter().enumerate().map(item).collect(),
            None => Vec::new(),
        };
        Shown {
            tip: self.missing || !self.works,
            button: self.shows_list().then(label),
            items,
        }
    }
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
