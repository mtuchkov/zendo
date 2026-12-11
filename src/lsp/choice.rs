//! The choice of a repository for a language server (docs/zendo/language-server-choice.md, LSP-8):
//! the lists `on` and `off` of the entry, with the paths of main checkouts.

use super::entry::{Entry, Language};
use std::path::{Path, PathBuf};

/// The choice of a repository for a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    On,
    Off,
    NotAsked,
}

impl Language {
    /// The choice of the repository whose main checkout is `main`; `home` is the home folder
    /// (LSP-8). Design: a path in both lists is off, as a server then does not start where the
    /// user said no.
    pub fn choice(&self, main: &Path, home: &Path) -> Choice {
        let names = |list: &[String]| list.iter().any(|l| same(l, main, home));
        match (names(&self.on), names(&self.off)) {
            (_, true) => Choice::Off,
            (true, false) => Choice::On,
            (false, false) => Choice::NotAsked,
        }
    }
}

/// The path that the config names: `~/` is the home folder; a slash at the end does not count.
pub fn expand(listed: &str, home: &Path) -> PathBuf {
    let path = match listed.strip_prefix('~') {
        Some("") => home.to_path_buf(),
        Some(rest) if rest.starts_with('/') => home.join(rest.trim_start_matches('/')),
        _ => PathBuf::from(listed),
    };
    path.components().collect()
}

/// The path `listed` of the config names the folder `main`: the same path, or the same folder
/// through a link. A path that is not a full one names no folder: it would depend on the folder
/// where zendo starts.
fn same(listed: &str, main: &Path, home: &Path) -> bool {
    let path = expand(listed, home);
    if !path.is_absolute() {
        return false;
    }
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.components().collect());
    path == main.components().collect::<PathBuf>() || real(&path) == real(main)
}

/// The path as the config names it: `~/` for a path under the home folder.
pub fn tilde(path: &Path, home: &Path) -> String {
    let homes = [Some(home.to_path_buf()), std::fs::canonicalize(home).ok()];
    let under = homes.into_iter().flatten().find_map(|h| path.strip_prefix(h).ok().map(Path::to_path_buf));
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
#[path = "choice_tests.rs"]
mod tests;
