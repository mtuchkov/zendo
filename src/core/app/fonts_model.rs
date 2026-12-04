//! The model of the font list of the theme picker (docs/zendo/fonts-tip.md): the root asks the
//! runtime with it (`fonts.rs`).
use crate::core::app::*;
use crate::setup::fonts::{self, Font};

/// The state of the font list.
pub struct FontTip {
    /// The folders where fonts are on the machine; a test sets its own.
    dirs: Vec<PathBuf>,
    /// The file of the recipes; a test sets its own.
    recipes: PathBuf,
    /// The name of the current terminal (FONT-42).
    terminal: String,
    /// The recommended fonts on the machine; zendo looks when the picker opens.
    installed: Vec<&'static Font<'static>>,
    /// A recommended font is not on the machine.
    missing: bool,
    /// The recipe of the terminal is there and passes its check (FONT-34).
    works: bool,
    /// The font that zendo set last, from the recipe.
    current: Option<String>,
    /// The open list, and its selected font (FONT-36).
    list: Option<usize>,
}

impl Default for FontTip {
    /// No folder and no terminal: the start of the program tells them (`Msg::Place`).
    fn default() -> Self {
        Self { dirs: Vec::new(), recipes: PathBuf::new(), terminal: String::new(), installed: Vec::new(), missing: false, works: false, current: None, list: None }
    }
}

/// A message of the font list.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Where the fonts and the recipes are on this machine, and the name of its terminal.
    Place { dirs: Vec<PathBuf>, recipes: PathBuf, terminal: String },
    /// What the runtime found: the names of the recommended fonts that are not on the machine,
    /// whether the recipe of the terminal works, and the font that it set last (FONT-34).
    Seen { missing: Vec<String>, works: bool, current: Option<String> },
    /// The list opens at the current font (FONT-36); it closes.
    Open,
    Close,
    /// The next or the previous font of the list.
    Step { down: bool },
    /// The recipe set the font `family`.
    Set(String),
}

impl FontTip {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Place { dirs, recipes, terminal } => (self.dirs, self.recipes, self.terminal) = (dirs, recipes, terminal),
            Msg::Seen { missing, works, current } => {
                self.missing = !missing.is_empty();
                self.installed = fonts::FONTS.iter().filter(|f| !missing.iter().any(|name| name == f.name)).collect();
                (self.works, self.current) = (works, current);
            }
            Msg::Open if self.shows_list() => {
                let at = self.installed.iter().position(|f| Some(f.family) == self.current.as_deref());
                self.list = Some(at.unwrap_or(0));
            }
            Msg::Open => {}
            Msg::Close => self.list = None,
            Msg::Step { down } => {
                let n = self.installed.len().max(1);
                self.list = self.list.map(|i| if down { (i + 1) % n } else { (i + n - 1) % n });
            }
            Msg::Set(family) => self.current = Some(family),
        }
    }

    /// The font list shows: a working recipe and a recommended font on the machine (FONT-34).
    pub fn shows_list(&self) -> bool {
        self.works && !self.installed.is_empty()
    }

    /// The file of the recipes.
    pub fn recipes(&self) -> &Path {
        &self.recipes
    }

    /// The folders where fonts are on the machine.
    pub fn dirs(&self) -> &[PathBuf] {
        &self.dirs
    }

    /// The name of the current terminal (FONT-42).
    pub fn terminal(&self) -> &str {
        &self.terminal
    }

    /// The recommended fonts on the machine.
    pub fn installed(&self) -> &[&'static Font<'static>] {
        &self.installed
    }

    /// A recommended font is not on the machine, or the recipe of the terminal does not work.
    pub fn lacks(&self) -> bool {
        self.missing || !self.works
    }

    /// The font that zendo set last.
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// The selected font of the open list.
    pub fn list(&self) -> Option<usize> {
        self.list
    }
}
