//! What the agent group starts from, as plain data (COMP-1): the root gives it, and the group
//! builds its children from it.
use crate::core::shared::Programs;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

/// The start of the agent group of a run in the repository `root`.
pub struct Start {
    /// The light model that names the sessions; with `naming_off` nothing names (PROFILE-14).
    pub name_model: Option<String>,
    /// Nothing names the sessions (PROFILE-14).
    pub naming_off: bool,
    /// The root of the repository: the files that the agent names are from it (ACT-6).
    pub root: PathBuf,
    /// The time when zendo started, for the spinners of the terminals (VIEW-8).
    pub at: Instant,
    /// The variables of the agents for a Claude Code session and for a shell (ENV-1, ENV-5).
    pub env: BTreeMap<String, String>,
    /// The same for the shell of a terminal: without the system CA of the agents (ENV-5).
    pub shell_env: BTreeMap<String, String>,
    /// The programs of the terminals that the run has of its own.
    pub programs: Programs,
}
