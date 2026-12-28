//! The quit waits for the writes (WRITE-7, WRITE-41 to WRITE-43, DOC-36): the root gives the
//! ending the facts of each step, drops the input of the user while the quit waits, judges whether
//! the exit still waits, and lays the line of the wait. The ending keeps the wait, with the fact of
//! the runtime whether a change in order waits (CORE-3).
use super::{App, Commands, KeyEvent, Msg};
use crate::core::app::leaving_group::{self, Waiting};
use crate::core::app::{cli, leaving};
use crate::keys::{GlobalAct, Pane};
use std::path::{Path, PathBuf};

/// The end of each step: the wait of the quit follows the files that it waits for, at the time of
/// the step; with no quit and no wait there is nothing to follow.
pub(in crate::core) fn follow(app: &mut App, cmds: &mut Commands) {
    if !app.quit && !app.leaving.waits() {
        return;
    }
    let files = if app.quit {
        app.docs.writes_waited()
    } else {
        Vec::new()
    };
    let done = cli::writes_done(app);
    let msg = leaving_group::Msg::follow(app.quit, files, done, app.now.instant);
    leaving::leaving_msg(app, cmds, msg);
}

/// While the quit waits, a key, a paste or a click is dropped, not kept for later; the quit key
/// goes to the ending, which gives the writes up only once the line offers it (WRITE-7, WRITE-42).
/// True when the message is dropped.
pub(in crate::core) fn drops(app: &mut App, cmds: &mut Commands, msg: &Msg) -> bool {
    if !app.quit || !matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) {
        return false;
    }
    if let Msg::Key(key) = msg
        && quits(app, key)
    {
        let pressed = leaving_group::Msg::quit_key(app.now.instant);
        leaving::leaving_msg(app, cmds, pressed);
    }
    true
}

/// `key` is a key of the action quit of the keymap (KEYMAP-5).
fn quits(app: &App, key: &KeyEvent) -> bool {
    app.keys.get::<GlobalAct>(key) == Some(GlobalAct::Quit)
}

/// The quit waits: for a write of user data, or for a change that the runtime does in order, as it
/// told; not for what the user gave up at the offer (WRITE-7, WRITE-42). The answer of the keep of
/// the settings of the run counts as a write that is not done, so the offer gives it up too (KEEP-9).
pub(in crate::core) fn exit_waits(app: &App) -> bool {
    let done = cli::writes_done(app) && !app.run_settings.keeping();
    app.quit && app.leaving.holds(done)
}

/// The line of the wait of the quit at the bottom of the screen: the files, that zendo closes when
/// they are written, the files written of all, and the seconds; after `NO_ANSWER` with no answer,
/// first the quit key that ends zendo without them, so that a narrow screen keeps it (WRITE-41,
/// WRITE-42).
pub(in crate::core) fn line(app: &App) -> Option<String> {
    let wait = app.leaving.waiting().filter(|_| exit_waits(app))?;
    let names = names(&wait.files);
    let saving = match names.as_deref() {
        Some(names) => format!("saving {names}…"),
        None => "saving…".to_string(),
    };
    let Some(silent) = wait.offer else {
        return Some(format!(
            "{saving} zendo closes when {} · {}",
            done(&wait),
            count(&wait)
        ));
    };
    let lost = names.map_or("what is not saved is lost".to_string(), |names| {
        format!("the edits of {names} are lost")
    });
    let offer = app
        .keys
        .key(Pane::Global, "quit")
        .map(|key| format!("{key}: quit now, {lost} · "))
        .unwrap_or_default();
    Some(format!("{offer}{saving} no answer for {silent} s"))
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
