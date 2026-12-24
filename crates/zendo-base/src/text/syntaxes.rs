//! The syntaxes of zendo: those of syntect, TOML, and the plugin files that the runtime reads
//! (NOTE-21, `runtime::platform::syntax_load`). This module does no IO: it builds the syntaxes from
//! their definitions and holds the ones of now; a load of the runtime puts new ones in (SYNTAX-5).

use crate::text::highlight::{Cache, Config, DEFAULT_LANGUAGES};
use crate::text::syntax_refs;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use syntect::parsing::{SyntaxDefinition, SyntaxReference, SyntaxSet};

pub struct Engine {
    pub(crate) set: SyntaxSet,
    /// The names of the syntaxes that are on.
    pub(crate) on: BTreeSet<String>,
    /// Plugin files that did not load, with the reason.
    pub(crate) problems: Vec<String>,
    /// The number of the load: a parse state of another load does not go on with these syntaxes.
    pub(crate) generation: u64,
    /// Whether these are the syntaxes of zendo: no plugin file, no problem, the default languages.
    plain: bool,
}

impl Engine {
    /// The names of the syntaxes that are on.
    pub fn on(&self) -> &BTreeSet<String> {
        &self.on
    }

    /// The plugin files that did not load, with the reason.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The names of the syntaxes that are on and the problems, for `zendo doctor`.
    pub fn into_report(self) -> (Vec<String>, Vec<String>) {
        (self.on.into_iter().collect(), self.problems)
    }
}

const TOML_SYNTAX: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/toml.sublime-syntax"
));

/// The syntaxes of the process: those that the highlight of the app uses. A test that loads
/// syntaxes uses syntaxes of its own, so the syntaxes of the other tests stay.
pub static PROCESS: Syntaxes = Syntaxes::new();

/// The syntaxes of now, the numbers of their loads and the pieces that the highlight found with
/// them; a reload puts new ones in (SYNTAX-5).
pub struct Syntaxes {
    engine: RwLock<Option<Arc<Engine>>>,
    generation: AtomicU64,
    /// The number of the load that the syntaxes of now came from.
    installed: AtomicU64,
    /// The pieces of the code that the highlight found with these syntaxes.
    pub(crate) cache: OnceLock<Mutex<Cache>>,
}

/// The syntax of TOML, which syntect does not ship.
pub(crate) fn toml() -> Option<SyntaxDefinition> {
    SyntaxDefinition::load_from_str(TOML_SYNTAX, true, None).ok()
}

/// The syntaxes of syntect, TOML and the plugin definitions `defs`, each with its file, with the
/// languages of `cfg` on; `problems` are those of the files that did not load.
pub fn build_from(
    cfg: Option<&Config>,
    defs: &[(PathBuf, SyntaxDefinition)],
    mut problems: Vec<String>,
) -> Engine {
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    toml().into_iter().for_each(|def| builder.add(def));
    defs.iter().for_each(|(_, def)| builder.add(def.clone()));
    let plugin_names: Vec<String> = defs.iter().map(|(_, def)| def.name.clone()).collect();
    let set = builder.build();
    for (path, def) in defs {
        let missing = syntax_refs::missing(def, &set);
        problems.extend(missing.into_iter().map(|m| {
            format!(
                "{}: refers to {m}, which zendo does not have",
                path.display()
            )
        }));
    }
    let wanted: Vec<String> = cfg
        .and_then(|c| c.languages.clone())
        .unwrap_or_else(|| DEFAULT_LANGUAGES.iter().map(|s| s.to_string()).collect());
    let wanted_default = wanted == DEFAULT_LANGUAGES;
    let mut on: BTreeSet<String> = plugin_names.into_iter().collect();
    for w in wanted {
        match find(&set, &w) {
            Some(s) => {
                on.insert(s.name.clone());
            }
            None => problems.push(format!("[highlight] languages: no syntax for \"{w}\"")),
        }
    }
    let plain = defs.is_empty() && problems.is_empty() && wanted_default;
    Engine {
        set,
        on,
        problems,
        generation: 0,
        plain,
    }
}

/// The words that zendo reads as another word of a syntax: a name of a language, or a file
/// extension whose files read better in the colors of a near syntax. The find panel counts their
/// files as code too (FIND-50).
pub(crate) const ALIASES: [(&str, &str); 20] = [
    ("shell", "sh"),
    ("bash", "sh"),
    ("zsh", "sh"),
    ("console", "sh"),
    ("yml", "yaml"),
    ("py", "python"),
    ("rs", "rust"),
    ("golang", "go"),
    ("ts", "js"),
    ("tsx", "js"),
    ("jsx", "js"),
    ("mjs", "js"),
    ("cjs", "js"),
    ("typescript", "js"),
    ("ini", "properties"),
    ("cfg", "properties"),
    ("conf", "properties"),
    ("dockerfile", "sh"),
    ("containerfile", "sh"),
    ("env", "sh"),
];

pub(crate) fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let l = lang.trim().to_lowercase();
    let l = ALIASES
        .iter()
        .find(|(a, _)| *a == l)
        .map_or(l.as_str(), |(_, t)| t);
    set.find_syntax_by_token(l)
        .or_else(|| set.syntaxes().iter().find(|s| s.name.to_lowercase() == l))
}

impl Syntaxes {
    /// Syntaxes with no load yet: the first look builds the syntaxes of zendo.
    pub const fn new() -> Self {
        Self {
            engine: RwLock::new(None),
            generation: AtomicU64::new(0),
            installed: AtomicU64::new(0),
            cache: OnceLock::new(),
        }
    }

    /// The syntaxes of now become `engine`, the result of the load `load`, with the next number of
    /// a generation (SYNTAX-5). A load that started before the one of now is too old: it goes, so
    /// a slower old load never replaces a newer one. The numbers are taken under the lock of the
    /// write: a later install always has the higher generation. The syntaxes of zendo that come
    /// over the syntaxes of zendo change nothing: those of now stay, with their generation and
    /// their pieces.
    pub fn install(&self, mut engine: Engine, load: u64) {
        let mut held = self.engine.write().unwrap();
        if load <= self.installed.load(Ordering::SeqCst) {
            return;
        }
        self.installed.store(load, Ordering::SeqCst);
        if engine.plain && held.as_ref().is_some_and(|now| now.plain) {
            return;
        }
        engine.generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        *held = Some(Arc::new(engine));
        drop(held);
        self.forget();
    }

    /// The number of the load of the syntaxes: a cache of colors keeps it in its keys.
    pub fn generation(&self) -> u64 {
        self.engine().generation
    }

    /// The syntaxes of now.
    pub(crate) fn engine(&self) -> Arc<Engine> {
        if let Some(e) = self.engine.read().unwrap().as_ref() {
            return Arc::clone(e);
        }
        // No load yet: the syntaxes of zendo, with no plugin, unless a load comes first.
        let mut held = self.engine.write().unwrap();
        Arc::clone(held.get_or_insert_with(|| {
            let mut defaults = build_from(None, &[], Vec::new());
            defaults.generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
            Arc::new(defaults)
        }))
    }

    /// Forget the pieces of the last syntaxes: a reload of the syntaxes calls it (SYNTAX-5).
    fn forget(&self) {
        if let Some(c) = self.cache.get() {
            c.lock().unwrap().clear();
        }
    }
}

impl Default for Syntaxes {
    fn default() -> Self {
        Self::new()
    }
}

/// The number of the load of the syntaxes of the process: a cache of colors keeps it in its keys.
pub fn generation() -> u64 {
    PROCESS.generation()
}

#[cfg(test)]
#[path = "syntaxes_tests.rs"]
mod tests;
