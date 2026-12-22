//! The choice of a repository for a language server on the disk (docs/zendo/language-server-choice.md,
//! LSP-8): the real folders of the paths of the lists, the move of a main checkout between the
//! lists of an entry, and the lines of the config that set a choice. The choice itself is
//! `lsp::Listed::choice`, which reads no disk.
use crate::core::shared::lsp::{Choice, Entry, Language, expand};
use std::fs;
use std::path::{Path, PathBuf};

/// The real folder of `path`, through each link; the path as it is, without `.`, where the disk
/// does not know it.
pub fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.components().collect())
}

/// The choice of the repository whose main checkout is `main` for `lang`, with the real folders of
/// the paths (LSP-8); `home` is the home folder.
pub fn choice(lang: &Language, main: &Path, home: &Path) -> Choice {
    lang.listed(home).through(real).choice(&real(main))
}

/// The path `listed` of the config names the folder `main`: the same path, or the same folder
/// through a link. A path that is not a full one names no folder: it would depend on the folder
/// where zendo starts.
fn same(listed: &str, main: &Path, home: &Path) -> bool {
    let path = expand(listed, home);
    path.is_absolute()
        && (path == main.components().collect::<PathBuf>() || real(&path) == real(main))
}

/// The path as the config names it: `~/` for a path under the home folder.
pub fn tilde(path: &Path, home: &Path) -> String {
    let homes = [Some(home.to_path_buf()), fs::canonicalize(home).ok()];
    let under = homes
        .into_iter()
        .flatten()
        .find_map(|h| path.strip_prefix(h).ok().map(Path::to_path_buf));
    match under {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Put the main checkout `main` into `on` (or `off`) of `entry`, and out of the other list; the
/// other paths stay. A list that the entry does not have comes only when the path goes into it.
pub fn set_choice(entry: &mut Entry, main: &Path, on: bool, home: &Path) {
    let without = |list: &mut Option<Vec<String>>| {
        if let Some(l) = list {
            l.retain(|p| !same(p, main, home));
        }
    };
    without(&mut entry.on);
    without(&mut entry.off);
    let list = if on { &mut entry.on } else { &mut entry.off };
    list.get_or_insert_default().push(tilde(main, home));
}

/// The lines of the config that set the choice of the language `name` for the main checkout `main`
/// (LSP-7, LSP-9).
pub fn config_lines(name: &str, main: &Path, home: &Path) -> String {
    let path = toml::Value::String(tilde(main, home));
    format!("[lsp.{name}]\non = [{path}]    # or off = [{path}] to say no")
}

#[cfg(test)]
#[path = "lsp_choice_tests.rs"]
mod tests;
