//! The config of a run: the paths, the agent and the programs that the start gives the model.
use crate::core::shared;
use crate::core::shared::agent_env::AgentEnv;
use crate::core::shared::notes_repo::NotesRepo;
use std::path::PathBuf;

#[derive(Default)]
pub struct Config {
    pub root: PathBuf,
    pub notes_dir: PathBuf,
    pub agent: String,
    /// The variables of the agents and their profile (ENV-1, PROFILE-1).
    pub agent_env: AgentEnv,
    /// Started with --offline: no Claude in this run.
    pub offline: bool,
    /// The private notes repo, when it is on and `--notes` did not override it.
    pub notes_repo: Option<NotesRepo>,
    /// The error of the `notes` of the run: no note opens, saves or syncs (PROFILE-14, PROFILE-16).
    pub notes_off: Option<String>,
    /// The config file of the user that the app reads and writes: `~/.zendo/config.toml`, a file
    /// of its own in a test.
    pub user_config: PathBuf,
    /// The programs of the terminals: none takes the ones of the system and of the agent.
    pub programs: shared::Programs,
}

impl Config {
    /// The key of the threads in `.zendo/db.json`: the agent command, with the profile when there is
    /// one, so that each profile has threads of its own (PROFILE-4, PROFILE-6).
    pub fn threads_key(&self) -> String {
        match &self.agent_env.profile {
            Some(p) => format!("{} --profile {p}", self.agent),
            None => self.agent.clone(),
        }
    }
}
