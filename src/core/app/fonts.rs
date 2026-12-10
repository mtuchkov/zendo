//! The font list of the theme picker (docs/zendo/fonts-tip.md): the recommended fonts on the
//! machine, set in the terminal by the recipe of the terminal, without the agent.
use super::*;

#[path = "fonts_model.rs"]
mod model;
pub use model::{FontTip, Msg};

/// The picker opens: the runtime looks at the fonts on the machine and at the recipe of the
/// terminal; the list shows with its answer.
pub(crate) fn look_at_fonts(app: &mut App, cmds: &mut Commands) {
    app.font_tip.update(Msg::Close);
    let tip = &app.font_tip;
    cmds.push(Cmd::LookAtFonts { dirs: tip.dirs().to_vec(), recipes: tip.recipes().to_path_buf(), terminal: tip.terminal().to_string() });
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
    let Some(font) = app.font_tip.installed().get(i).copied() else { return };
    let tip = &app.font_tip;
    cmds.push(Cmd::SetFont { recipes: tip.recipes().to_path_buf(), terminal: tip.terminal().to_string(), family: font.family.to_string(), name: font.name.to_string() });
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


