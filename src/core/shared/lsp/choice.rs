//! The choice of a repository for a language server (docs/zendo/language-server-choice.md, LSP-8):
//! the lists `on` and `off` of the entry, with the paths of main checkouts. The choice reads no
//! disk: the caller gives the real folders (`Listed::through`); the write of a choice and the
//! lines of the config are in `setup::config::lsp_choice`.

use super::entry::Language;
use std::path::{Path, PathBuf};

/// The choice of a repository for a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    On,
    Off,
    NotAsked,
}

/// The full paths of the lists `on` and `off` of a language (LSP-8). `Language::listed` gives them
/// as the config names them; the caller that reads the disk gives each its real folder
/// (`through`), and so does it with the main checkout, before the choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub on: Vec<PathBuf>,
    pub off: Vec<PathBuf>,
}

impl Language {
    /// The full paths of the lists; `home` is the home folder. A path that is not a full one names
    /// no folder: it would depend on the folder where zendo starts.
    pub fn listed(&self, home: &Path) -> Listed {
        let full = |list: &[String]| {
            list.iter()
                .map(|l| expand(l, home))
                .filter(|p| p.is_absolute())
                .collect()
        };
        Listed {
            on: full(&self.on),
            off: full(&self.off),
        }
    }
}

impl Listed {
    /// Each path as `real` gives it: the folder that a link names.
    pub fn through(self, real: impl Fn(&Path) -> PathBuf) -> Listed {
        Listed {
            on: self.on.iter().map(|p| real(p)).collect(),
            off: self.off.iter().map(|p| real(p)).collect(),
        }
    }

    /// The choice of the repository whose main checkout is `main`, given as the paths of the lists
    /// are (LSP-8). Design: a path in both lists is off, as a server then does not start where the
    /// user said no.
    pub fn choice(&self, main: &Path) -> Choice {
        let main: PathBuf = main.components().collect();
        match (self.on.contains(&main), self.off.contains(&main)) {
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

#[cfg(test)]
#[path = "choice_tests.rs"]
mod tests;
