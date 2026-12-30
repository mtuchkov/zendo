//! Which file each tab of the note pane holds (docs/zendo/panes/tabs.md, TABS-29): the runtime looks
//! at all the tabs of a question at once and tells the core, which closes a second tab of a file.
use crate::core::app::Ticket;
use crate::core::shared::tabs_io;
use std::fs;
use std::path::{Path, PathBuf};

/// The answer to the question `ticket` of the tabs of agent session `session` (COMP-6): the file of
/// each of `tabs`, by the path of the tab.
pub(in crate::runtime) fn perform(
    session: usize,
    ticket: Ticket,
    tabs: Vec<(String, PathBuf)>,
) -> tabs_io::News {
    let file = |(key, path): (String, PathBuf)| (key, identity(&path));
    tabs_io::News::Files {
        session,
        ticket,
        files: tabs.into_iter().map(file).collect(),
    }
}

/// The file that `path` names, through symbolic links: its device and its inode, which a hard link
/// and another case of the letters share too; none when it is not there.
#[cfg(unix)]
fn identity(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path).ok()?;
    Some(format!("{}:{}", meta.dev(), meta.ino()))
}

/// The file that `path` names: its path with the symbolic links resolved.
#[cfg(not(unix))]
fn identity(path: &Path) -> Option<String> {
    Some(fs::canonicalize(path).ok()?.display().to_string())
}

#[cfg(all(test, unix))]
#[path = "tab_files_tests.rs"]
mod tests;
