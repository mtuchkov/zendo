//! The check of each setting of a file (CMD-17, CMD-18): a setting with an error costs only itself.
//! The config and a profile file differ in a few settings (docs/zendo/profile-files.md).

use super::UserConfig;
use super::read::{Problem, Raw};
use super::repo_file::IGNORE;
use crate::core::shared::find_rules;
use crate::core::shared::lsp;
use std::collections::{BTreeMap, HashMap};

/// The file of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Config,
    Profile,
    /// `zendo.toml` of the main checkout (REPO-1).
    Repo,
    /// `~/.zendo/config.overrides.toml` (REPO-1).
    Overrides,
    /// `~/.zendo/overrides/<name>.toml` of the profile of the run (REPO-1).
    ProfileOverrides,
    /// `.zendo/overrides.toml` of the main checkout: only the settings of zendo itself (REPO-1,
    /// KEEP-3).
    Project,
}

/// A file checked setting by setting: the settings without an error, the settings with one and
/// their problem, and all the problems of the file.
pub(super) struct Parts {
    pub good: toml::Table,
    pub bad: BTreeMap<String, Problem>,
    pub problems: Vec<Problem>,
    /// The older tables `[profiles.<name>]` with a line that does not read: only the run of that
    /// profile loses its variables (PROFILE-14).
    pub torn_profiles: BTreeMap<String, Problem>,
}

impl Parts {
    /// The settings without an error, as a config.
    pub fn config(&self) -> UserConfig {
        toml::Value::Table(self.good.clone())
            .try_into()
            .unwrap_or_default()
    }
}

/// The settings of zendo itself: they change only its screen, its sounds, its keys and its own
/// files, so with an error in a profile file they fall back (PROFILE-15). Every other setting is
/// strict (PROFILE-14).
pub const OWN: [&str; 11] = [
    "width",
    "code_width",
    "sound",
    "music",
    "keys",
    "keymap",
    "highlight",
    "tips",
    "stats",
    "usage",
    "find",
];

/// The strict settings that a profile file can set (PROFILE-14).
/// `lsp` is strict: its entries start programs (ADR 0037).
pub const STRICT: [&str; 8] = [
    "agent",
    "system_ca",
    "name_models",
    "hint_models",
    "notes",
    "env",
    "auto_recap",
    "lsp",
];

/// The settings of the user, which a profile file and an overrides file do not set (PROFILE-13,
/// REPO-8); `ask_to_keep_settings` is one, as the answer of KEEP-6 writes it into the config.
pub const OF_THE_USER: [&str; 5] = [
    "trusted_dirs",
    "profile_dirs",
    "profiles",
    "repo_consents",
    "ask_to_keep_settings",
];

/// The settings that the repository file does not set either: the notes stay a setting of the user,
/// and the file does not drop itself (REPO-8).
const NOT_OF_A_REPO: [&str; 2] = ["notes", IGNORE];

/// A setting that zendo knows.
pub fn known(k: &str) -> bool {
    OWN.contains(&k) || STRICT.contains(&k) || OF_THE_USER.contains(&k) || k == IGNORE
}

/// A setting of the config that a file of `origin` may not hold (PROFILE-13, REPO-8); the file of
/// the project holds only the settings of zendo itself (REPO-1).
fn not_here(origin: Origin, k: &str) -> bool {
    OF_THE_USER.contains(&k)
        || (origin == Origin::Repo && NOT_OF_A_REPO.contains(&k))
        || (origin == Origin::Project && !OWN.contains(&k))
}

/// A setting that a file of `origin` gives to the run: `[env]` of the config is used nowhere
/// (PROFILE-24), `ignore_repo` is read on its own (REPO-2), and a file over the config gives only
/// the settings that it may hold (PROFILE-13, REPO-8).
pub(super) fn used_in(origin: Origin, k: &str) -> bool {
    match origin {
        Origin::Config => k != "env" && k != IGNORE,
        _ => known(k) && !not_here(origin, k) && k != IGNORE,
    }
}

/// What zendo says about the setting `k` that a file of `origin` may not hold (PROFILE-13, REPO-8).
fn not_used(origin: Origin, k: &str) -> String {
    match origin {
        Origin::Repo => format!(
            "{k} is a setting of the user, not of the repository file {}: zendo does not use it",
            super::repo_file::FILE
        ),
        Origin::Project => format!(
            "{k} is no setting of zendo itself, which .zendo/overrides.toml holds: zendo does not use it here"
        ),
        Origin::Overrides | Origin::ProfileOverrides => format!(
            "{k} is a setting of ~/.zendo/config.toml, not of an overrides file: zendo does not use it here"
        ),
        _ => format!(
            "{k} is a setting of ~/.zendo/config.toml, not of a profile: zendo does not use it here"
        ),
    }
}

/// A line that does not read costs the whole setting: a strict setting, not a record of the trust,
/// which has a rule of its own (PROFILE-14, TRUST-9).
fn torn_costs_all(k: &str) -> bool {
    known(k) && !OWN.contains(&k) && k != "trusted_dirs"
}

/// Check each setting of `raw`, a file of `origin`.
pub(super) fn parts(raw: Raw, origin: Origin) -> Parts {
    // REPO-10: an error in `ignore_repo` of a file of the user, named once, in place of the error
    // of its line.
    let ignore = super::repo_file::ignore_of(&raw)
        .filter(|_| origin != Origin::Repo)
        .and_then(Result::err);
    let Raw {
        all,
        mut problems,
        at,
        torn,
    } = raw;
    if let Some(p) = ignore {
        problems.retain(|q| torn.get(IGNORE) != Some(q));
        problems.push(p);
    }
    let mut parts = Parts {
        good: toml::Table::new(),
        bad: BTreeMap::new(),
        problems: Vec::new(),
        torn_profiles: BTreeMap::new(),
    };
    // A strict setting with a line that does not read has that error only: the check of the rest of
    // it would name an error that the line makes.
    // `[env]` of the config and a setting of the user in a profile file are not used anyway.
    let costs = |k: &str| torn_costs_all(k) && torn.contains_key(k) && used_in(origin, k);
    for (k, v) in all.into_iter().filter(|(k, _)| !costs(k)) {
        match setting(origin, &k, v, &at, &mut problems) {
            None => {}
            Some(Ok(v)) => drop(parts.good.insert(k, v)),
            Some(Err((e, at_line))) => {
                let p = Problem {
                    line: Some(at_line.unwrap_or(line_of(&at, &k))),
                    error: if e.starts_with(&k) {
                        e
                    } else {
                        format!("{k}: {e}")
                    },
                };
                problems.push(p.clone());
                parts.bad.insert(k, p);
            }
        }
    }
    without_torn(&mut parts, &torn, origin, &costs);
    problems.sort_by_key(|p| p.line);
    parts.problems = problems;
    parts
}

/// The first line of the setting `k`.
fn line_of(at: &HashMap<String, usize>, k: &str) -> usize {
    at.get(k).copied().unwrap_or(0)
}

/// The check of the setting `k` with the value `v` in a file of `origin`: its value, or its error
/// with the line of the error when that is not the line of the setting. None for a setting that the
/// run does not use; its problem, when it has one, goes into `problems`.
fn setting(
    origin: Origin,
    k: &str,
    v: toml::Value,
    at: &HashMap<String, usize>,
    problems: &mut Vec<Problem>,
) -> Option<Result<toml::Value, (String, Option<usize>)>> {
    let named = |error: String| Problem {
        line: Some(line_of(at, k)),
        error,
    };
    let error = match (origin, k) {
        // PROFILE-5, PROFILE-24: the variables of the agents are in a profile file only.
        (Origin::Config, "env") => {
            problems.push(named("[env] is not used here: put the variables of the agents into [env] of a profile file, ~/.zendo/profiles/<name>.toml; for the CA certificates of the system, set system_ca = true".into()));
            return None;
        }
        (Origin::Config, "profiles") => profiles(v)
            .map(|(v, errors)| {
                problems.extend(errors.into_iter().map(|e| Problem {
                    line: Some(line_of(at, k)),
                    error: e,
                }));
                v
            })
            .map_err(|e| (e, None)),
        (o, name) if o != Origin::Config && not_here(o, name) => {
            problems.push(named(not_used(o, k)));
            return None;
        }
        (o, name) if o != Origin::Config && !known(name) => {
            problems.push(named(format!(
                "{k} is no setting of zendo: zendo does not use it"
            )));
            return None;
        }
        // REPO-2: `ignore_repo` of a file of the user is read on its own.
        (_, IGNORE) => return None,
        (_, "env") => env(v)
            .map(toml::Value::Table)
            .map_err(|(e, var)| (e, at.get(&format!("env.{var}")).copied())),
        // A part of `[find]` with an error costs only itself, and zendo names it (CMD-17).
        (_, "find") if v.is_table() => {
            problems.extend(find_rules::problems(&v).into_iter().map(&named));
            Ok(v)
        }
        _ => check(k, v).map_err(|e| (e, None)),
    };
    Some(error)
}

/// `parts` without what a line that does not read costs: the variables of an older profile, and
/// the whole of a strict setting for which `costs` holds (PROFILE-14).
fn without_torn(
    parts: &mut Parts,
    torn: &BTreeMap<String, Problem>,
    origin: Origin,
    costs: &dyn Fn(&str) -> bool,
) {
    // An older profile with a line that does not read gives no variable.
    for (name, p) in torn
        .iter()
        .filter_map(|(k, p)| k.strip_prefix("profiles.").map(|n| (n.to_string(), p)))
        .filter(|_| origin == Origin::Config)
    {
        if let Some(toml::Value::Table(all)) = parts.good.get_mut("profiles") {
            all.remove(&name);
        }
        parts.torn_profiles.insert(name, p.clone());
    }
    // A strict setting with a line that does not read is not used in part (PROFILE-14).
    for (k, p) in torn
        .iter()
        .filter(|(k, _)| costs(k))
        .map(|(k, p)| (k.clone(), p.clone()))
        .collect::<Vec<_>>()
    {
        parts.good.remove(&k);
        parts.bad.entry(k.clone()).or_insert(Problem {
            error: format!("{k}: {}", p.error),
            ..p
        });
    }
}

/// A setting that the config reads alone. An entry of `[lsp]` that lacks a key that a language
/// needs is an error of `lsp` (LSP-2).
pub(super) fn check(k: &str, v: toml::Value) -> Result<toml::Value, String> {
    let one = toml::Table::from_iter([(k.to_string(), v.clone())]);
    let cfg = toml::Value::Table(one)
        .try_into::<UserConfig>()
        .map_err(|e| e.message().trim().to_string())?;
    lsp::problem(&cfg.lsp).map_or(Ok(v), Err)
}

/// A variable of the agents: a text, or a number or `true` or `false` as its text.
fn variable(v: &toml::Value) -> Option<String> {
    match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_) => {
            Some(v.to_string())
        }
        _ => None,
    }
}

/// `[env]` of a profile file: every variable a text, else the whole table has an error, which
/// turns the variables off (PROFILE-9, PROFILE-12, PROFILE-14).
/// The error names the first variable with one, for its line (PROFILE-19).
pub(super) fn env(v: toml::Value) -> Result<toml::Table, (String, String)> {
    let toml::Value::Table(vars) = v else {
        return Err(("env is a table, [env]".into(), String::new()));
    };
    let bad: Vec<&String> = vars
        .iter()
        .filter(|(_, v)| variable(v).is_none())
        .map(|(k, _)| k)
        .collect();
    if let Some(first) = bad.first() {
        let names: Vec<String> = bad.iter().map(|k| format!("env.{k}")).collect();
        return Err((
            format!(
                "{}: a variable of the agents is a text, a number, true or false",
                names.join(", ")
            ),
            first.to_string(),
        ));
    }
    Ok(vars
        .iter()
        .filter_map(|(k, v)| variable(v).map(|s| (k.clone(), toml::Value::String(s))))
        .collect())
}

/// The tables `[profiles.<name>]` of an older config, before zendo moves them into profile files
/// (PROFILE-18): each variable a text; a variable or a profile of another kind costs only itself.
fn profiles(v: toml::Value) -> Result<(toml::Value, Vec<String>), String> {
    let toml::Value::Table(all) = v else {
        return Err("profiles is a table of profiles".into());
    };
    let mut errors = Vec::new();
    let mut keep = toml::Table::new();
    for (name, p) in all {
        let toml::Value::Table(vars) = p else {
            errors.push(format!(
                "profiles.{name}: a profile is a table, [profiles.{name}], so zendo skips it"
            ));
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
