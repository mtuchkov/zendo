//! A profile file over the config (docs/zendo/profile-files.md, docs/zendo/profile-errors.md):
//! the settings of the run, the variables of the agents, and the settings that an error turned off.

use super::UserConfig;
use super::parts::{Origin, parts};
use super::read::{Problem, read_raw};
use std::collections::BTreeMap;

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
    Layered { cfg, env, off, problems }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
