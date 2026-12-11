//! The look at the plugin folder of the syntaxes: a syntax that comes or changes there shows its
//! colors while zendo runs (SYNTAX-5). The folder is small, so a look at its list each `EVERY`
//! costs less than a watch that must follow the folder when it comes and goes.

use crate::core::app::Msg;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tokio::sync::mpsc::UnboundedSender;

const EVERY: Duration = Duration::from_secs(2);

/// The syntax files of the folder, each with its size and its time of change, in the order of
/// their paths. Another stamp means another syntax.
pub(crate) fn stamp(dir: &Path) -> Vec<(PathBuf, u64, Option<SystemTime>)> {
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

/// Loads the syntaxes again when the stamp of the folder changes, and tells the screen to draw
/// the new colors. It ends with the screen.
pub fn spawn(sink: UnboundedSender<Msg>) {
    std::thread::spawn(move || {
        let dir = crate::text::syntaxes::dir();
        let mut last = stamp(&dir);
        while !sink.is_closed() {
            std::thread::sleep(EVERY);
            let now = stamp(&dir);
            if now != last {
                last = now;
                crate::text::highlight::reload();
                let _ = sink.send(Msg::Highlighted);
            }
        }
    });
}
