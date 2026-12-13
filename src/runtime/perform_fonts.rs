//! The commands of the font list of the theme picker (docs/zendo/fonts-tip.md): the look at the
//! fonts on the machine and at the recipe of the terminal, and the set of a font by the recipe.
use crate::core::app::Msg;
use crate::core::fonts::{Cmd as FontsCmd, Font, Msg as FontsMsg};
use crate::setup::fonts::{self, recipe};
use std::path::{Path, PathBuf};

/// A command of the font list, done with the locks of the runtime in `locks`; the answer goes to
/// the font list (COMP-6).
pub(super) fn fonts(ask: FontsCmd, locks: &Path) -> Vec<Msg> {
    let answer = match ask {
        FontsCmd::Look {
            dirs,
            recipes,
            terminal,
        } => seen(&dirs, &recipes, &terminal),
        FontsCmd::Set {
            recipes,
            terminal,
            family,
            name,
        } => {
            let result = set_font(locks, &recipes, &terminal, &family);
            FontsMsg::Set {
                family,
                name,
                result,
            }
        }
        // The loop writes it to its terminal before `perform`: here it is a defect, whose failure
        // the guard gives to the core (COMMAND-2).
        FontsCmd::Escape(_) => {
            unreachable!("handled before perform: the loop writes it to the terminal")
        }
    };
    vec![Msg::Fonts(answer)]
}

/// The recommended fonts on the machine, whether one is missing, and the recipe of the terminal
/// (FONT-34).
fn seen(dirs: &[PathBuf], recipes: &Path, terminal: &str) -> FontsMsg {
    let missing = fonts::missing(fonts::FONTS, dirs);
    let on_machine = fonts::FONTS
        .iter()
        .filter(|f| !missing.iter().any(|m| m.name == f.name));
    let installed = on_machine
        .map(|f| Font {
            family: f.family.to_string(),
            name: f.name.to_string(),
        })
        .collect();
    let all = recipe::Recipes::load(recipes).unwrap_or_default();
    let own = all.get(terminal);
    let works = own.is_some_and(|r| r.check(&recipe::on_path).is_ok());
    FontsMsg::Seen {
        installed,
        missing: !missing.is_empty(),
        works,
        current: own.and_then(|r| r.font.clone()),
    }
}

/// Set the font by the recipe of the terminal, and keep it in the file of the recipes; the
/// escape sequence that the terminal has to get, if the recipe has one (FONT-35).
fn set_font(
    locks: &Path,
    recipes: &Path,
    terminal: &str,
    family: &str,
) -> Result<Option<String>, String> {
    let all = recipe::Recipes::load(recipes)?;
    let own = all
        .get(terminal)
        .ok_or_else(|| format!("no font recipe for {terminal}"))?;
    let escape = own.set(locks, family, &recipe::System)?;
    recipe::remember(locks, recipes, terminal, family)?;
    Ok(escape)
}
