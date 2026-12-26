//! The load of the syntaxes from the plugin folder: the files that the runtime reads, and the
//! syntaxes that it builds from them and puts in (NOTE-21, SYNTAX-5, SYNTAX-9).

use crate::setup::config;
use crate::text::highlight::Config;
use crate::text::syntaxes;
use crate::text::syntaxes::{Engine, Syntaxes, build_from};
use std::fs;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;
use syntect::parsing::SyntaxDefinition;

/// The syntax files of a folder, each with its size and its time of change.
pub(crate) type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;

/// The syntax files of the folder, each with its size and its time of change, in the order of
/// their paths. Another stamp means another syntax.
pub(crate) fn stamp(dir: &Path) -> Stamp {
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "sublime-syntax"))
        .map(|e| {
            let meta = e.metadata().ok();
            (
                e.path(),
                meta.as_ref().map_or(0, Metadata::len),
                meta.and_then(|m| m.modified().ok()),
            )
        })
        .collect();
    files.sort();
    files
}

/// The loads of the syntaxes of the process.
static PROCESS: Loader<'static> = Loader::new(&syntaxes::PROCESS);

/// The loads into the syntaxes `syntaxes`: the config of the first `init`, the stamp of the folder
/// of the last load, and the number of the last load. A test that loads syntaxes has a loader and
/// syntaxes of its own.
pub(crate) struct Loader<'a> {
    syntaxes: &'a Syntaxes,
    /// The config of the first `init`: each load builds with its languages.
    setup: Mutex<Option<Option<Config>>>,
    /// The stamp of the plugin folder that the last load read: the look at the folder starts from
    /// it, so a syntax that comes between the load at the start and the first look is not missed.
    read: Mutex<Option<(u64, PathBuf, Stamp)>>,
    /// The number of the last load that started: loads run at the same time, and the newest wins.
    loads: AtomicU64,
}

/// The plugin folder beside the config of the user.
pub fn plugin_dir() -> PathBuf {
    config::config_dir().join("syntaxes")
}

/// The plugin files of `dir` that load, with their paths, and the reason of each file that does not.
pub(in crate::runtime) fn load_plugins(
    dir: &Path,
) -> (Vec<(PathBuf, SyntaxDefinition)>, Vec<String>) {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "sublime-syntax"))
        .collect();
    paths.sort();
    let load = |p: &PathBuf| {
        fs::read_to_string(p)
            .map_err(|e| e.to_string())
            .and_then(|t| {
                SyntaxDefinition::load_from_str(&t, true, None).map_err(|e| e.to_string())
            })
    };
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
    PROCESS.init(cfg, dir);
}

/// Load the syntaxes of the plugin folder `dir` again, with the languages of `init` (SYNTAX-5).
pub fn load(dir: &Path) {
    PROCESS.load(dir);
}

/// The stamp of `dir` that the last load of the process read, if it read that folder.
pub(in crate::runtime) fn read_stamp(dir: &Path) -> Option<Stamp> {
    PROCESS.read_stamp(dir)
}

impl<'a> Loader<'a> {
    /// A loader into `syntaxes` that has loaded nothing.
    pub(crate) const fn new(syntaxes: &'a Syntaxes) -> Self {
        Self {
            syntaxes,
            setup: Mutex::new(None),
            read: Mutex::new(None),
            loads: AtomicU64::new(0),
        }
    }

    /// `init` into the syntaxes of the loader.
    pub(crate) fn init(&self, cfg: Option<&Config>, dir: &Path) {
        self.init_with(cfg, dir, |cfg, dir| self.load_with(cfg, dir));
    }

    /// `init` with the load `load`: the first call takes the setup and loads while it holds it,
    /// and a later call waits for that load and loads nothing.
    fn init_with(
        &self,
        cfg: Option<&Config>,
        dir: &Path,
        load: impl FnOnce(Option<&Config>, &Path),
    ) {
        let mut setup = self.setup.lock().unwrap();
        if setup.is_none() {
            *setup = Some(cfg.cloned());
            load(cfg, dir);
        }
    }

    /// `load` into the syntaxes of the loader.
    pub(crate) fn load(&self, dir: &Path) {
        let cfg = self.setup.lock().unwrap().clone().flatten();
        self.load_with(cfg.as_ref(), dir);
    }

    /// Load the syntaxes of the plugin folder `dir` with the languages of `cfg`.
    fn load_with(&self, cfg: Option<&Config>, dir: &Path) {
        let load = self.loads.fetch_add(1, Ordering::SeqCst) + 1;
        let stamp = stamp(dir);
        let mut read = self.read.lock().unwrap();
        // The stamp of a newer load stays: the loads take their numbers in the order they start.
        if read.as_ref().is_none_or(|(last, ..)| *last < load) {
            *read = Some((load, dir.to_path_buf(), stamp));
        }
        drop(read);
        self.syntaxes.install(build(cfg, dir), load);
    }

    /// The stamp of `dir` that the last load read, if it read that folder.
    pub(crate) fn read_stamp(&self, dir: &Path) -> Option<Stamp> {
        self.read
            .lock()
            .unwrap()
            .as_ref()
            .filter(|(_, read, _)| read == dir)
            .map(|(_, _, stamp)| stamp.clone())
    }
}

/// What is wrong with the plugins and the language list, for `zendo doctor`.
pub fn problems(cfg: Option<&Config>) -> (Vec<String>, Vec<String>) {
    build(cfg, &plugin_dir()).into_report()
}

#[cfg(test)]
#[path = "syntax_load_tests.rs"]
mod tests;
