//! The file of a change of a setting (docs/zendo/repo-config.md, docs/zendo/profile-files.md): the
//! file that a change in zendo goes to, and the file whose value applies over the one that setup
//! wrote.

use super::UserConfig;
use super::layers::{Sources, load_in, profile_file, text_in};
use super::parts::OWN;
use super::project;
use super::read::read_raw;
use super::repo_file::{overrides_file, profile_overrides_file};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The file that a change of the setting `key` in zendo goes to: an overrides file as REPO-3 says,
/// else the profile file of the run when it sets the setting, else the config (PROFILE-23). The
/// files are read under their locks in `locks`, the folder of the change too (A3R-60). A file that a
/// second zendo holds, of which this run read no whole text, gets the change, which is then refused
/// (A3R-31, A3R-52).
pub fn file_for_in(locks: &Path, config: &Path, sources: &Sources, key: &str) -> PathBuf {
    file_for_path_in(locks, config, sources, &[key])
}

/// As `file_for_in`, for the setting at `path` in the tables of a file, as `["lsp", "rust"]`: the
/// profile file of the run when it sets the table `[lsp.rust]` (LSP-12, PROFILE-23, REPO-3).
/// `.zendo/overrides.toml` of the main checkout is the last overrides file (KEEP-15).
pub fn file_for_path_in(locks: &Path, config: &Path, sources: &Sources, path: &[&str]) -> PathBuf {
    file_with(locks, config, sources, path, true, &|p| {
        sets_in(locks, p, path)
    })
}

/// The file that the answer profile of the question at the quit writes the setting `key` into: as
/// `file_for_in`, without `.zendo/overrides.toml` (KEEP-4).
pub fn file_kept_in(locks: &Path, config: &Path, sources: &Sources, key: &str) -> PathBuf {
    file_with(locks, config, sources, &[key], false, &|p| {
        sets_in(locks, p, &[key])
    })
}

/// As `file_kept_in`, for the question to name it: it only reads, and records no choice (KEEP-13).
/// As the loader of the layers, it reads only a regular file, so a fifo or a device in the place of
/// a file of the settings cannot hold the start (FAIL-1).
pub fn file_named_in(locks: &Path, config: &Path, sources: &Sources, key: &str) -> PathBuf {
    let reads = |p: &Path| p.is_file() && sets(&read_raw(&text_in(locks, p)).all, &[key]);
    file_with(locks, config, sources, &[key], false, &reads)
}

/// The file of a change of the setting at `path` (REPO-3, PROFILE-23), with `.zendo/overrides.toml`
/// among the overrides files when `project` says so; `sets` tells whether a file sets it.
fn file_with(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    path: &[&str],
    project: bool,
    sets: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    // Without a config file, no file beside it in the current folder.
    if config.as_os_str().is_empty() {
        return PathBuf::new();
    }
    let profile = sources.profile.as_deref().map(|n| profile_file(config, n));
    override_with(locks, config, sources, (path, project), sets)
        .or_else(|| profile.filter(|p| sets(p)))
        .unwrap_or_else(|| config.to_path_buf())
}

/// The file that gives the run the setting at `path`, as `["lsp", "rust", "off"]`: the last layer
/// of the run that sets it, from the overrides of the profile, the overrides, the repository file
/// and the profile file down to the config (REPO-1). It only reads, for a report.
pub fn file_of_path_in(locks: &Path, config: &Path, sources: &Sources, path: &[&str]) -> PathBuf {
    let run = load_in(locks, config, sources);
    let name = sources.profile.as_deref();
    let repo = run.repo.as_ref().map(|(p, _)| p.clone());
    // The repository file counts with the settings that the run took from it (REPO-6, REPO-8).
    let sets_path = |f: &PathBuf| {
        if Some(f) == repo.as_ref() {
            sets(&run.from_repo, path)
        } else {
            sets(&read_raw(&text_in(locks, f)).all, path)
        }
    };
    let layers = [
        project_file(sources, path),
        name.map(|n| profile_overrides_file(config, n)),
        Some(overrides_file(config)),
        repo.clone(),
        name.map(|n| profile_file(config, n)),
    ];
    layers
        .into_iter()
        .flatten()
        .find(sets_path)
        .unwrap_or_else(|| config.to_path_buf())
}

/// The extensions that a decline of `exts` in zendo writes into its file: a list goes into a file
/// as a whole, so the file gets the extensions that the settings of the run decline already, also
/// those that another file declines, read under their locks in `locks` (SYNTAX-4, REPO-3). The
/// write chooses its file first (`file_for_in`), in the same folder of locks (A3R-60).
pub fn declined_over_run(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    exts: &[String],
) -> Vec<String> {
    let mut all = load_in(locks, config, sources)
        .cfg
        .highlight
        .and_then(|h| h.declined)
        .unwrap_or_default();
    all.extend(exts.iter().cloned());
    all
}

/// The overrides file that a change of the setting at `path` in zendo goes to: the last overrides
/// file of the run that sets it; else, when the repository file of the run sets it, the overrides
/// file of the run, the one of the profile while a profile applies. None: no layer after the
/// profile file sets it, so the change goes as PROFILE-23 says (REPO-3).
pub fn override_for(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    path: &[&str],
) -> Option<PathBuf> {
    override_with(locks, config, sources, (path, true), &|p| {
        sets_in(locks, p, path)
    })
}

/// As `override_for`, with `.zendo/overrides.toml` as the last overrides file while `project` says
/// so (KEEP-15), and `sets` that tells whether a file sets the setting at `path`.
fn override_with(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    (path, project): (&[&str], bool),
    sets_at: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if config.as_os_str().is_empty() {
        return None;
    }
    let of_profile = sources
        .profile
        .as_deref()
        .map(|n| profile_overrides_file(config, n));
    let last = project_file(sources, path)
        .filter(|_| project)
        .into_iter()
        .chain(of_profile.iter().cloned())
        .chain([overrides_file(config)])
        .find(|p| sets_at(p));
    let team = || sets(&load_in(locks, config, sources).from_repo, path);
    last.or_else(|| team().then(|| of_profile.unwrap_or_else(|| overrides_file(config))))
}

/// The overrides file that the keys of `action` of `pane` go to: REPO-3 for the keys of the action;
/// else, while a layer after the profile file names a keymap file, the overrides file of the run,
/// the one of the profile while a profile applies, since `[keys]` of an overrides file goes over it.
pub fn keys_override(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    (pane, action): (&str, &str),
) -> Option<PathBuf> {
    if config.as_os_str().is_empty() {
        return None;
    }
    override_for(locks, config, sources, &["keys", pane, action]).or_else(|| {
        let of_profile = sources
            .profile
            .as_deref()
            .map(|n| profile_overrides_file(config, n));
        let named = of_profile
            .iter()
            .cloned()
            .chain([overrides_file(config)])
            .any(|p| sets_in(locks, &p, &["keymap"]));
        let later = named || sets(&load_in(locks, config, sources).from_repo, &["keymap"]);
        later.then(|| of_profile.unwrap_or_else(|| overrides_file(config)))
    })
}

/// The file `p` sets the setting at `path`, or a second zendo holds it unread, so the change goes
/// there and is refused (A3R-31, A3R-52).
fn sets_in(locks: &Path, p: &Path, path: &[&str]) -> bool {
    let (sets, blind) = (
        self::sets(&read_raw(&text_in(locks, p)).all, path),
        super::refuse_unread(locks, p).is_err(),
    );
    super::chosen(locks, p, blind);
    sets || blind
}

/// `.zendo/overrides.toml` of the run, for a setting at `path` of zendo itself: the file holds no
/// other setting (REPO-1, KEEP-15).
fn project_file(sources: &Sources, path: &[&str]) -> Option<PathBuf> {
    let own = path.first().is_some_and(|k| OWN.contains(k));
    project::of_sources(sources).filter(|_| own)
}

/// The table `t` sets the setting at `path`, as `["keys", "read", "ask"]`.
fn sets(t: &toml::Table, path: &[&str]) -> bool {
    match path {
        [] => false,
        [last] => t.contains_key(*last),
        [first, rest @ ..] => t
            .get(*first)
            .and_then(toml::Value::as_table)
            .is_some_and(|t| sets(t, rest)),
    }
}

/// The settings that differ from `before` to `after`.
pub fn changed(before: &UserConfig, after: &UserConfig) -> Vec<String> {
    let table = |c: &UserConfig| toml::Table::try_from(c).unwrap_or_default();
    let (old, new) = (table(before), table(after));
    let keys: BTreeSet<&String> = old
        .keys()
        .chain(new.keys())
        .filter(|k| old.get(*k) != new.get(*k))
        .collect();
    keys.into_iter().cloned().collect()
}

/// Each setting of `keys` that a layer of the run after the file `written` sets, with the last such
/// file: its value applies, not the one of `written` (REPO-1, REPO-12).
pub fn winners(
    locks: &Path,
    config: &Path,
    sources: &Sources,
    written: &Path,
    keys: &[String],
) -> Vec<(String, PathBuf)> {
    let run = load_in(locks, config, sources);
    let name = sources.profile.as_deref();
    let repo = run
        .repo
        .as_ref()
        .map(|(p, _)| p.clone())
        .filter(|_| !run.from_repo.is_empty());
    let files: Vec<PathBuf> = [
        Some(config.to_path_buf()),
        name.map(|n| profile_file(config, n)),
        repo,
        Some(overrides_file(config)),
        name.map(|n| profile_overrides_file(config, n)),
        project::of_sources(sources),
    ]
    .into_iter()
    .flatten()
    .collect();
    let after: Vec<&PathBuf> = files
        .iter()
        .skip_while(|f| f.as_path() != written)
        .skip(1)
        .collect();
    let project = project::of_sources(sources);
    let sets_key = |f: &PathBuf, k: &str| {
        if Some(f) == run.repo.as_ref().map(|(p, _)| p) {
            run.from_repo.contains_key(k)
        } else if Some(f) == project.as_ref() {
            // The file of the project gives only the settings of zendo itself (REPO-1).
            OWN.contains(&k) && read_raw(&text_in(locks, f)).all.contains_key(k)
        } else {
            read_raw(&text_in(locks, f)).all.contains_key(k)
        }
    };
    keys.iter()
        .filter_map(|k| {
            after
                .iter()
                .rev()
                .find(|f| sets_key(f, k))
                .map(|f| (k.clone(), f.to_path_buf()))
        })
        .collect()
}
