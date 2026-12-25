//! The plain data of the commands of the backups `name~~` that wait for the choice of the user and
//! of the news that the runtime answers (WRITE-18 to WRITE-29, COMP-6). The runtime reads and
//! changes the files under their lock; the backups decide. No model lives here.
use crate::core::shared::BaseHash;
use crate::core::shared::agent::api::Api;
use crate::core::shared::backup::{Found, Side};
use std::path::PathBuf;

/// A command of a backup. It goes into the queue of the path of its file (WRITE-1); the question
/// to the light model has no file and goes on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Read the file and its backup (WRITE-23).
    Look { path: PathBuf },
    /// Keep `text` in a new backup beside the file (WRITE-19).
    Keep { path: PathBuf, text: String },
    /// The choice of the user, while the two files have the hashes that the question showed
    /// (WRITE-29).
    Choose {
        path: PathBuf,
        keep: Side,
        file: Option<BaseHash>,
        backup: Option<BaseHash>,
    },
    /// Ask the light model `api` `prompt`, the question with `ticket` about the lost changes; its
    /// answer comes back in `News::Explained` (WRITE-20, TICKET-1).
    Explain {
        api: Api,
        ticket: u64,
        prompt: String,
    },
}

impl Cmd {
    /// The file of the command; none for the question to the light model.
    pub fn path(&self) -> Option<&PathBuf> {
        match self {
            Cmd::Look { path } | Cmd::Keep { path, .. } | Cmd::Choose { path, .. } => Some(path),
            Cmd::Explain { .. } => None,
        }
    }
}

/// What the runtime tells the backups: the answer of a command of theirs, which the root gives on
/// through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the runtime found at the file `path` and its backup, or did with them (WRITE-23).
    Found { path: PathBuf, found: Found },
    /// The answer of the model to the question with `ticket`, or why there is none (TICKET-1).
    Explained {
        ticket: u64,
        answer: Result<String, String>,
    },
}

/// The light model that explains, which the root tells when it changes (WRITE-20).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Light {
    /// The model `api` is there: the question goes to it.
    Ready(Api),
    /// zendo still checks the login of the model (NAMES-21): the button waits.
    Checking,
    /// No light model is there to ask.
    #[default]
    Missing,
}
