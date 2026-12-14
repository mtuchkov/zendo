//! The setting `notes`: the private notes repo of the notes, or `false` for none
//! (docs/zendo/notes-repo.md, PROFILE-22).

use super::UserConfig;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::path::{Path, PathBuf};
use crate::setup::sync;
use crate::setup::sync::{DEFAULT_SECONDS, Location};
use std::{env, io};

/// The setting `notes`: a notes repo, or `notes = false`, which a profile file uses to turn off the
/// notes repo of the config (PROFILE-22).
#[derive(Clone, Debug)]
pub enum Notes {
    Off,
    Repo(NotesRepo),
}

impl Serialize for Notes {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Notes::Off => s.serialize_bool(false),
            Notes::Repo(n) => n.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Notes {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match toml::Value::deserialize(d)? {
            toml::Value::Boolean(false) => Ok(Notes::Off),
            v => NotesRepo::deserialize(v).map(Notes::Repo).map_err(de::Error::custom),
        }
    }
}

impl UserConfig {
    /// The notes repo of these settings: none without `notes` and with `notes = false`.
    pub fn notes_repo(&self) -> Option<&NotesRepo> {
        match &self.notes {
            Some(Notes::Repo(n)) => Some(n),
            _ => None,
        }
    }

    /// The notes repo of these settings, to change it.
    pub fn notes_repo_mut(&mut self) -> Option<&mut NotesRepo> {
        match &mut self.notes {
            Some(Notes::Repo(n)) => Some(n),
            _ => None,
        }
    }
}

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

fn default_sync_seconds() -> u64 {
    DEFAULT_SECONDS
}

impl NotesRepo {
    /// The notes folder of `root` on this machine.
    pub fn location(&self, root: &Path) -> PathBuf {
        let home = env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
        sync::location_dir(&self.path, &self.machine, root, home.as_deref())
    }

    /// Make the folder and write its location file: machine, path, git origin.
    pub fn prepare(&self, root: &Path) -> io::Result<PathBuf> {
        let dir = self.location(root);
        let loc = Location { machine: self.machine.clone(), path: root.display().to_string(), origin: sync::origin_of(root) };
        sync::prepare(&dir, &loc)?;
        Ok(dir)
    }
}

