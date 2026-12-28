//! The agent environment of a run, and the files that its layers read: data, with no IO
//! (docs/zendo/agent-env.md, docs/zendo/repo-config.md). `setup::config` reads and builds them.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// The variables over the environment of zendo, the profile that gave some of them, and what zendo
/// shows once at the start (ENV-7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentEnv {
    pub vars: BTreeMap<String, String>,
    pub profile: Option<String>,
    pub problems: Vec<String>,
    /// The `NODE_OPTIONS` of `.envrc` and of the profile, when zendo put the system CA into `vars`
    /// (ENV-5).
    pub node_before_ca: Option<Option<String>>,
    /// The folder is not trusted, so zendo read no `.envrc` and starts no agent in it (TRUST-1):
    /// what zendo says about it (TRUST-6).
    pub untrusted: Option<String>,
    /// The records of the trust that zendo found for the folders of the run: which folder, by
    /// which user, since when (TRUST-10).
    pub trusted: Vec<String>,
    /// The folders that the trust of the user covers in this run: those of the records, and the
    /// location of a run that the user trusted (TRUST-3, TRUST-5).
    pub trusted_dirs: Vec<PathBuf>,
    /// The strict settings of the run with an error, and what zendo says about each: no feature
    /// that needs them runs (PROFILE-14, PROFILE-19).
    pub off: BTreeMap<String, String>,
    /// The repository file of a trusted location: its settings are a layer of the run with the
    /// consent of the user (REPO-1, REPO-6).
    pub repo: Option<RepoFile>,
}

impl AgentEnv {
    /// The option of Node.js that the agents take from the environment; `setup::config` names it from here.
    pub const NODE: &str = "NODE_OPTIONS";

    /// The files of this run over the config: the profile file, the repository file and the
    /// overrides files (REPO-1).
    pub fn sources(&self) -> Sources {
        Sources {
            profile: self.profile.clone(),
            repo: self.repo.clone(),
        }
    }

    /// The strict setting whose error keeps every agent of this run from starting, and what zendo
    /// says about it: `agent`, `env`, or `[profile_dirs]` when no `--profile` names the profile
    /// (PROFILE-14).
    pub fn agents_error(&self) -> Option<(&str, &String)> {
        ["agent", "env"]
            .into_iter()
            .chain(self.profile.is_none().then_some("profile_dirs"))
            .find_map(|k| self.off.get(k).map(|m| (k, m)))
    }

    /// The variables for the shell of a terminal: without the system CA that zendo adds for the
    /// agents, because an old Node.js of the user does not start with it (ENV-5).
    pub fn shell_vars(&self) -> BTreeMap<String, String> {
        let mut vars = self.vars.clone();
        match &self.node_before_ca {
            Some(Some(old)) => drop(vars.insert(Self::NODE.into(), old.clone())),
            Some(None) => drop(vars.remove(Self::NODE)),
            None => {}
        }
        vars
    }
}

/// What the layers of a run read besides the config file (REPO-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    /// The profile of the run: its profile file and its overrides file apply (PROFILE-11, REPO-1).
    pub profile: Option<String>,
    /// The repository of the run, while its location is trusted (TRUST-1, REPO-6).
    pub repo: Option<RepoFile>,
}

impl Sources {
    /// The layers of the profile `name`, without a repository file.
    pub fn of_profile(name: Option<&str>) -> Self {
        Self {
            profile: name.map(str::to_string),
            repo: None,
        }
    }
}

/// The repository file of a trusted location, and whose consent counts (REPO-6, TRUST-9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoFile {
    /// The root of the main checkout: the file is there, also for a worktree (REPO-1).
    pub root: PathBuf,
    /// The home folder, for `~` in the folders of the records.
    pub home: PathBuf,
    /// The user whose records count; without a name, no record counts (TRUST-9).
    pub user: Option<String>,
    /// The hashes of the content that the user allowed with `y` in this run (REPO-5, REPO-14).
    pub allowed: Vec<String>,
}

impl RepoFile {
    /// The name of the repository file at the root of the main checkout (REPO-1).
    pub const FILE: &str = "zendo.toml";

    pub fn path(&self) -> PathBuf {
        self.root.join(Self::FILE)
    }
}
