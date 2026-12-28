//! A profile file over the config (docs/zendo/profile-files.md, docs/zendo/profile-errors.md):
//! the settings of the run, the variables of the agents, and the settings that an error turned off.

use super::UserConfig;
use super::parts::{Origin, used_in};
use super::read::{Problem, read_raw};
use super::repo_file::{
    Use, consents_of, ignore_all, overrides_file, profile_overrides_file, read_repo,
};
use super::stack::stack;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use super::file_choice::{
    changed, declined_over_run, file_for_in, file_for_path_in, file_kept_in, file_named_in,
    file_of_path_in, keys_override, override_for, winners,
};
pub use super::repo_file::Sources;

pub use super::parts::OWN;
use crate::atomic;
use std::sync::OnceLock;
use toml::de;

/// A strict setting with an error: the file, and its problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Off {
    pub origin: Origin,
    pub problem: Problem,
}

/// The settings of a run: the config with the profile file, the repository file and the overrides
/// files over it (REPO-1).
#[derive(Default)]
pub struct Layered {
    pub cfg: UserConfig,
    /// `[env]` of the files over the config without an error, a later file over an earlier one
    /// (PROFILE-12, REPO-7).
    pub env: Option<BTreeMap<String, String>>,
    /// The strict settings with an error: no feature that needs them runs (PROFILE-14).
    pub off: BTreeMap<String, Off>,
    /// The problems of the files.
    pub problems: Vec<(Origin, Problem)>,
    /// The name of the profile of the file over the config.
    pub profile: Option<String>,
    /// The older tables `[profiles.<name>]` of the config with a line that does not read.
    pub torn_profiles: BTreeMap<String, Problem>,
    /// The repository file of a trusted location, and what the run did with it (REPO-6).
    pub repo: Option<(PathBuf, Use)>,
    /// The settings that the repository file gives to the run (REPO-3).
    pub from_repo: toml::Table,
}

/// The settings of a run from the text of the config and of the profile file.
pub fn layer(config: &str, profile: Option<&str>) -> Layered {
    stack(
        read_raw(config),
        profile
            .map(|p| (Origin::Profile, read_raw(p)))
            .into_iter()
            .collect(),
    )
}

impl Layered {
    /// The file of `origin` in this run, with the config file `config` (REPO-1).
    pub fn file_of(&self, origin: Origin, config: &Path) -> PathBuf {
        let name = self.profile.as_deref().unwrap_or_default();
        match origin {
            Origin::Config => config.to_path_buf(),
            Origin::Profile => profile_file(config, name),
            Origin::Repo => self
                .repo
                .as_ref()
                .map_or_else(|| PathBuf::from(super::repo_file::FILE), |(p, _)| p.clone()),
            Origin::Overrides => overrides_file(config),
            Origin::ProfileOverrides => profile_overrides_file(config, name),
            Origin::Project => self.repo.as_ref().map_or_else(
                || PathBuf::from(super::project::NAME),
                |(p, _)| {
                    p.parent()
                        .map_or_else(PathBuf::new, super::project::project_file)
                },
            ),
        }
    }
}

/// The file that the answer profile of the question at the quit writes for each setting of the
/// question, by its key, as the question names it (KEEP-4, KEEP-13).
pub fn keep_files(locks: &Path, config: &Path, sources: &Sources) -> BTreeMap<String, String> {
    let dir = config.parent().unwrap_or(Path::new(""));
    ["width", "code_width"]
        .into_iter()
        .map(|key| {
            let file = file_named_in(locks, config, sources, key);
            let shown = file
                .strip_prefix(dir)
                .unwrap_or(&file)
                .display()
                .to_string();
            (key.to_string(), shown)
        })
        .collect()
}

/// The files of this run of zendo over the config: `UserConfig::load` reads them.
static RUN: OnceLock<Sources> = OnceLock::new();

/// Use the files of `sources` for the rest of this run (PROFILE-11, REPO-1).
pub fn use_sources(sources: Sources) {
    let _ = RUN.set(sources);
}

/// The files of this run over the config, when `use_sources` named them.
pub fn run_sources() -> Option<&'static Sources> {
    RUN.get()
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
        "auto_recap" => "no recap comes while you are idle",
        "repo_consents" => "no repository file has the consent of the user",
        _ => "the setting is off",
    };
    let file = |o: &Off| run.file_of(o.origin, config);
    let line = |o: &Off| {
        o.problem
            .line
            .map(|n| format!(" line {n}"))
            .unwrap_or_default()
    };
    run.off
        .iter()
        .map(|(k, o)| {
            (
                k.clone(),
                format!(
                    "{}{}: {}: {}",
                    file(o).display(),
                    line(o),
                    o.problem.error,
                    feature(k)
                ),
            )
        })
        .collect()
}

/// The file of the profile `name` beside the config file `config`: `~/.zendo/profiles/<name>.toml`
/// (PROFILE-1).
pub fn profile_file(config: &Path, name: &str) -> PathBuf {
    config
        .with_file_name("profiles")
        .join(format!("{name}.toml"))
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
pub fn save_into(
    locks: &Path,
    path: &Path,
    before: &UserConfig,
    after: &UserConfig,
) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("no config file".into());
    }
    let table = |c: &UserConfig| {
        toml::Table::try_from(c).map_err(|e| format!("the settings have no TOML form: {e}"))
    };
    let (new, changed) = (table(after)?, changed(before, after));
    super::change_in_folder(locks, path, |file| {
        // A setting whose lines do not read, or a table that becomes a value, goes as a whole, but
        // its comments (CMD-27).
        let bytes = file.map(|b| {
            let raw = read_raw(&String::from_utf8_lossy(b));
            let whole: Vec<String> = changed
                .iter()
                .filter(|k| {
                    raw.torn.contains_key(*k)
                        || (raw.all.get(*k).is_some_and(toml::Value::is_table)
                            && !new.get(*k).is_some_and(toml::Value::is_table))
                })
                .cloned()
                .collect();
            if whole.is_empty() {
                b.to_vec()
            } else {
                super::move_old::cut_settings(b, &whole)
            }
        });
        let own = UserConfig::of_bytes(bytes.as_deref());
        let mut mine = table(&own)?;
        for k in &changed {
            match new.get(k) {
                Some(v) => drop(mine.insert(k.clone(), v.clone())),
                None => drop(mine.remove(k)),
            }
        }
        let mine: UserConfig = toml::Value::Table(mine)
            .try_into()
            .map_err(|e: de::Error| e.to_string())?;
        Ok(Some(mine.edited(bytes.as_deref(), &own)?))
    })
}

/// The settings of the file `file` that setup writes, the config or a profile file, read under
/// their locks in `locks`: the config alone, or the profile file over it, without the repository
/// file and the overrides files after them, which setup never writes (PROFILE-17, REPO-13).
pub fn own_in(locks: &Path, config: &Path, file: &Path) -> Layered {
    let profile = (file != config).then(|| text_in(locks, file));
    layer(&text_in(locks, config), profile.as_deref())
}

/// The profile `name` is there: its file, or a table `[profiles.<name>]` of an older config
/// (PROFILE-3).
pub fn profile_is_there(config: &Path, name: &str) -> bool {
    profile_file(config, name).is_file()
        || load(config, None).cfg.profiles.contains_key(name)
        || load(config, None).torn_profiles.contains_key(name)
}

/// The text of a settings file, read under the shared lock of zendo in `locks`: a write of a
/// second zendo that is halfway ends first, with a brief wait (WRITE-17, A3R-10, A3R-20).
pub(super) fn text_in(locks: &Path, path: &Path) -> String {
    super::read_settings(locks, path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

/// The settings of a run with the profile `name`, from the config file `config`, the profile file
/// and the overrides files, without a repository file. A table `[profiles.<name>]` of an older
/// config gives the variables while zendo has not moved it (PROFILE-18).
pub fn load(config: &Path, name: Option<&str>) -> Layered {
    load_run(config, &Sources::of_profile(name))
}

/// The settings of a run with the files of `sources` over the config file `config` (REPO-1).
pub fn load_run(config: &Path, sources: &Sources) -> Layered {
    load_in(&atomic::user_locks(), config, sources)
}

/// As `load_run`, with the files read under their locks in `locks` (WRITE-17, A3R-21): the config,
/// the profile file, the repository file of a trusted location with the consent of the user, the
/// overrides of the user, the overrides of the profile, and the overrides of the project, each over
/// the ones before (REPO-1).
pub fn load_in(locks: &Path, config: &Path, sources: &Sources) -> Layered {
    let name = sources.profile.as_deref();
    let read = |p: PathBuf| p.is_file().then(|| read_raw(&text_in(locks, &p)));
    let base = read_raw(&text_in(locks, config));
    let profile = name.and_then(|n| read(profile_file(config, n)));
    let overrides = read(overrides_file(config));
    let of_profile = name.and_then(|n| read(profile_overrides_file(config, n)));
    let project = super::project::of_sources(sources).and_then(read);
    let users = [
        Some(&base),
        profile.as_ref(),
        overrides.as_ref(),
        of_profile.as_ref(),
    ];
    let ignore = ignore_all(&users.into_iter().flatten().collect::<Vec<_>>());
    let (repo, used, unread) = sources
        .repo
        .as_ref()
        .map_or((None, Use::Absent, None), |r| {
            read_repo(locks, r, &consents_of(&base), &ignore)
        });
    let from_repo = repo
        .as_ref()
        .map(|r| {
            r.all
                .iter()
                .filter(|(k, _)| used_in(Origin::Repo, k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        })
        .unwrap_or_default();
    let profile_env = profile
        .as_ref()
        .is_some_and(|r| r.all.contains_key("env") || r.torn.contains_key("env"));
    let overs = [
        (Origin::Profile, profile),
        (Origin::Repo, repo),
        (Origin::Overrides, overrides),
        (Origin::ProfileOverrides, of_profile),
        (Origin::Project, project),
    ];
    let mut l = stack(
        base,
        overs
            .into_iter()
            .filter_map(|(o, r)| r.map(|r| (o, r)))
            .collect(),
    );
    l.problems.extend(unread.map(|p| (Origin::Repo, p)));
    l.profile = name.map(str::to_string);
    l.repo = sources.repo.as_ref().map(|r| (r.path(), used));
    l.from_repo = from_repo;
    if let (false, Some(n)) = (profile_env, name) {
        older_profile(&mut l, n);
    }
    l
}

/// The variables of the older table `[profiles.<name>]` under those of the files after the profile
/// file, which sets no `[env]`; with an error in the table, `env` is off (PROFILE-14, PROFILE-18).
fn older_profile(l: &mut Layered, name: &str) {
    match l.cfg.profiles.get(name).cloned() {
        Some(mut vars) => {
            vars.extend(l.env.take().unwrap_or_default());
            l.env = Some(vars);
        }
        None => {
            let torn = l.torn_profiles.get(name).map(|p| Off {
                origin: Origin::Config,
                problem: p.clone(),
            });
            if let Some(o) = l.off.get("profiles").cloned().or(torn) {
                l.off.entry("env".into()).or_insert(o);
            }
        }
    }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "layers_repo_tests.rs"]
mod repo_tests;
