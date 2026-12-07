//! The root side of the backups that wait (WRITE-23): the answers of the runtime and the looks of
//! the disk go to the docs group, and the question of a backup takes the keys of `[question]`
//! while it shows.
use super::*;
use crate::core::app::conflicts::{Found, Msg as ConflictsMsg, Side};

fn conflicts_msg(app: &mut App, cmds: &mut Commands, msg: ConflictsMsg) {
    let at = app.now.local;
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Conflicts(msg, at));
}

/// What the runtime found at the file `path` and its backup, or did with them.
pub(crate) fn backup_found(app: &mut App, cmds: &mut Commands, path: PathBuf, found: Found) {
    conflicts_msg(app, cmds, ConflictsMsg::Found { path, found });
}

/// The backups that a look found (WRITE-23, WRITE-28).
pub(crate) fn backups_seen(app: &mut App, cmds: &mut Commands, backups: std::collections::BTreeMap<PathBuf, crate::docs::disk::Stamp>) {
    conflicts_msg(app, cmds, ConflictsMsg::Seen(backups));
}

/// A key while the question of a backup shows: `yes` keeps the backup, `no` keeps the file, and
/// `esc` decides later (WRITE-29, WRITE-26).
pub(crate) fn key_conflict(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::QuestionAct;
    let answer = match (app.keys.get::<QuestionAct>(&k), app.keys.get::<crate::keys::ListAct>(&k)) {
        (Some(QuestionAct::Yes), _) => Some(Side::Backup),
        (Some(QuestionAct::No), _) => Some(Side::File),
        // The list of the changes scrolls (WRITE-20).
        (_, Some(crate::keys::ListAct::Down)) => return conflicts_msg(app, cmds, ConflictsMsg::Scroll(1)),
        (_, Some(crate::keys::ListAct::Up)) => return conflicts_msg(app, cmds, ConflictsMsg::Scroll(-1)),
        _ if k.code == KeyCode::Esc => None,
        _ => return,
    };
    conflicts_msg(app, cmds, ConflictsMsg::Answer(answer));
}

/// A click on an answer of the question of a backup (WRITE-29, S74-12).
pub(crate) fn click_conflict(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(keep) = p.find(|t| if let Target::ConflictAnswer(keep) = t { Some(*keep) } else { None }) {
        conflicts_msg(app, cmds, ConflictsMsg::Answer(Some(if keep { Side::Backup } else { Side::File })));
    }
}

/// The answer that keeps the backup, and the words of the question that shows.
pub fn question(app: &App) -> (String, String) {
    let (path, text) = app.docs.conflicts().shown().unwrap_or((std::path::Path::new(""), String::new()));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    (format!("keep {name}~~"), text)
}

/// The question of the backup of `path` comes again, if it was put off: an open of the file or a
/// refused change of it (S73-8).
pub(crate) fn show(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    conflicts_msg(app, cmds, ConflictsMsg::Show(path));
}

/// A move, a rename or a delete of a file whose backup waits does not go: the status bar says
/// why, and the question shows again (WRITE-26, S74-7).
pub fn holds_op(app: &mut App, cmds: &mut Commands, op: &FileOp) -> bool {
    let (FileOp::Delete { path } | FileOp::Move { old: path, .. }) = op else { return false };
    if !app.docs.conflicts().holds(path) {
        return false;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    crate::core::app::info::flash(app, format!("{name}: {name}~~ waits for the choice of the version that stays: choose it first"));
    conflicts_msg(app, cmds, ConflictsMsg::Show(path.clone()));
    true
}

/// The quit: the document in write mode is saved first. A text of zendo that waits for the choice
/// of a version and that no file holds keeps zendo open once, with a message; the second quit
/// leaves (WRITE-7, S74-20, S74-6).
pub(crate) fn quit(app: &mut App, cmds: &mut Commands) {
    if app.docs.writer().mode() == Mode::Write {
        crate::core::app::files::save(app, cmds);
    }
    if let Some(path) = app.docs.text_in_no_file().filter(|path| !app.docs.writes().stopped_for(path)) {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Writes(crate::core::app::WritesMsg::ExitStopped(path)));
        return crate::core::app::info::flash(app, format!("{name}: the text of zendo is in no file: it waits for the choice of a version; choose it, or quit again to leave without it"));
    }
    app.quit = true;
}
