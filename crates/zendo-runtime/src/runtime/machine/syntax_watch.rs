//! The source of the plugin folder of the syntaxes, for `Sub::Syntaxes` of the core: it tells when
//! a syntax comes or changes there, and the core asks for a load (SYNTAX-5). The folder is small, so
//! a look at its list each `EVERY` costs less than a watch that must follow the folder when it
//! comes and goes.

use crate::core::machine::syntax_ask::Msg as SyntaxMsg;
use crate::runtime::platform::sources::{Watched, watched};
use crate::runtime::platform::syntax_load;
use crate::runtime::platform::syntax_load::{Stamp, stamp};
use crate::runtime::sink::Sink;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

const EVERY: Duration = Duration::from_secs(2);

/// The source: a message of the question about the syntaxes when the stamp of the folder changes,
/// while the core listens (ADR 0043).
pub(in crate::runtime) fn watch_syntaxes(dir: Watched<PathBuf>, sink: Sink<SyntaxMsg>) {
    watch_from(dir, sink, syntax_load::read_stamp);
}

/// `watch_syntaxes` whose first look compares with the stamp that `read` gives for the folder: the
/// stamp of the folder as the load at the start read it.
fn watch_from(
    dir: Watched<PathBuf>,
    sink: Sink<SyntaxMsg>,
    read: impl FnOnce(&Path) -> Option<Stamp>,
) {
    let mut last = watched(&dir).and_then(|dir| read(&dir));
    while let Some(dir) = watched(&dir).filter(|_| !sink.is_closed()) {
        let now = stamp(&dir);
        if last.as_ref().is_some_and(|last| *last != now) {
            sink.send(SyntaxMsg::Changed { dir: dir.clone() });
        }
        last = Some(now);
        thread::sleep(EVERY);
    }
}

#[cfg(test)]
#[path = "syntax_watch_tests.rs"]
mod tests;
