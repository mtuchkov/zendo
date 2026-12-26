//! The setting `notes`: the private notes repo of the notes, or `false` for none
//! (docs/zendo/notes-repo.md, PROFILE-22).

use super::UserConfig;
pub use crate::core::shared::notes_repo::NotesRepo;
use crate::setup::sync;
use crate::setup::sync::Location;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::path::{Path, PathBuf};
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
            v => NotesRepo::deserialize(v)
                .map(Notes::Repo)
                .map_err(de::Error::custom),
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

/// The notes folder of `root` on this machine, in the notes repo at `repo` with the name `machine`.
pub fn location(repo: &Path, machine: &str, root: &Path) -> PathBuf {
    let home = env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from);
    sync::location_dir(repo, machine, root, home.as_deref())
}

/// Make the folder and write its location file: machine, path, git origin.
pub fn prepare(repo: &Path, machine: &str, root: &Path) -> io::Result<PathBuf> {
    let dir = location(repo, machine, root);
    let loc = Location {
        machine: machine.to_string(),
        path: root.display().to_string(),
        origin: sync::origin_of(root),
    };
    sync::prepare(&dir, &loc)?;
    Ok(dir)
}
