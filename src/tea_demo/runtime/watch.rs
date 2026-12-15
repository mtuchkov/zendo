//! The source of `store::Sub::File`: a watch of the folder of the state file, so that a rename
//! that replaces the file is seen too (WRITE-16). The backup `name~` is not a change (WRITE-24).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use notify::{RecursiveMode, Watcher};

use crate::tea_demo::core::store;

/// Where a watch puts what it sees: messages of the store.
pub type Tell = Box<dyn Fn(store::Msg) + Send>;

/// The service behind the subscription to the file. Tests give one that they control.
pub trait Watch: Send + Sync {
    /// Starts the watch; it runs until the value that comes back is dropped. The start can wait
    /// for the system.
    fn start(&self, tell: Tell) -> Result<Box<dyn Send>, String>;
}

pub struct FolderWatch {
    file: PathBuf,
}

impl FolderWatch {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }
}

impl Watch for FolderWatch {
    fn start(&self, tell: Tell) -> Result<Box<dyn Send>, String> {
        let name = self.file.file_name().map(ToOwned::to_owned);
        let on_event = move |event: notify::Result<notify::Event>| {
            if let Some(msg) = message(event, name.as_deref()) {
                tell(msg);
            }
        };
        let mut watcher = notify::recommended_watcher(on_event).map_err(|e| e.to_string())?;
        let folder = self.file.parent().unwrap_or(Path::new("."));
        watcher
            .watch(folder, RecursiveMode::NonRecursive)
            .map_err(|e| e.to_string())?;
        Ok(Box::new(watcher))
    }
}

/// What an event of the watcher means for the store. A watch that fails while it runs is a
/// failure for the core, as one that does not start (MSG-7).
fn message(event: notify::Result<notify::Event>, name: Option<&OsStr>) -> Option<store::Msg> {
    let event = match event {
        Ok(event) => event,
        Err(error) => return Some(store::Msg::WatchFailed(error.to_string())),
    };
    // The watcher lost events, or cannot say which file changed: the file may be the one.
    let unknown = event.need_rescan() || event.paths.is_empty();
    let ours = event.paths.iter().any(|p| p.file_name() == name);
    (!event.kind.is_access() && (unknown || ours)).then_some(store::Msg::Changed)
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
