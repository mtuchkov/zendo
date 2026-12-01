//! The check of each setting of a file (CMD-17, CMD-18): a setting with an error costs only itself.
//! The config and a profile file differ in a few settings (docs/zendo/profile-files.md).

use super::UserConfig;
use super::read::{Problem, Raw};
use std::collections::BTreeMap;

/// The file of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Config,
    Profile,
}

/// A file checked setting by setting: the settings without an error, the settings with one and
/// their problem, and all the problems of the file.
pub(super) struct Parts {
    pub good: toml::Table,
    pub bad: BTreeMap<String, Problem>,
    pub problems: Vec<Problem>,
}

impl Parts {
    /// The settings without an error, as a config.
    pub fn config(&self) -> UserConfig {
        toml::Value::Table(self.good.clone()).try_into().unwrap_or_default()
    }
}

/// The settings of the user, which a profile does not set (PROFILE-13).
const OF_THE_USER: [&str; 3] = ["trusted_dirs", "profile_dirs", "profiles"];

/// Check each setting of `raw`, a file of `origin`.
pub(super) fn parts(raw: Raw, origin: Origin) -> Parts {
    let Raw { all, mut problems, at } = raw;
    let line = |k: &str| at.get(k).copied().unwrap_or(0);
    let mut parts = Parts { good: toml::Table::new(), bad: BTreeMap::new(), problems: Vec::new() };
    for (k, v) in all {
        let error = match (origin, k.as_str()) {
            // PROFILE-5: the variables of the agents are in a profile file only.
            (Origin::Config, "env") => Err("[env] is not used here: put the variables of the agents into [env] of a profile file, ~/.zendo/profiles/<name>.toml; for the CA certificates of the system, set system_ca = true".to_string()),
            (Origin::Config, "profiles") => profiles(v).map(|(v, errors)| {
                problems.extend(errors.into_iter().map(|e| Problem { line: Some(line(&k)), error: e }));
                v
            }),
            (Origin::Profile, name) if OF_THE_USER.contains(&name) => {
                problems.push(Problem { line: Some(line(&k)), error: format!("{k} is a setting of ~/.zendo/config.toml, not of a profile: zendo does not use it here") });
                continue;
            }
            (Origin::Profile, "env") => env(v).map(toml::Value::Table),
            _ => check(&k, v),
        };
        match error {
            Ok(v) => drop(parts.good.insert(k, v)),
            Err(e) => {
                let p = Problem { line: Some(line(&k)), error: if e.starts_with(&k) { e } else { format!("{k}: {e}") } };
                problems.push(p.clone());
                parts.bad.insert(k, p);
            }
        }
    }
    problems.sort_by_key(|p| p.line);
    parts.problems = problems;
    parts
}

/// A setting that the config reads alone.
fn check(k: &str, v: toml::Value) -> Result<toml::Value, String> {
    let one = toml::Table::from_iter([(k.to_string(), v.clone())]);
    toml::Value::Table(one).try_into::<UserConfig>().map(|_| v).map_err(|e| e.message().to_string())
}

/// A variable of the agents: a text, or a number or `true` or `false` as its text.
fn variable(v: &toml::Value) -> Option<String> {
    match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_) => Some(v.to_string()),
        _ => None,
    }
}

/// `[env]` of a profile file: every variable a text, else the whole table has an error, which
/// turns the variables off (PROFILE-9, PROFILE-12, PROFILE-14).
fn env(v: toml::Value) -> Result<toml::Table, String> {
    let toml::Value::Table(vars) = v else { return Err("env is a table, [env]".into()) };
    let bad: Vec<String> = vars.iter().filter(|(_, v)| variable(v).is_none()).map(|(k, _)| format!("env.{k}")).collect();
    if !bad.is_empty() {
        return Err(format!("{}: a variable of the agents is a text, a number, true or false", bad.join(", ")));
    }
    Ok(vars.iter().filter_map(|(k, v)| variable(v).map(|s| (k.clone(), toml::Value::String(s)))).collect())
}

/// The tables `[profiles.<name>]` of an older config, before zendo moves them into profile files
/// (PROFILE-18): each variable a text; a variable or a profile of another kind costs only itself.
fn profiles(v: toml::Value) -> Result<(toml::Value, Vec<String>), String> {
    let toml::Value::Table(all) = v else { return Err("profiles is a table of profiles".into()) };
    let mut errors = Vec::new();
    let mut keep = toml::Table::new();
    for (name, p) in all {
        let toml::Value::Table(vars) = p else {
            errors.push(format!("profiles.{name}: a profile is a table, [profiles.{name}], so zendo skips it"));
            continue;
        };
        let good: toml::Table = vars.iter().filter_map(|(k, v)| match variable(v) {
            Some(s) => Some((k.clone(), toml::Value::String(s))),
            None => {
                errors.push(format!("profiles.{name}.{k}: a variable of a profile is a text, a number, true or false"));
                None
            }
        }).collect();
        keep.insert(name, toml::Value::Table(good));
    }
    Ok((toml::Value::Table(keep), errors))
}

