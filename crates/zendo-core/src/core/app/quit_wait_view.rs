//! What the screen shows of the quit that waits: the line of the wait at the bottom (WRITE-41),
//! while the window of the quit does not show.
use super::{exit_waits, window};
use crate::core::app::App;
use crate::core::app::leaving_group::Waiting;
use std::path::{Path, PathBuf};

/// The line of the wait of the quit at the bottom of the screen: the files, that zendo closes when
/// they are written, the files written of all, and the seconds; none while the window of the quit
/// shows (WRITE-41).
pub(in crate::core) fn line(app: &App) -> Option<String> {
    let wait = app
        .leaving
        .waiting()
        .filter(|_| exit_waits(app) && window(app).is_none())?;
    let stopping = app.leaving.stopping().unwrap_or(0);
    if wait.files.is_empty() && app.leaving.in_order() != Some(true) && stopping > 0 {
        let programs = if stopping == 1 { "program" } else { "programs" };
        return Some(format!(
            "stopping {stopping} {programs}… zendo closes when they end · {} s",
            wait.seconds
        ));
    }
    let saving = match names(&wait.files) {
        Some(names) => format!("saving {names}…"),
        None => "saving…".to_string(),
    };
    Some(format!(
        "{saving} zendo closes when {} · {}",
        done(&wait),
        count(&wait)
    ))
}

/// "it is done" for one file or none, "they are done" for more.
fn done(wait: &Waiting) -> &'static str {
    if wait.files.len() > 1 {
        "they are done"
    } else {
        "it is done"
    }
}

/// The seconds of the wait, after the files written of all when the quit waited for more than one.
fn count(wait: &Waiting) -> String {
    if wait.total > 1 {
        format!("{} of {} · {} s", wait.written, wait.total, wait.seconds)
    } else {
        format!("{} s", wait.seconds)
    }
}

/// The name of the first file, and how many more there are; none for no file.
fn names(files: &[PathBuf]) -> Option<String> {
    let first = files.first().map(|file| name(file))?;
    Some(match files.len() - 1 {
        0 => first,
        1 => format!("{first} and 1 more file"),
        more => format!("{first} and {more} more files"),
    })
}

/// The name of the file of `path`.
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
