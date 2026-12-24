//! The private notes repo of the notes (docs/zendo/notes-repo.md): its data, with no IO.
//! `setup::config::notes` finds its folder and prepares it.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Notes in a private git repo, one folder for each machine and repo root.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotesRepo {
    /// The local clone of the notes repo.
    pub path: PathBuf,
    /// The name of this machine in the notes repo.
    pub machine: String,
    /// Commit and push every this many seconds.
    #[serde(default = "default_sync_seconds")]
    pub sync_seconds: u64,
}

impl NotesRepo {
    /// The default of `sync_seconds`.
    pub const DEFAULT_SYNC_SECONDS: u64 = 15;
}

fn default_sync_seconds() -> u64 {
    NotesRepo::DEFAULT_SYNC_SECONDS
}
