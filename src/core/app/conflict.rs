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
    let answer = match app.keys.get::<QuestionAct>(&k) {
        Some(QuestionAct::Yes) => Some(Side::Backup),
        Some(QuestionAct::No) => Some(Side::File),
        _ if k.code == KeyCode::Esc => None,
        _ => return,
    };
    conflicts_msg(app, cmds, ConflictsMsg::Answer(answer));
}

/// The answer that keeps the backup, and the words of the question that shows.
pub fn question(app: &App) -> (String, String) {
    let (path, text) = app.docs.conflicts().shown().unwrap_or((std::path::Path::new(""), String::new()));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    (format!("keep {name}~~"), text)
}
