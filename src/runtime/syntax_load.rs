//! The load of the syntaxes from the plugin folder: the files that the runtime reads, and the
//! syntaxes that it builds from them and puts in (NOTE-21, SYNTAX-5, SYNTAX-9).

use crate::text::highlight::Config;
use crate::text::syntaxes::{Engine, build_from, install};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use syntect::parsing::SyntaxDefinition;

/// The config of the first `init`: each load builds with its languages.
static SETUP: Mutex<Option<Option<Config>>> = Mutex::new(None);
/// The stamp of the plugin folder that the last load read: the look at the folder starts from it,
/// so a syntax that comes between the load at the start and the first look is not missed.
static READ: Mutex<Option<(u64, PathBuf, super::syntax_watch::Stamp)>> = Mutex::new(None);
/// The number of the last load that started: loads run at the same time, and the newest wins.
static LOADS: AtomicU64 = AtomicU64::new(0);

/// The plugin folder beside the config of the user.
pub fn plugin_dir() -> PathBuf {
    crate::setup::config::config_dir().join("syntaxes")
}

/// The plugin files of `dir` that load, with their paths, and the reason of each file that does not.
pub(super) fn load_plugins(dir: &Path) -> (Vec<(PathBuf, SyntaxDefinition)>, Vec<String>) {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "sublime-syntax")).collect();
    paths.sort();
    let load = |p: &PathBuf| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| SyntaxDefinition::load_from_str(&t, true, None).map_err(|e| e.to_string()));
    let (mut defs, mut problems) = (Vec::new(), Vec::new());
    for p in paths {
        match load(&p) {
            Ok(def) => defs.push((p, def)),
            Err(e) => problems.push(format!("{}: {e}", p.display())),
        }
    }
    (defs, problems)
}

/// The syntaxes of the plugin folder `dir` with the languages of `cfg`.
pub(crate) fn build(cfg: Option<&Config>, dir: &Path) -> Engine {
    let (defs, problems) = load_plugins(dir);
    build_from(cfg, &defs, problems)
}

/// Set up the languages from the config and load the plugin folder `dir`. The first call wins.
/// The setup stays locked until its syntaxes are in: a later call, as the app of another test of
/// the process, returns with them too, and draws no frame with the syntaxes of zendo that the
/// install replaces in the middle of the draw (a code block with no colors).
pub fn init(cfg: Option<&Config>, dir: &Path) {
    init_in(&SETUP, cfg, dir, load_with);
}

/// `init` with the setup `setup` and the load `load`: the first call takes the setup and loads
/// while it holds it, and a later call waits for that load and loads nothing.
fn init_in(setup: &Mutex<Option<Option<Config>>>, cfg: Option<&Config>, dir: &Path, load: impl FnOnce(Option<&Config>, &Path)) {
    let mut setup = setup.lock().unwrap_or_else(|e| e.into_inner());
    if setup.is_none() {
        *setup = Some(cfg.cloned());
        load(cfg, dir);
    }
}

/// Load the syntaxes of the plugin folder `dir` again, with the languages of `init` (SYNTAX-5).
pub fn load(dir: &Path) {
    let cfg = SETUP.lock().unwrap_or_else(|e| e.into_inner()).clone().flatten();
    load_with(cfg.as_ref(), dir);
}

/// Load the syntaxes of the plugin folder `dir` with the languages of `cfg`.
fn load_with(cfg: Option<&Config>, dir: &Path) {
    let load = LOADS.fetch_add(1, Ordering::SeqCst) + 1;
    let stamp = super::syntax_watch::stamp(dir);
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    // The stamp of a newer load stays: the loads take their numbers in the order they start.
    if read.as_ref().is_none_or(|(last, ..)| *last < load) {
        *read = Some((load, dir.to_path_buf(), stamp));
    }
    drop(read);
    install(build(cfg, dir), load);
}

/// The stamp of `dir` that the last load read, if it read that folder.
pub(super) fn read_stamp(dir: &Path) -> Option<super::syntax_watch::Stamp> {
    READ.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(_, read, _)| read == dir).map(|(_, _, stamp)| stamp.clone())
}

/// What is wrong with the plugins and the language list, for `zendo doctor`.
pub fn problems(cfg: Option<&Config>) -> (Vec<String>, Vec<String>) {
    let e = build(cfg, &plugin_dir());
    (e.on.into_iter().collect(), e.problems)
}

#[cfg(test)]
#[path = "syntax_load_tests.rs"]
mod tests;
