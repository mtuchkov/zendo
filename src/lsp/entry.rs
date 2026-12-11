//! The entries of `[lsp]` (docs/zendo/language-servers.md, LSP-2): the program of the server of a
//! language, the extensions of its files, the files that show that a repository has it, the command
//! that installs the server, the choice of the repositories, and the works of the server that are
//! checks (LSP-23). zendo has the entry `rust` built
//! in; a table of the user changes it key by key, and a new table adds a language.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// A table `[lsp.<lang>]` of a settings file: each key that it sets replaces the key of the
/// built-in entry; a key that it does not set is none.
/// A key that zendo does not know, as a misspelt `of`, is an error of `lsp` (PROFILE-13, CMD-17).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The program of the server and its arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// The extensions of the files that the server serves, without the dot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
    /// The names of the files that show that a repository has the language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detect: Option<Vec<String>>,
    /// The command that installs the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<Vec<String>>,
    /// The main checkouts where the server runs (LSP-8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Vec<String>>,
    /// The main checkouts where the user said no (LSP-8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off: Option<Vec<String>>,
    /// The starts of the titles of the works of the server that are checks, not indexing (LSP-23).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checks: Option<Vec<String>>,
}

/// A language: its entry with the keys of the user over the built-in keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language {
    pub name: String,
    pub command: Vec<String>,
    pub extensions: Vec<String>,
    pub detect: Vec<String>,
    pub install: Vec<String>,
    pub on: Vec<String>,
    pub off: Vec<String>,
    pub checks: Vec<String>,
}

/// The name of the built-in entry of Rust.
pub const RUST: &str = "rust";

/// The built-in entries: `rust`, with rust-analyzer, which rustup installs.
fn built_in() -> BTreeMap<String, Entry> {
    let list = |l: &[&str]| Some(l.iter().map(|s| s.to_string()).collect());
    let rust = Entry {
        command: list(&["rust-analyzer"]),
        extensions: list(&["rs"]),
        detect: list(&["Cargo.toml"]),
        install: list(&["rustup", "component", "add", "rust-analyzer"]),
        // rust-analyzer titles the work of its check after a save with the command of the check:
        // `cargo check`, or `cargo clippy` where the user set it (LSP-23).
        checks: list(&["cargo check", "cargo clippy"]),
        ..Default::default()
    };
    BTreeMap::from([(RUST.to_string(), rust)])
}

/// The entry `user` over the entry `base`: each key that `user` sets replaces the key of `base`.
fn over(base: Entry, user: &Entry) -> Entry {
    let pick = |u: &Option<Vec<String>>, b: Option<Vec<String>>| u.clone().or(b);
    Entry {
        command: pick(&user.command, base.command),
        extensions: pick(&user.extensions, base.extensions),
        detect: pick(&user.detect, base.detect),
        install: pick(&user.install, base.install),
        on: pick(&user.on, base.on),
        off: pick(&user.off, base.off),
        checks: pick(&user.checks, base.checks),
    }
}

/// Each entry of `[lsp]`: the built-in entries with the entries `user` over them, and the new
/// entries of `user`.
fn entries(user: &BTreeMap<String, Entry>) -> BTreeMap<String, Entry> {
    let mut all = built_in();
    for (name, entry) in user {
        let base = all.remove(name).unwrap_or_default();
        all.insert(name.clone(), over(base, entry));
    }
    all
}

/// The keys that a language needs and that `entry` lacks or leaves empty.
fn missing(entry: &Entry) -> Vec<&'static str> {
    let keys = [("command", &entry.command), ("extensions", &entry.extensions), ("detect", &entry.detect)];
    keys.into_iter().filter(|(_, v)| v.as_ref().is_none_or(Vec::is_empty)).map(|(k, _)| k).collect()
}

/// The languages of the entries `user` of `[lsp]` and of the built-in entries. An entry that lacks
/// a key that a language needs is no language; `problem` names it.
pub fn languages(user: &BTreeMap<String, Entry>) -> Vec<Language> {
    let whole = |(name, e): (String, Entry)| {
        missing(&e).is_empty().then(|| Language {
            name,
            command: e.command.unwrap_or_default(),
            extensions: e.extensions.unwrap_or_default(),
            detect: e.detect.unwrap_or_default(),
            install: e.install.unwrap_or_default(),
            on: e.on.unwrap_or_default(),
            off: e.off.unwrap_or_default(),
            checks: e.checks.unwrap_or_default(),
        })
    };
    entries(user).into_iter().filter_map(whole).collect()
}

/// The problem of the entries `user` of `[lsp]`: the first entry that, with the built-in keys,
/// lacks a key that a language needs (LSP-2, CMD-17).
pub fn problem(user: &BTreeMap<String, Entry>) -> Option<String> {
    entries(user).into_iter().find_map(|(name, e)| {
        let lacks = missing(&e);
        (!lacks.is_empty()).then(|| format!("lsp.{name} has no {}: a language needs command, extensions and detect", lacks.join(", ")))
    })
}

/// The language of the file `path`, by its extension.
pub fn language_of<'a>(path: &Path, langs: &'a [Language]) -> Option<&'a Language> {
    let ext = path.extension()?.to_str()?;
    langs.iter().find(|l| l.extensions.iter().any(|e| e == ext))
}

#[cfg(test)]
#[path = "entry_tests.rs"]
mod tests;
