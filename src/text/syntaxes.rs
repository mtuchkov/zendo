//! The syntaxes of zendo: those of syntect, TOML, and the plugin files of `~/.zendo/syntaxes/`
//! (NOTE-21). A reload builds them again while zendo runs (SYNTAX-5).

use crate::text::highlight::{Config, DEFAULT_LANGUAGES};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use syntect::parsing::{SyntaxReference, SyntaxSet};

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
/// The config and the plugin folder of the last `init`: a reload builds from them again.
static SETUP: Mutex<Option<(Option<Config>, PathBuf)>> = Mutex::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn plugin_dir() -> PathBuf {
    crate::setup::config::config_dir().join("syntaxes")
}

pub(crate) fn build(cfg: Option<&Config>, plugins: &Path) -> Engine {
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    // syntect ships no TOML.
    if let Ok(def) = syntect::parsing::SyntaxDefinition::load_from_str(TOML_SYNTAX, true, None) {
        builder.add(def);
    }
    let (defs, mut problems) = load_plugins(plugins);
    defs.iter().for_each(|(_, def)| builder.add(def.clone()));
    let plugin_names: Vec<String> = defs.iter().map(|(_, def)| def.name.clone()).collect();
    let set = builder.build();
    for (path, def) in &defs {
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

/// The plugin files of `dir` that load, with their paths, and the reason of each file that does not.
fn load_plugins(dir: &Path) -> (Vec<(PathBuf, syntect::parsing::SyntaxDefinition)>, Vec<String>) {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "sublime-syntax")).collect();
    paths.sort();
    let load = |p: &PathBuf| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| syntect::parsing::SyntaxDefinition::load_from_str(&t, true, None).map_err(|e| e.to_string()));
    let (mut defs, mut problems) = (Vec::new(), Vec::new());
    for p in paths {
        match load(&p) {
            Ok(def) => defs.push((p, def)),
            Err(e) => problems.push(format!("{}: {e}", p.display())),
        }
    }
    (defs, problems)
}

pub(crate) fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let l = lang.trim().to_lowercase();
    let l = match l.as_str() {
        "shell" | "bash" | "zsh" | "sh" | "console" => "sh",
        "yml" => "yaml",
        "py" => "python",
        "rs" => "rust",
        "golang" => "go",
        // Near enough: a whole file of these reads better with the colors of the other.
        "ts" | "tsx" | "jsx" | "mjs" | "cjs" | "typescript" => "js",
        "ini" | "cfg" | "conf" => "properties",
        "dockerfile" | "containerfile" | "env" => "sh",
        other => other,
    };
    set.find_syntax_by_token(l).or_else(|| set.syntaxes().iter().find(|s| s.name.to_lowercase() == l))
}

/// Set up the languages from the config and the plugin folder. Without a call, the defaults apply.
/// The first call wins.
pub fn init(cfg: Option<&Config>) {
    init_at(cfg, plugin_dir());
}

/// `init` with the plugin folder `dir`.
pub fn init_at(cfg: Option<&Config>, dir: PathBuf) {
    let mut setup = SETUP.lock().unwrap_or_else(|e| e.into_inner());
    if setup.is_none() {
        *setup = Some((cfg.cloned(), dir));
        drop(setup);
        reload();
    }
}

/// Build the syntaxes again from the config of `init` and the files of the plugin folder, and
/// forget the pieces of the last ones (SYNTAX-5).
pub fn reload() {
    let (cfg, dir) = SETUP.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| (None, plugin_dir()));
    let mut engine = build(cfg.as_ref(), &dir);
    // The number changes with the syntaxes, not before them: a key with the new number never holds
    // the colors of the old syntaxes.
    engine.generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    *ENGINE.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(engine));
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
    reload();
    engine()
}

/// The plugin folder of `init`.
pub(crate) fn dir() -> PathBuf {
    SETUP.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or_else(plugin_dir, |(_, d)| d.clone())
}

/// What is wrong with the plugins and the language list, for `zendo doctor`.
pub fn problems(cfg: Option<&Config>) -> (Vec<String>, Vec<String>) {
    let e = build(cfg, &plugin_dir());
    (e.on.into_iter().collect(), e.problems)
}

