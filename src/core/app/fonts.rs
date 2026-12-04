//! The font list of the theme picker (docs/zendo/fonts-tip.md): the recommended fonts on the
//! machine, set in the terminal by the recipe of the terminal, without the agent.
use super::*;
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

/// The picker opens: the runtime looks at the fonts on the machine and at the recipe of the
/// terminal; the list shows with its answer.
pub(crate) fn look_at_fonts(app: &mut App, cmds: &mut Commands) {
    app.font_tip.update(Msg::Close);
    let tip = &app.font_tip;
    cmds.push(Cmd::LookAtFonts { dirs: tip.dirs.clone(), recipes: tip.recipes.clone(), terminal: tip.terminal.clone() });
}

/// What the runtime found: the names of the recommended fonts that are not on the machine,
/// whether the recipe of the terminal works, and the font that it set last (FONT-34).
pub(crate) fn fonts_seen(app: &mut App, missing: &[String], works: bool, current: Option<String>) {
    app.font_tip.update(Msg::Seen { missing: missing.to_vec(), works, current });
}

/// `f` or a click on the font list: the list opens at the current font (FONT-36).
pub(super) fn open_font_list(app: &mut App) {
    app.font_tip.update(Msg::Open);
}

/// A key while the font list is open: the keys of the theme picker move, keep and close it.
pub(super) fn key_font_list(app: &mut App, cmds: &mut Commands, k: KeyEvent, i: usize) {
    match (k.code, app.keys.get::<crate::keys::ThemeAct>(&k)) {
        (_, Some(crate::keys::ThemeAct::Down)) => app.font_tip.update(Msg::Step { down: true }),
        (_, Some(crate::keys::ThemeAct::Up)) => app.font_tip.update(Msg::Step { down: false }),
        (_, Some(crate::keys::ThemeAct::Keep)) => set_font(app, cmds, i),
        (KeyCode::Esc, _) | (_, Some(crate::keys::ThemeAct::Cancel)) | (_, Some(crate::keys::ThemeAct::Font)) => app.font_tip.update(Msg::Close),
        _ => {}
    }
}

/// A click on a font of the open list.
pub(super) fn click_font_list(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let hit = p.find(|t| if let Target::FontItem(i) = t { Some(*i) } else { None });
    hit.inspect(|i| set_font(app, cmds, *i)).is_some()
}

/// Ask the runtime to set the font in the terminal by the recipe, without the agent
/// (FONT-35).
pub fn set_font(app: &mut App, cmds: &mut Commands, i: usize) {
    app.font_tip.update(Msg::Close);
    let Some(font) = app.font_tip.installed.get(i).copied() else { return };
    let tip = &app.font_tip;
    cmds.push(Cmd::SetFont { recipes: tip.recipes.clone(), terminal: tip.terminal.clone(), family: font.family.to_string(), name: font.name.to_string() });
}

/// The recipe set the font, with an escape sequence that the terminal has to get, or it
/// failed: the failure goes to the flash line with the repair (FONT-38).
pub(crate) fn font_set(app: &mut App, cmds: &mut Commands, family: String, name: &str, result: Result<Option<String>, String>) {
    match result {
        Ok(escape) => {
            app.font_tip.update(Msg::Set(family));
            crate::core::app::info::flash(app, format!("Font: {name}"));
            cmds.root.extend(escape.map(Cmd::Escape));
        }
        Err(e) => crate::core::app::info::flash(app, format!("The font recipe failed: {e}. Run `zendo doctor --fix --agent`.")),
    }
}


