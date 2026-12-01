//! A profile file over the config (docs/zendo/profile-files.md, docs/zendo/profile-errors.md):
//! the settings of the run, the variables of the agents, and the settings that an error turned off.

use super::UserConfig;
use super::parts::{Origin, parts};
use super::read::{Problem, read_raw};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The settings of zendo itself: they change only its screen, its sounds, its keys and its own
/// files, so with an error in a profile file they fall back (PROFILE-15). Every other setting is
/// strict (PROFILE-14).
pub const OWN: [&str; 9] = ["width", "sound", "music", "keys", "keymap", "highlight", "tips", "stats", "usage"];

/// A strict setting with an error: the file, and its problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Off {
    pub origin: Origin,
    pub problem: Problem,
}

/// The settings of a run: the config with the profile file over it.
#[derive(Default)]
pub struct Layered {
    pub cfg: UserConfig,
    /// `[env]` of the profile file, when it is there and has no error (PROFILE-12).
    pub env: Option<BTreeMap<String, String>>,
    /// The strict settings with an error: no feature that needs them runs (PROFILE-14).
    pub off: BTreeMap<String, Off>,
    /// The problems of the two files.
    pub problems: Vec<(Origin, Problem)>,
    /// The name of the profile of the file over the config.
    pub profile: Option<String>,
}

/// Put the setting `v` of a profile over `into`: a table key by key, any other value in its place
/// (PROFILE-11).
fn lay(into: &mut toml::Table, k: String, v: toml::Value) {
    match (into.get_mut(&k), v) {
        (Some(toml::Value::Table(a)), toml::Value::Table(b)) => b.into_iter().for_each(|(k, v)| lay(a, k, v)),
        (_, v) => drop(into.insert(k, v)),
    }
}

/// The settings of a run from the text of the config and of the profile file.
pub fn layer(config: &str, profile: Option<&str>) -> Layered {
    let base = parts(read_raw(config), Origin::Config);
    let mut good = base.good;
    let off_of = |origin, p: &Problem| Off { origin, problem: p.clone() };
    let mut off: BTreeMap<String, Off> = base.bad.iter().filter(|(k, _)| !OWN.contains(&k.as_str())).map(|(k, p)| (k.clone(), off_of(Origin::Config, p))).collect();
    let mut problems: Vec<(Origin, Problem)> = base.problems.into_iter().map(|p| (Origin::Config, p)).collect();
    let mut env = None;
    if let Some(text) = profile {
        let over = parts(read_raw(text), Origin::Profile);
        for (k, v) in over.good {
            off.remove(&k);
            match (k.as_str(), v) {
                ("env", toml::Value::Table(vars)) => env = Some(vars.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string()))).collect()),
                (_, v) => lay(&mut good, k, v),
            }
        }
        // A setting of zendo itself keeps the one of the config; any other is off.
        for (k, p) in over.bad.iter().filter(|(k, _)| !OWN.contains(&k.as_str())) {
            good.remove(k);
            off.insert(k.clone(), off_of(Origin::Profile, p));
        }
        problems.extend(over.problems.into_iter().map(|p| (Origin::Profile, p)));
    }
    let cfg = toml::Value::Table(good).try_into().unwrap_or_default();
    Layered { cfg, env, off, problems, profile: None }
}

/// The profile of this run of zendo: `UserConfig::load` reads its file over the config.
static RUN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Use the profile `name` for the rest of this run (PROFILE-11).
pub fn use_profile(name: &str) {
    let _ = RUN.set(name.to_string());
}

/// The profile of this run, when one applies.
pub fn run_profile() -> Option<&'static str> {
    RUN.get().map(String::as_str)
}

/// What zendo says about each strict setting of `run` with an error: the file and the line, the
/// error, and the feature that is off (PROFILE-19).
pub fn off_messages(run: &Layered, config: &Path) -> BTreeMap<String, String> {
    let feature = |k: &str| match k {
        "notes" => "notes are off",
        "env" | "agent" => "no agent starts",
        "system_ca" => "no certificates of the system are added",
        "name_models" => "no model names a session or a note",
        _ => "the setting is off",
    };
    let file = |o: &Off| match (o.origin, &run.profile) {
        (Origin::Profile, Some(name)) => profile_file(config, name),
        _ => config.to_path_buf(),
    };
    let line = |o: &Off| o.problem.line.map(|n| format!(" line {n}")).unwrap_or_default();
    run.off.iter().map(|(k, o)| (k.clone(), format!("{}{}: {}: {}", file(o).display(), line(o), o.problem.error, feature(k)))).collect()
}

/// The file of the profile `name` beside the config file `config`: `~/.zendo/profiles/<name>.toml`
/// (PROFILE-1).
pub fn profile_file(config: &Path, name: &str) -> PathBuf {
    config.with_file_name("profiles").join(format!("{name}.toml"))
}

/// The file that `zendo setup` writes: the profile file with `--profile <name>`, else the config
/// file (PROFILE-17).
pub fn settings_file(config: &Path, flag: Option<&str>) -> PathBuf {
    flag.map_or_else(|| config.to_path_buf(), |name| profile_file(config, name))
}

/// Save in the file `path` each setting that differs from `before` to `after`, the settings of a
/// run, as a whole: a profile file reads each of its settings alone, so a table there has all its
/// keys (PROFILE-17). Every other line of the file stays (CMD-19).
pub fn save_into(path: &Path, before: &UserConfig, after: &UserConfig) -> Result<(), String> {
    let table = |c: &UserConfig| toml::Table::try_from(c).unwrap_or_default();
    let (old, new) = (table(before), table(after));
    let own = UserConfig::load_from(path);
    let mut mine = table(&own);
    for k in old.keys().chain(new.keys()).filter(|k| old.get(*k) != new.get(*k)) {
        match new.get(k) {
            Some(v) => drop(mine.insert(k.clone(), v.clone())),
            None => drop(mine.remove(k)),
        }
    }
    let mine: UserConfig = toml::Value::Table(mine).try_into().map_err(|e: toml::de::Error| e.to_string())?;
    mine.save_changes(path, &own)
}

/// The profile `name` is there: its file, or a table `[profiles.<name>]` of an older config
/// (PROFILE-3).
pub fn profile_is_there(config: &Path, name: &str) -> bool {
    profile_file(config, name).is_file() || UserConfig::load_from(config).profiles.contains_key(name)
}

fn text_of(path: &Path) -> String {
    std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// The settings of a run with the profile `name`, from the config file `config` and the profile
/// file. A table `[profiles.<name>]` of an older config gives the variables while zendo has not
/// moved it (PROFILE-18).
pub fn load(config: &Path, name: Option<&str>) -> Layered {
    let over = name.map(|n| profile_file(config, n)).filter(|p| p.is_file()).map(|p| text_of(&p));
    let mut l = layer(&text_of(config), over.as_deref());
    l.profile = name.map(str::to_string);
    if let (None, false, Some(n)) = (&l.env, l.off.contains_key("env"), name) {
        l.env = l.cfg.profiles.get(n).cloned();
    }
    l
}

/// Move the tables `[profiles.<name>]` of the config file `config` into `[env]` of their profile
/// files, and remove them from the config: a variable that the file has already stays as it is
/// (PROFILE-18). The names of the profiles that moved; a profile whose file zendo cannot write
/// stays in the config.
pub fn move_profiles(config: &Path) -> Vec<String> {
    let old = UserConfig::load_from(config).profiles;
    let moved: Vec<String> = old.iter().filter(|(name, vars)| add_env(&profile_file(config, name), vars).is_ok()).map(|(name, _)| name.clone()).collect();
    if !moved.is_empty() && UserConfig::update(config, |c| moved.iter().for_each(|n| drop(c.profiles.remove(n)))).is_err() {
        return Vec::new();
    }
    moved
}

/// Add `vars` to `[env]` of the profile file `file`, without a change of what the file has.
fn add_env(file: &Path, vars: &BTreeMap<String, String>) -> std::io::Result<()> {
    let mut doc: toml_edit::DocumentMut = text_of(file).parse().map_err(|e| std::io::Error::other(format!("{e}")))?;
    let env = doc.entry("env").or_insert(toml_edit::table()).as_table_mut().ok_or_else(|| std::io::Error::other("env is no table"))?;
    for (k, v) in vars {
        if !env.contains_key(k) {
            env.insert(k, toml_edit::value(v.as_str()));
        }
    }
    std::fs::create_dir_all(file.parent().unwrap_or(Path::new(".")))?;
    crate::atomic::write(file, doc.to_string())
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
