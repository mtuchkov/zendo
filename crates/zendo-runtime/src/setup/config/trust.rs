//! The trusted folders (docs/zendo/trust.md): zendo reads the `.envrc` of a repository and starts
//! an agent in it only after the user trusts its folder.

use super::agent_env::{checkout, expand, with_profile};
use super::layers::Layered;
use super::repo_file::{RepoFile, Sources, Use};
use super::trust_ask::{held_first, how_to_trust, not_trusted, settle};
use super::{AgentEnv, UserConfig, select_profile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::{env, fs, iter};

/// One record of `trusted_dirs`: the folder, the user who trusts it, and since when (TRUST-9). A
/// plain folder is a record without a user.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Trust {
    Dir(String),
    Record {
        dir: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        user: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        since: String,
        /// The keys that zendo does not know: they stay in the file.
        #[serde(flatten)]
        rest: BTreeMap<String, toml::Value>,
    },
    /// An entry that is no record: it trusts nothing, and stays in the file.
    Other(toml::Value),
}

impl Trust {
    pub fn dir(&self) -> &str {
        match self {
            Self::Dir(dir) | Self::Record { dir, .. } => dir,
            Self::Other(_) => "",
        }
    }

    /// The user of the record; empty without one.
    pub fn user(&self) -> &str {
        if let Self::Record { user, .. } = self {
            user
        } else {
            ""
        }
    }

    /// The time of the answer; empty in a record that the user wrote without one.
    pub fn since(&self) -> &str {
        if let Self::Record { since, .. } = self {
            since
        } else {
            ""
        }
    }
}

/// Whose run it is: the config file, the home folder when the user has one, and the name of the
/// user, when zendo knows it.
#[derive(Clone, Copy)]
pub struct Owner<'a> {
    pub config: &'a Path,
    /// The folder of the lock files of the writes (WRITE-17): `atomic::user_locks` in the program.
    pub locks: &'a Path,
    pub home: Option<&'a Path>,
    pub user: Option<&'a str>,
}

/// The terminal where zendo asks.
pub struct Terminal<'a> {
    pub input: &'a mut dyn BufRead,
    pub out: &'a mut dyn Write,
}

/// How a command of zendo treats the trust.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    /// It checks the machine: without a terminal it goes on without the repository (TRUST-6), and
    /// it goes on without the profile (PROFILE-3).
    pub checks: bool,
    /// It can write the config file. `zendo doctor` without `--fix` writes no file (CMD-14), so
    /// its answer counts for the run (TRUST-5).
    pub saves: bool,
}

/// The agent environment of a run of the command `cmd` that the user starts in the folder `dir`
/// (ENV-2), after the question about the trust (TRUST-2).
pub fn run_env(
    cfg: &UserConfig,
    who: Owner,
    dir: &Path,
    flag: Option<&str>,
    cmd: Command,
    mut terminal: Option<Terminal>,
) -> Result<AgentEnv, String> {
    // The location: the main checkout of the repository, and a worktree outside it; outside a
    // repository, the folder where zendo starts (TRUST-7).
    let dir = real(dir);
    // The home folder as it is on the disk: it can be a link. Without one, `~` is the start folder.
    let home = who.home.map(real);
    // Without a home folder, the config file is not the file of a user, so no record is the
    // record of this user (TRUST-9).
    // So is a home folder that is no full path or is not there: zendo cannot know which folders
    // hold it (TRUST-5).
    let known = who
        .home
        .is_some_and(|h| h.is_absolute() && fs::canonicalize(h).is_ok());
    let who = Owner {
        home: home.as_deref(),
        user: who.user.filter(|_| known),
        ..who
    };
    let home = home.clone().unwrap_or_else(|| dir.clone());
    let home = home.as_path();
    let (folders, at, repo) = match checkout(&dir) {
        Some((root, main)) => (repo_folders(&root, &main), main.clone(), Some(main)),
        None => (vec![dir.clone()], dir, None),
    };
    // PROFILE-3: a command that checks the machine goes on without a profile that is not there.
    let (profile, unknown) = match select_profile(cfg, flag, &at, home, who.config) {
        Ok(p) => (p, None),
        Err(e) if cmd.checks => (None, Some(format!("{e}; zendo goes on without a profile"))),
        Err(e) => return Err(e),
    };
    let missing = untrusted(cfg, &folders, home, who.user);
    let refused = match terminal.as_mut() {
        _ if missing.is_empty() => None,
        Some(t) => settle(who, &missing, t, cmd.saves).map(|()| None)?,
        None if cmd.checks => Some(held_first(&who, how_to_trust(&missing))),
        None => return Err(held_first(&who, how_to_trust(&missing))),
    };
    // The settings of the run: the profile file, the repository file of a trusted location and
    // the overrides files over the config (PROFILE-11, PROFILE-12, REPO-1, REPO-6).
    let repo = repo.filter(|_| refused.is_none()).map(|root| RepoFile {
        root,
        home: home.to_path_buf(),
        user: who.user.map(str::to_string),
        allowed: Vec::new(),
    });
    let (run, sources, asked) = layered(
        &who,
        Sources { profile, repo },
        home,
        terminal.as_mut(),
        cmd.saves,
    );
    let mut env = with_profile(
        &run.cfg,
        sources.profile.clone(),
        run.env.as_ref(),
        refused.is_none().then_some(at.as_path()),
        home,
        &|k| {
            env::var_os(k).map(|v| {
                v.into_string()
                    .unwrap_or_else(|_| super::envrc::LOST.to_string())
            })
        },
    );
    env.off = super::layers::off_messages(&run, who.config);
    env.problems.extend(unknown.into_iter().chain(asked));
    env.problems.extend(problems(cfg, &run, home));
    // TRUST-10: the records that zendo found for the folders of the location.
    let trusted = folders
        .iter()
        .filter_map(|f| found(cfg, f, home, who.user))
        .collect();
    // The location counts as trusted for the run also when the answer was for this run only
    // (TRUST-5).
    let mut trusted_dirs = trusted_dirs(cfg, home, who.user);
    trusted_dirs.extend(folders.iter().filter(|_| refused.is_none()).cloned());
    Ok(AgentEnv {
        untrusted: refused,
        trusted,
        trusted_dirs,
        repo: sources.repo,
        ..env
    })
}

/// The settings of the run from `sources`, the sources that they come from, and what zendo says
/// about the question on the repository file, when it asked one.
fn layered(
    who: &Owner,
    mut sources: Sources,
    home: &Path,
    terminal: Option<&mut Terminal>,
    saves: bool,
) -> (Layered, Sources, Option<String>) {
    let mut run = super::layers::load_in(who.locks, who.config, &sources);
    // The notes repo of the run has no repository file (REPO-1): its `notes` comes from no
    // repository file (REPO-8), so the run read without it has the same one.
    if sources
        .repo
        .as_ref()
        .is_some_and(|r| is_notes_repo(&run.cfg, &r.root, home))
    {
        sources.repo = None;
        run = super::layers::load_in(who.locks, who.config, &sources);
    }
    // REPO-5: a repository file whose content has no answer of the user: the question, then the
    // settings with the answer.
    let unanswered = matches!(run.repo, Some((_, Use::Unknown(_))));
    let asked = sources
        .repo
        .as_mut()
        .filter(|_| unanswered)
        .map(|r| super::consent_ask::settle(who, r, terminal, saves));
    if asked.is_some() {
        run = super::layers::load_in(who.locks, who.config, &sources);
    }
    (run, sources, asked.flatten())
}

/// What zendo says at the start about the settings `cfg` and the run `run`: the problems of a
/// repository file that it does not read, and the records that trust nothing.
fn problems(cfg: &UserConfig, run: &Layered, home: &Path) -> Vec<String> {
    // FAIL-1: a repository file that zendo does not read is named at the start, one time.
    let unread = matches!(&run.repo, Some((_, Use::Unread)));
    let repo = run
        .problems
        .iter()
        .filter(|(o, _)| unread && *o == super::parts::Origin::Repo)
        .map(|(_, p)| p.error.clone());
    let trust = cfg.trusted_dirs.iter().filter_map(|r| odd(r, home));
    repo.chain(trust)
        .chain(cfg.repo_consents.iter().filter_map(super::repo_file::odd))
        .collect()
}

/// The notes repo of the settings `cfg` is the checkout at `root`.
fn is_notes_repo(cfg: &UserConfig, root: &Path, home: &Path) -> bool {
    cfg.notes_repo()
        .is_some_and(|n| real(&expand(&n.path.to_string_lossy(), home)) == real(root))
}

/// `p` as it is on the disk, through its links. For a path that is not there: its nearest folder
/// that is, as it is on the disk, with the rest of the path.
pub(super) fn real(p: &Path) -> PathBuf {
    let rest = |a: &Path| p.strip_prefix(a).ok().filter(|r| !r.as_os_str().is_empty());
    let on_disk = |a: &Path| {
        fs::canonicalize(a)
            .ok()
            .map(|r| rest(a).map_or(r.clone(), |rest| r.join(rest)))
    };
    p.ancestors()
        .find_map(on_disk)
        .unwrap_or_else(|| p.to_path_buf())
}

/// What is wrong with the record `r`: one that is no full path trusts nothing (TRUST-3), and one
/// without a user belongs to nobody (TRUST-9).
fn odd(r: &Trust, home: &Path) -> Option<String> {
    let why = match r {
        Trust::Other(v) => {
            return Some(format!(
                "trusted_dirs: `{v}` is no record, so it trusts no folder"
            ));
        }
        _ if !expand(r.dir(), home).is_absolute() => "is no full path",
        _ if r.user().is_empty() => "has no user",
        _ => return None,
    };
    Some(format!(
        "trusted_dirs: `{}` {why}, so it trusts no folder",
        r.dir()
    ))
}

/// The records of `user`, each with its folder as it is on the disk. A record that is no full
/// path, and a record of another user or of nobody, are not among them (TRUST-3, TRUST-9).
fn records<'a>(cfg: &'a UserConfig, home: &Path, user: Option<&str>) -> Vec<(PathBuf, &'a Trust)> {
    let real = |r: &'a Trust| {
        let d = expand(r.dir(), home);
        d.is_absolute().then(|| (self::real(&d), r))
    };
    let own = |r: &&Trust| user.is_some_and(|u| !u.is_empty() && r.user() == u);
    cfg.trusted_dirs
        .iter()
        .filter(own)
        .filter_map(real)
        .collect()
}

/// What zendo says when a record of the user covers `folder`: the folder, the user, and since
/// when (TRUST-10).
fn found(cfg: &UserConfig, folder: &Path, home: &Path, user: Option<&str>) -> Option<String> {
    let records = records(cfg, home, user);
    let (dir, r) = records.iter().find(|(dir, _)| folder.starts_with(dir))?;
    let since = if r.since().is_empty() {
        "a record without a time".to_string()
    } else {
        format!("since {}", r.since())
    };
    let of = if dir == folder {
        String::new()
    } else {
        format!(", the record of {}", dir.display())
    };
    Some(format!(
        "{} is trusted by {}, {since}{of}",
        folder.display(),
        r.user()
    ))
}

/// The folders of a repository that need the trust: the root of the main checkout `main`, and the
/// root `root` of the worktree when it is outside the main checkout.
pub fn repo_folders(root: &Path, main: &Path) -> Vec<PathBuf> {
    let outside = (!root.starts_with(main)).then(|| root.to_path_buf());
    iter::once(main.to_path_buf()).chain(outside).collect()
}

/// What zendo says when `user` does not trust the location of `dir`, as `A is not trusted`; none
/// when the user trusts it. The location is the one of `run_env` (TRUST-7); `home` is the home
/// folder. It asks nothing: for a command without the question, as `zendo init` (TRUST-3, LSP-19).
pub fn location_untrusted(
    cfg: &UserConfig,
    dir: &Path,
    home: Option<&Path>,
    user: Option<&str>,
) -> Option<String> {
    let dir = real(dir);
    let known = home.is_some_and(|h| h.is_absolute() && fs::canonicalize(h).is_ok());
    let home = home.map_or_else(|| dir.clone(), real);
    let folders = checkout(&dir).map_or_else(
        || vec![dir.clone()],
        |(root, main)| repo_folders(&root, &main),
    );
    let missing = untrusted(cfg, &folders, &home, user.filter(|_| known));
    (!missing.is_empty()).then(|| not_trusted(&missing))
}

/// The user of the run, whose records of the trust count (TRUST-9).
pub fn user_name() -> Option<String> {
    ["USER", "LOGNAME"]
        .iter()
        .find_map(|k| env::var(k).ok().filter(|v| !v.is_empty()))
}

/// The folders of `folders` that `user` does not trust: no record of the user holds the folder
/// or a folder above it (TRUST-3, TRUST-9).
pub fn untrusted(
    cfg: &UserConfig,
    folders: &[PathBuf],
    home: &Path,
    user: Option<&str>,
) -> Vec<PathBuf> {
    let trusted = trusted_dirs(cfg, home, user);
    folders
        .iter()
        .filter(|f| !covers(&trusted, f))
        .cloned()
        .collect()
}

/// The folders that the records of `user` trust, as they are on the disk (TRUST-3, TRUST-9).
pub fn trusted_dirs(cfg: &UserConfig, home: &Path, user: Option<&str>) -> Vec<PathBuf> {
    let records = records(cfg, home, user).into_iter();
    records.map(|(dir, _)| dir).collect()
}

/// The trust of one of the folders `trusted` covers `folder`: it is that folder or in it
/// (TRUST-3). The delete of the file tree keeps in the trash only what the trust covers (FILES-140).
pub fn covers(trusted: &[PathBuf], folder: &Path) -> bool {
    trusted.iter().any(|t| folder.starts_with(t))
}

#[cfg(test)]
#[path = "trust_tests.rs"]
mod tests;
