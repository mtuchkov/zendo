//! The source of the plugin folder of the syntaxes, for `Sub::Syntaxes` of the core: it tells when
//! a syntax comes or changes there, and the core asks for a load (SYNTAX-5). The folder is small, so
//! a look at its list each `EVERY` costs less than a watch that must follow the folder when it
//! comes and goes.

use super::sources::{Watched, watched};
use crate::core::app::Msg;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tokio::sync::mpsc::UnboundedSender;

const EVERY: Duration = Duration::from_secs(2);

/// The syntax files of a folder, each with its size and its time of change.
pub(crate) type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;

/// The syntax files of the folder, each with its size and its time of change, in the order of
/// their paths. Another stamp means another syntax.
pub(crate) fn stamp(dir: &Path) -> Stamp {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "sublime-syntax"))
        .map(|e| {
            let meta = e.metadata().ok();
            (e.path(), meta.as_ref().map_or(0, std::fs::Metadata::len), meta.and_then(|m| m.modified().ok()))
        })
        .collect();
    files.sort();
    files
}

/// The source: a message when the stamp of the folder changes, while the core listens.
pub(super) fn watch_syntaxes(dir: Watched<PathBuf>, sink: UnboundedSender<Msg>) {
    watch_from(dir, sink, super::syntax_load::read_stamp);
}

/// `watch_syntaxes` whose first look compares with the stamp that `read` gives for the folder: the
/// stamp of the folder as the load at the start read it.
fn watch_from(dir: Watched<PathBuf>, sink: UnboundedSender<Msg>, read: impl FnOnce(&Path) -> Option<Stamp>) {
    let mut last = watched(&dir).and_then(|dir| read(&dir));
    while let Some(dir) = watched(&dir).filter(|_| !sink.is_closed()) {
        let now = stamp(&dir);
        if last.as_ref().is_some_and(|last| *last != now) {
            let _ = sink.send(Msg::SyntaxesChanged);
        }
        last = Some(now);
        std::thread::sleep(EVERY);
    }
}

/// The load that the core asked for: the syntaxes of the plugin folder `dir`, built again.
pub(super) fn load(dir: &Path) -> Vec<Msg> {
    super::syntax_load::load(dir);
    vec![Msg::SyntaxesLoaded]
}

#[cfg(test)]
#[path = "syntax_watch_tests.rs"]
mod tests;
