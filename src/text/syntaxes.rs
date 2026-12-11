//! The syntaxes of zendo: those of syntect, TOML, and the plugin files that the runtime reads
//! (NOTE-21, `runtime::syntax_load`). This module does no IO: it builds the syntaxes from their
//! definitions and holds the ones of now; a load of the runtime puts new ones in (SYNTAX-5).

use crate::text::highlight::{Config, DEFAULT_LANGUAGES};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use syntect::parsing::{SyntaxDefinition, SyntaxReference, SyntaxSet};

pub(crate) struct Engine {
    pub(crate) set: SyntaxSet,
    /// The names of the syntaxes that are on.
    pub(crate) on: BTreeSet<String>,
    /// Plugin files that did not load, with the reason.
    pub(crate) problems: Vec<String>,
    /// The number of the load: a parse state of another load does not go on with these syntaxes.
    pub(crate) generation: u64,
}

const TOML_SYNTAX: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/toml.sublime-syntax"));

/// The syntaxes of now; a reload puts new ones in (SYNTAX-5).
static ENGINE: RwLock<Option<Arc<Engine>>> = RwLock::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);
/// The number of the load that the syntaxes of now came from.
static INSTALLED: AtomicU64 = AtomicU64::new(0);

/// The syntax of TOML, which syntect does not ship.
pub(crate) fn toml() -> Option<SyntaxDefinition> {
    SyntaxDefinition::load_from_str(TOML_SYNTAX, true, None).ok()
}

/// The syntaxes of syntect, TOML and the plugin definitions `defs`, each with its file, with the
/// languages of `cfg` on; `problems` are those of the files that did not load.
pub(crate) fn build_from(cfg: Option<&Config>, defs: &[(PathBuf, SyntaxDefinition)], mut problems: Vec<String>) -> Engine {
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    toml().into_iter().for_each(|def| builder.add(def));
    defs.iter().for_each(|(_, def)| builder.add(def.clone()));
    let plugin_names: Vec<String> = defs.iter().map(|(_, def)| def.name.clone()).collect();
    let set = builder.build();
    for (path, def) in defs {
        let missing = crate::text::syntax_refs::missing(def, &set);
        problems.extend(missing.into_iter().map(|m| format!("{}: refers to {m}, which zendo does not have", path.display())));
    }
    let wanted: Vec<String> = cfg.and_then(|c| c.languages.clone()).unwrap_or_else(|| DEFAULT_LANGUAGES.iter().map(|s| s.to_string()).collect());
    let mut on: BTreeSet<String> = plugin_names.into_iter().collect();
    for w in wanted {
        match find(&set, &w) {
            Some(s) => {
                on.insert(s.name.clone());
            }
            None => problems.push(format!("[highlight] languages: no syntax for \"{w}\"")),
        }
    }
    Engine { set, on, problems, generation: 0 }
}

/// The words that zendo reads as another word of a syntax: a name of a language, or a file
/// extension whose files read better in the colors of a near syntax. The find panel counts their
/// files as code too (FIND-50).
pub(crate) const ALIASES: [(&str, &str); 20] = [
    ("shell", "sh"), ("bash", "sh"), ("zsh", "sh"), ("console", "sh"), ("yml", "yaml"), ("py", "python"), ("rs", "rust"), ("golang", "go"),
    ("ts", "js"), ("tsx", "js"), ("jsx", "js"), ("mjs", "js"), ("cjs", "js"), ("typescript", "js"),
    ("ini", "properties"), ("cfg", "properties"), ("conf", "properties"), ("dockerfile", "sh"), ("containerfile", "sh"), ("env", "sh"),
];

pub(crate) fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let l = lang.trim().to_lowercase();
    let l = ALIASES.iter().find(|(a, _)| *a == l).map_or(l.as_str(), |(_, t)| t);
    set.find_syntax_by_token(l).or_else(|| set.syntaxes().iter().find(|s| s.name.to_lowercase() == l))
}

/// The syntaxes of now become `engine`, the result of the load `load`, with the next number of a
/// generation (SYNTAX-5). A load that started before the one of now is too old: it goes, so a
/// slower old load never replaces a newer one. The numbers are taken under the lock of the write:
/// a later install always has the higher generation.
pub(crate) fn install(mut engine: Engine, load: u64) {
    let mut held = ENGINE.write().unwrap_or_else(|e| e.into_inner());
    if load <= INSTALLED.load(Ordering::SeqCst) {
        return;
    }
    INSTALLED.store(load, Ordering::SeqCst);
    engine.generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    *held = Some(Arc::new(engine));
    drop(held);
    crate::text::highlight::forget();
}

/// The number of the load of the syntaxes: a cache of colors keeps it in its keys.
pub fn generation() -> u64 {
    engine().generation
}

/// The syntaxes of now.
pub(crate) fn engine() -> Arc<Engine> {
    if let Some(e) = ENGINE.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return Arc::clone(e);
    }
    // No load yet: the syntaxes of zendo, with no plugin, unless a load comes first.
    let mut held = ENGINE.write().unwrap_or_else(|e| e.into_inner());
    let generation = &GENERATION;
    Arc::clone(held.get_or_insert_with(|| {
        let mut defaults = build_from(None, &[], Vec::new());
        defaults.generation = generation.fetch_add(1, Ordering::SeqCst) + 1;
        Arc::new(defaults)
    }))
}
