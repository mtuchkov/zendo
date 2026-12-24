//! Which files are code for the find panel: a file whose whole name, or the longest end of its name
//! after a `.`, names a syntax that zendo knows, with the plugins, other than Markdown and Plain
//! Text; as the colors of zendo, without regard to letter case and with the near syntaxes of
//! `syntaxes::ALIASES` (FIND-50).
use crate::text::syntaxes;
use std::collections::HashMap;
use std::iter;
use std::path::{Path, PathBuf};
use syntect::parsing::{SyntaxDefinition, SyntaxSet};

/// The syntaxes whose files are not code: markdown and plain text.
const NOT_CODE: [&str; 3] = ["Markdown", "MultiMarkdown", "Plain Text"];

/// The file extensions of the syntaxes that zendo knows, in lower case, each with whether its files
/// are code.
#[derive(Clone, Debug, Default)]
pub struct CodeKinds(HashMap<String, bool>);

impl CodeKinds {
    /// The extensions of the syntaxes of zendo and of the plugin definitions `plugins`, which the
    /// runtime reads from the plugin folder (`runtime::platform::syntax_load::load_plugins`). It
    /// reads only their names and extensions: it builds no syntax set.
    pub fn known(plugins: &[(PathBuf, SyntaxDefinition)]) -> Self {
        let defaults = SyntaxSet::load_defaults_newlines();
        let toml = syntaxes::toml();
        let extra = toml
            .iter()
            .chain(plugins.iter().map(|(_, def)| def))
            .map(|d| (d.name.as_str(), d.file_extensions.as_slice()));
        let known = defaults
            .syntaxes()
            .iter()
            .map(|s| (s.name.as_str(), s.file_extensions.as_slice()));
        let mut kinds = Self::of(known.chain(extra));
        for (alias, _) in syntaxes::ALIASES {
            kinds.0.entry(alias.to_string()).or_insert(true);
        }
        kinds
    }

    /// The kinds of the syntaxes given by their names and extensions. An extension is code when a
    /// syntax of code names it, as the colors take the last syntax that names it.
    pub fn of<'a>(syntaxes: impl Iterator<Item = (&'a str, &'a [String])>) -> Self {
        let mut kinds: HashMap<String, bool> = HashMap::new();
        let pairs = syntaxes.flat_map(|(name, extensions)| {
            let code = !NOT_CODE.contains(&name);
            extensions.iter().map(move |e| (e.to_lowercase(), code))
        });
        pairs.for_each(|(e, code)| *kinds.entry(e).or_insert(code) |= code);
        Self(kinds)
    }

    /// The file `path` is code: its whole name, else the longest end of its name after a `.` that
    /// a syntax names, is code. A markdown file (`md`) is never code.
    pub fn is_code(&self, path: &Path) -> bool {
        if path.extension().is_some_and(|e| e == "md") {
            return false;
        }
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_lowercase)
        else {
            return false;
        };
        let ends = name.match_indices('.').map(|(i, _)| &name[i + 1..]);
        iter::once(name.as_str())
            .chain(ends)
            .find_map(|end| self.0.get(end).copied())
            .unwrap_or(false)
    }
}

#[cfg(test)]
#[path = "code_kinds_tests.rs"]
mod tests;
