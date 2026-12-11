//! A profile file over the config (docs/zendo/profile-files.md, docs/zendo/profile-errors.md):
//! the settings of the run, the variables of the agents, and the settings that an error turned off.

use super::UserConfig;
use super::parts::{Origin, check, parts};
use super::read::{Problem, read_raw};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use super::parts::OWN;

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
    /// The older tables `[profiles.<name>]` of the config with a line that does not read.
    pub torn_profiles: BTreeMap<String, Problem>,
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
    let raw = read_raw(config);
    let (under, torn, at) = (raw.all.clone(), raw.torn.keys().cloned().collect::<Vec<_>>(), raw.at.clone());
    let base = parts(raw, Origin::Config);
    let torn_profiles = base.torn_profiles.clone();
    let mut good = base.good;
    let off_of = |origin, p: &Problem| Off { origin, problem: p.clone() };
    let mut off: BTreeMap<String, Off> = base.bad.iter().filter(|(k, _)| !OWN.contains(&k.as_str())).map(|(k, p)| (k.clone(), off_of(Origin::Config, p))).collect();
    let mut problems: Vec<(Origin, Problem)> = base.problems.into_iter().map(|p| (Origin::Config, p)).collect();
    let mut l = Layered::default();
    if let Some(text) = profile {
        let mut raw = read_raw(text);
        let (alone, torn_here) = (raw.all.clone(), raw.torn.keys().cloned().collect::<Vec<_>>());
        // PROFILE-11: a table lies over the table of the config, and the check is of the result; a
        // setting of zendo itself lies over the one of the config that has no error.
        for (k, v) in raw.all.iter_mut().filter(|(k, _)| k.as_str() != "env") {
            let below = if OWN.contains(&k.as_str()) { good.get(k) } else { under.get(k) };
            if let (Some(below @ toml::Value::Table(_)), toml::Value::Table(_)) = (below, &*v) {
                let mut t = toml::Table::from_iter([(k.clone(), below.clone())]);
                lay(&mut t, k.clone(), std::mem::replace(v, toml::Value::Boolean(false)));
                *v = t.remove(k).unwrap_or(toml::Value::Boolean(false));
            }
        }
        let over = parts(raw, Origin::Profile);
        // A table of the config with a line that does not read keeps its error under a table of the
        // profile: the result would miss that line (PROFILE-14).
        let keeps = |k: &String| torn.contains(k) && !OWN.contains(&k.as_str()) && matches!(alone.get(k), Some(toml::Value::Table(_)));
        for (k, v) in over.good {
            if keeps(&k) {
                good.remove(&k);
                continue;
            }
            off.remove(&k);
            match (k.as_str(), v) {
                ("env", toml::Value::Table(vars)) => l.env = Some(vars.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string()))).collect()),
                (_, v) => drop(good.insert(k, v)),
            }
        }
        // A setting of zendo itself keeps the one of the config; any other is off. The error is of
        // the config when the profile alone has none.
        for (k, p) in over.bad.iter().filter(|(k, _)| !OWN.contains(&k.as_str())) {
            good.remove(k);
            let of_config = k != "env" && !torn_here.contains(k) && under.contains_key(k) && alone.get(k).is_some_and(|v| check(k, v.clone()).is_ok());
            let problem = |p: &Problem| base.bad.get(k).cloned().unwrap_or(Problem { line: at.get(k).copied(), error: p.error.clone() });
            off.insert(k.clone(), if of_config { off_of(Origin::Config, &problem(p)) } else { off_of(Origin::Profile, p) });
        }
        problems.extend(over.problems.into_iter().map(|p| (Origin::Profile, p)));
    }
    l.cfg = toml::Value::Table(good).try_into().unwrap_or_default();
    Layered { off, problems, torn_profiles, ..l }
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

/// The feature that an error of `env` or `agent` turns off (PROFILE-19).
pub const NO_AGENT: &str = "no agent starts";

/// What zendo says about each strict setting of `run` with an error: the file and the line, the
/// error, and the feature that is off (PROFILE-19).
pub fn off_messages(run: &Layered, config: &Path) -> BTreeMap<String, String> {
    let feature = |k: &str| match k {
        "notes" => "notes are off",
        "env" | "agent" => NO_AGENT,
        "profile_dirs" => "no folder chooses a profile; without --profile, no agent starts",
        "profiles" => "the older tables of the profiles give no variable",
        "system_ca" => "no certificates of the system are added",
        "name_models" => "nothing names a session, a note or an image",
        "hint_models" => "no key hint comes",
        "lsp" => "no language server starts",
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

/// The file that a change of the setting `key` in zendo goes to: the profile file of the run when it
/// sets the setting, else the config (PROFILE-23). The files are read under their locks in `locks`,
/// the folder of the change too (A3R-60). A profile file that a second zendo holds, of which this
/// run read no whole text, gets the change, which is then refused (A3R-31, A3R-52).
pub fn file_for_in(locks: &Path, config: &Path, profile: Option<&str>, key: &str) -> PathBuf {
    file_for_path_in(locks, config, profile, &[key])
}

/// As `file_for_in`, for the setting at `path` in the tables of a file, as `["lsp", "rust"]`: the
/// profile file of the run when it sets the table `[lsp.rust]` (LSP-12, PROFILE-23).
pub fn file_for_path_in(locks: &Path, config: &Path, profile: Option<&str>, path: &[&str]) -> PathBuf {
    let sets = |p: &PathBuf| {
        let (sets, blind) = (sets_in(&text_in(locks, p), path), super::refuse_unread(locks, p).is_err());
        super::chosen(locks, p, blind);
        sets || blind
    };
    profile.map(|n| profile_file(config, n)).filter(sets).unwrap_or_else(|| config.to_path_buf())
}

/// The file that gives the run the setting at `path`, as `["lsp", "rust", "off"]`: the profile
/// file of the run when it sets it, else the config. It only reads, for a report.
pub fn file_of_path_in(locks: &Path, config: &Path, profile: Option<&str>, path: &[&str]) -> PathBuf {
    profile.map(|n| profile_file(config, n)).filter(|p| sets_in(&text_in(locks, p), path)).unwrap_or_else(|| config.to_path_buf())
}

/// The settings text `text` sets the setting at `path`.
fn sets_in(text: &str, path: &[&str]) -> bool {
    let Some((first, rest)) = path.split_first() else { return false };
    let mut at = read_raw(text).all.remove(*first);
    for k in rest {
        at = at.and_then(|v| match v {
            toml::Value::Table(mut t) => t.remove(*k),
            _ => None,
        });
    }
    at.is_some()
}

/// The file that `zendo setup` writes: the profile file with `--profile <name>`, else the config
/// file (PROFILE-17).
pub fn settings_file(config: &Path, flag: Option<&str>) -> PathBuf {
    flag.map_or_else(|| config.to_path_buf(), |name| profile_file(config, name))
}

/// Save in the file `path` each setting that differs from `before` to `after`, the settings of a
/// run, as a whole: a profile file reads each of its settings alone, so a table there has all its
/// keys (PROFILE-17). Every other line of the file stays (CMD-19). The text is read and written
/// under the lock of the file in `locks` (WRITE-17, ADR 0029).
pub fn save_into(locks: &Path, path: &Path, before: &UserConfig, after: &UserConfig) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("no config file".into());
    }
    let table = |c: &UserConfig| toml::Table::try_from(c).map_err(|e| format!("the settings have no TOML form: {e}"));
    let (old, new) = (table(before)?, table(after)?);
    let changed: Vec<String> = old.keys().chain(new.keys()).filter(|k| old.get(*k) != new.get(*k)).cloned().collect();
    super::change_in_folder(locks, path, |file| {
        // A setting whose lines do not read, or a table that becomes a value, goes as a whole, but
        // its comments (CMD-27).
        let bytes = file.map(|b| {
            let raw = read_raw(&String::from_utf8_lossy(b));
            let whole: Vec<String> = changed.iter().filter(|k| raw.torn.contains_key(*k) || (raw.all.get(*k).is_some_and(toml::Value::is_table) && !new.get(*k).is_some_and(toml::Value::is_table))).cloned().collect();
            if whole.is_empty() { b.to_vec() } else { super::move_old::cut_settings(b, &whole) }
        });
        let own = UserConfig::of_bytes(bytes.as_deref());
        let mut mine = table(&own)?;
        for k in &changed {
            match new.get(k) {
                Some(v) => drop(mine.insert(k.clone(), v.clone())),
                None => drop(mine.remove(k)),
            }
        }
        let mine: UserConfig = toml::Value::Table(mine).try_into().map_err(|e: toml::de::Error| e.to_string())?;
        Ok(Some(mine.edited(bytes.as_deref(), &own)?))
    })
}

/// The profile `name` is there: its file, or a table `[profiles.<name>]` of an older config
/// (PROFILE-3).
pub fn profile_is_there(config: &Path, name: &str) -> bool {
    profile_file(config, name).is_file() || load(config, None).cfg.profiles.contains_key(name) || load(config, None).torn_profiles.contains_key(name)
}

/// The text of a settings file, read under the shared lock of zendo in `locks`: a write of a
/// second zendo that is halfway ends first, with a brief wait (WRITE-17, A3R-10, A3R-20).
fn text_in(locks: &Path, path: &Path) -> String {
    super::read_settings(locks, path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// The settings of a run with the profile `name`, from the config file `config` and the profile
/// file. A table `[profiles.<name>]` of an older config gives the variables while zendo has not
/// moved it (PROFILE-18).
pub fn load(config: &Path, name: Option<&str>) -> Layered {
    load_in(&crate::atomic::user_locks(), config, name)
}

/// As `load`, with the files read under their locks in `locks` (WRITE-17, A3R-21).
pub fn load_in(locks: &Path, config: &Path, name: Option<&str>) -> Layered {
    let over = name.map(|n| profile_file(config, n)).filter(|p| p.is_file()).map(|p| text_in(locks, &p));
    let mut l = layer(&text_in(locks, config), over.as_deref());
    l.profile = name.map(str::to_string);
    if let (None, false, Some(n)) = (&l.env, l.off.contains_key("env"), name) {
        l.env = l.cfg.profiles.get(n).cloned();
        // The older tables of the profiles with an error: the variables of the profile are not
        // known, so they are off (PROFILE-14).
        let torn = l.torn_profiles.get(n).map(|p| Off { origin: Origin::Config, problem: p.clone() });
        if let Some(o) = l.off.get("profiles").cloned().or(torn).filter(|_| l.env.is_none()) {
            l.off.insert("env".into(), o);
        }
    }
    l
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
