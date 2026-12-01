//! The font list of the theme picker (docs/zendo/fonts-tip.md): the recommended fonts on the
//! machine, set in the terminal by the recipe of the terminal, without the agent.
use super::*;
use crate::setup::fonts::{self, Font};

/// The state of the font list.
pub struct FontTip {
    /// The folders where fonts are on the machine; a test sets its own.
    pub dirs: Vec<PathBuf>,
    /// The file of the recipes; a test sets its own.
    pub recipes: PathBuf,
    /// The name of the current terminal (FONT-42).
    pub terminal: String,
    /// The recommended fonts on the machine; zendo looks when the picker opens.
    pub installed: Vec<&'static Font<'static>>,
    /// A recommended font is not on the machine.
    pub missing: bool,
    /// The recipe of the terminal is there and passes its check (FONT-34).
    pub works: bool,
    /// The font that zendo set last, from the recipe.
    pub current: Option<String>,
    /// The open list, and its selected font (FONT-36).
    pub list: Option<usize>,
}

impl Default for FontTip {
    /// No folder and no terminal: the start of the program tells them (`FontTip::place`).
    fn default() -> Self {
        Self { dirs: Vec::new(), recipes: PathBuf::new(), terminal: String::new(), installed: Vec::new(), missing: false, works: false, current: None, list: None }
    }
}

impl FontTip {
    /// Where the fonts and the recipes are on this machine, and the name of its terminal.
    pub fn place(&mut self, dirs: Vec<PathBuf>, recipes: PathBuf, terminal: String) {
        (self.dirs, self.recipes, self.terminal) = (dirs, recipes, terminal);
    }

    /// The font list shows: a working recipe and a recommended font on the machine (FONT-34).
    pub fn shows_list(&self) -> bool {
        self.works && !self.installed.is_empty()
    }
}

/// The picker opens: the runtime looks at the fonts on the machine and at the recipe of the
/// terminal; the list shows with its answer.
pub(crate) fn look_at_fonts(app: &mut App, cmds: &mut Commands) {
    let tip = &mut app.font_tip;
    tip.list = None;
    cmds.push(Cmd::LookAtFonts { dirs: tip.dirs.clone(), recipes: tip.recipes.clone(), terminal: tip.terminal.clone() });
}

/// What the runtime found: the names of the recommended fonts that are not on the machine,
/// whether the recipe of the terminal works, and the font that it set last (FONT-34).
pub(crate) fn fonts_seen(app: &mut App, missing: &[String], works: bool, current: Option<String>) {
    let tip = &mut app.font_tip;
    tip.missing = !missing.is_empty();
    tip.installed = fonts::FONTS.iter().filter(|f| !missing.iter().any(|name| name == f.name)).collect();
    (tip.works, tip.current) = (works, current);
}

/// `f` or a click on the font list: the list opens at the current font (FONT-36).
pub(super) fn open_font_list(app: &mut App) {
    let tip = &mut app.font_tip;
    if tip.shows_list() {
        let at = tip.installed.iter().position(|f| Some(f.family) == tip.current.as_deref());
        tip.list = Some(at.unwrap_or(0));
    }
}

/// A key while the font list is open: the keys of the theme picker move, keep and close it.
pub(super) fn key_font_list(app: &mut App, cmds: &mut Commands, k: KeyEvent, i: usize) {
    let n = app.font_tip.installed.len().max(1);
    match (k.code, app.keys.get::<crate::keys::ThemeAct>(&k)) {
        (_, Some(crate::keys::ThemeAct::Down)) => app.font_tip.list = Some((i + 1) % n),
        (_, Some(crate::keys::ThemeAct::Up)) => app.font_tip.list = Some((i + n - 1) % n),
        (_, Some(crate::keys::ThemeAct::Keep)) => set_font(app, cmds, i),
        (KeyCode::Esc, _) | (_, Some(crate::keys::ThemeAct::Cancel)) | (_, Some(crate::keys::ThemeAct::Font)) => app.font_tip.list = None,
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
    app.font_tip.list = None;
    let Some(font) = app.font_tip.installed.get(i).copied() else { return };
    let tip = &app.font_tip;
    cmds.push(Cmd::SetFont { recipes: tip.recipes.clone(), terminal: tip.terminal.clone(), family: font.family.to_string(), name: font.name.to_string() });
}

/// The recipe set the font, with an escape sequence that the terminal has to get, or it
/// failed: the failure goes to the flash line with the repair (FONT-38).
pub(crate) fn font_set(app: &mut App, cmds: &mut Commands, family: String, name: &str, result: Result<Option<String>, String>) {
    match result {
        Ok(escape) => {
            app.font_tip.current = Some(family);
            crate::core::app::info::flash(app, format!("Font: {name}"));
            cmds.root.extend(escape.map(Cmd::Escape));
        }
        Err(e) => crate::core::app::info::flash(app, format!("The font recipe failed: {e}. Run `zendo doctor --fix --agent`.")),
    }
}


