//! The watches of the operating system for the source of the tree (ADR 0036): on Linux one
//! inotify watch for each folder, without recursion; on macOS one FSEvents stream for the start of
//! the walk and all under it. A test gives a backend of its own.
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use super::given_paths::Given;
use notify::{RecursiveMode, Watcher as _, event};
use std::fs;
use std::io::ErrorKind;
use std::sync::mpsc;

/// What the watch of the operating system heard.
pub(in crate::runtime) enum Heard {
    /// A change of these paths. `dropped`: the paths went or moved away, and the watcher dropped
    /// its watches of them and of the folders under them.
    Paths { paths: Vec<PathBuf>, dropped: bool },
    /// Events were lost: only a full walk knows what changed.
    Lost,
}

/// Why the operating system refused a watch.
pub(in crate::runtime) enum Refused {
    /// The user has as many watches as the limit lets (FILES-104).
    Limit,
    /// The folder is not there any more.
    Gone,
    Other(String),
}

/// The watches of the folders of the tree.
pub(in crate::runtime) trait Watcher: Send {
    fn watch(&mut self, folder: &Path) -> Result<(), Refused>;
    fn unwatch(&mut self, folder: &Path);
}

/// A watcher that runs, and what it hears.
pub(in crate::runtime) type Started = (Box<dyn Watcher>, Receiver<Heard>);

/// What the watches come from: how the source starts a watcher, and the limit of the watches of
/// the user, where the system has one.
#[derive(Clone, Copy)]
pub(crate) struct Backend {
    pub(in crate::runtime) start: fn() -> Result<Started, String>,
    pub(in crate::runtime) limit: fn() -> Option<u64>,
}

impl Backend {
    /// The watches of the operating system.
    pub(crate) fn system() -> Backend {
        Backend { start, limit }
    }
}

/// The limit of the inotify watches of the user; zendo reads the file itself.
fn limit() -> Option<u64> {
    fs::read_to_string("/proc/sys/fs/inotify/max_user_watches")
        .ok()?
        .trim()
        .parse()
        .ok()
}

struct Notify {
    inner: notify::RecommendedWatcher,
    /// The real paths of the roots of the streams: FSEvents names them (#214). inotify tells the
    /// path that was given, so on Linux no root is noted and an event costs nothing more.
    #[cfg(target_os = "macos")]
    given: Given,
    /// The folders of the streams on macOS: each one watches all under it.
    #[cfg(target_os = "macos")]
    roots: Vec<PathBuf>,
}

impl Watcher for Notify {
    #[cfg(not(target_os = "macos"))]
    fn watch(&mut self, folder: &Path) -> Result<(), Refused> {
        self.inner
            .watch(folder, RecursiveMode::NonRecursive)
            .map_err(refused)
    }

    /// A stream watches a folder that no stream holds and all under it: the start of the walk, the
    /// notes folder, the folders of the rules. The folders come in path order, so a folder comes
    /// after the folder that holds it. The events of the folders that the walk skips find no
    /// folder of the walk and change nothing.
    #[cfg(target_os = "macos")]
    fn watch(&mut self, folder: &Path) -> Result<(), Refused> {
        if self.roots.iter().any(|root| folder.starts_with(root)) {
            return Ok(());
        }
        self.inner
            .watch(folder, RecursiveMode::Recursive)
            .map_err(refused)?;
        self.given.note(folder);
        self.roots.push(folder.to_path_buf());
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    fn unwatch(&mut self, folder: &Path) {
        let _ = self.inner.unwatch(folder);
    }

    /// Only the folder of a stream ends a stream; the others have none of their own.
    #[cfg(target_os = "macos")]
    fn unwatch(&mut self, folder: &Path) {
        if let Some(at) = self.roots.iter().position(|root| root == folder) {
            self.roots.remove(at);
            let _ = self.inner.unwatch(folder);
            self.given.forget(folder);
        }
    }
}

fn refused(error: notify::Error) -> Refused {
    match error.kind {
        notify::ErrorKind::MaxFilesWatch => Refused::Limit,
        notify::ErrorKind::PathNotFound => Refused::Gone,
        notify::ErrorKind::Io(e) if e.kind() == ErrorKind::NotFound => Refused::Gone,
        _ => Refused::Other(error.to_string()),
    }
}

/// The event drops the watches of its paths: notify ends the watch of a path that went or moved
/// away, and the watches of the paths under it, also when a folder comes back to the path.
fn drops(kind: &notify::EventKind) -> bool {
    use notify::event::{ModifyKind, RenameMode};
    matches!(
        kind,
        notify::EventKind::Remove(_)
            | notify::EventKind::Modify(ModifyKind::Name(RenameMode::From | RenameMode::Any))
    )
}

/// What an event of the watcher tells the source, with its paths in the form the user gave (#214).
fn heard_of(event: notify::Result<notify::Event>, given: &Given) -> Option<Heard> {
    match event {
        // A read, or a change of the text of a file alone, changes no list of files.
        Ok(e)
            if e.kind.is_access()
                || matches!(
                    e.kind,
                    notify::EventKind::Modify(event::ModifyKind::Data(_))
                ) =>
        {
            None
        }
        Ok(e) if !e.need_rescan() && !e.paths.is_empty() => Some(Heard::Paths {
            dropped: drops(&e.kind),
            paths: given.all(e.paths),
        }),
        _ => Some(Heard::Lost),
    }
}

fn start() -> Result<Started, String> {
    let (tell, heard) = mpsc::channel();
    let given = Given::default();
    let told = given.clone();
    #[cfg(not(target_os = "macos"))]
    drop(given);
    let inner = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        heard_of(event, &told)
            .into_iter()
            .for_each(|h| drop(tell.send(h)));
    })
    .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let watcher = Notify {
        inner,
        given,
        roots: Vec::new(),
    };
    #[cfg(not(target_os = "macos"))]
    let watcher = Notify { inner };
    Ok((Box::new(watcher), heard))
}

#[cfg(test)]
#[path = "tree_watcher_tests.rs"]
mod tests;
