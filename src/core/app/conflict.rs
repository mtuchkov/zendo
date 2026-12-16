//! The root side of the backups that wait (WRITE-23): the answers of the runtime and the looks of
//! the disk go to the docs group, and the question of a backup takes the keys of `[question]`
//! while it shows.
use super::{App, Commands, FileOp, KeyCode, KeyEvent, Mode, PathBuf, Pointed, Target};
use crate::core::app::{files, files_apply, info, write_large};
use crate::core::conflicts::{Msg as ConflictsMsg, Side, Versions};
use crate::core::{docs, status, ui, writes};
use crate::docs::disk;
use std::collections::BTreeMap;

fn conflicts_msg(app: &mut App, cmds: &mut Commands, msg: ConflictsMsg) {
    files_apply::docs_msg(app, cmds, docs::Msg::Conflicts(msg));
}

/// What a save of a large document found at the file `path` and its backup that waits (WRITE-26,
/// A6W-110).
pub(crate) fn backup_found(app: &mut App, cmds: &mut Commands, path: PathBuf, versions: Versions) {
    conflicts_msg(app, cmds, ConflictsMsg::Waits { path, versions });
}

/// A command of the backup of `path` failed. A keep that fails after the quit stayed for its text:
/// the message keeps the words of the quit (WRITE-7, S74-26).
pub(crate) fn backup_failed(app: &mut App, path: &PathBuf) {
    if !app.quit
        && app.docs.writes().stopped_for(path)
        && app.docs.texts_in_no_file().contains(path)
    {
        app.status.update(
            status::Msg::Append("zendo stays open: quit again to leave without it".into()),
            app.now.instant,
        );
    }
}

/// The backups that a look found (WRITE-23, WRITE-28).
pub(crate) fn backups_seen(
    app: &mut App,
    cmds: &mut Commands,
    backups: BTreeMap<PathBuf, disk::Stamp>,
) {
    conflicts_msg(app, cmds, ConflictsMsg::Seen(backups));
}

/// A key while the question of a backup shows: `yes` keeps the backup, `no` keeps the file, and
/// `esc` decides later (WRITE-29, WRITE-26). The keys that scroll a window move the list of the
/// changes: a row, a page of the rows that show, the top or the bottom (WRITE-20, S77-3).
pub(crate) fn key_conflict(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{ChipAct, ListAct, QuestionAct};
    let answer = match (
        app.keys.get::<QuestionAct>(&k),
        app.keys.get::<ListAct>(&k),
        app.keys.get::<ChipAct>(&k),
    ) {
        (Some(QuestionAct::Yes), ..) => Some(Side::Backup),
        (Some(QuestionAct::No), ..) => Some(Side::File),
        (_, Some(ListAct::Down), _) | (_, _, Some(ChipAct::Down)) => {
            return scroll_conflict(app, cmds, 1);
        }
        (_, Some(ListAct::Up), _) | (_, _, Some(ChipAct::Up)) => {
            return scroll_conflict(app, cmds, -1);
        }
        (.., Some(ChipAct::PageDown)) => return page_conflict(app, cmds, false),
        (.., Some(ChipAct::PageUp)) => return page_conflict(app, cmds, true),
        (.., Some(ChipAct::Top)) => return scroll_conflict(app, cmds, isize::MIN),
        (.., Some(ChipAct::Bottom)) => return scroll_conflict(app, cmds, isize::MAX),
        _ if k.code == KeyCode::Esc => None,
        _ => return,
    };
    conflicts_msg(app, cmds, ConflictsMsg::Answer(answer));
}

/// The list of the changes of the question moves by `by` rows, within the rows that it has on
/// the screen (WRITE-20, S77-1).
pub(crate) fn scroll_conflict(app: &mut App, cmds: &mut Commands, by: isize) {
    let room = ui::conflict_list_room(app);
    conflicts_msg(app, cmds, ConflictsMsg::Scroll { by, room });
}

/// The list of the changes of the question moves by a page, `up` or down, within the rows that it
/// has on the screen (S77-3, S77-9).
fn page_conflict(app: &mut App, cmds: &mut Commands, up: bool) {
    let room = ui::conflict_list_room(app);
    conflicts_msg(app, cmds, ConflictsMsg::Page { up, room });
}

/// The words for the terminal after the exit: the files that another program deleted after their
/// write failed, which the one more try wrote again (S76-17, S76-22, S76-24). The screen is gone
/// when the exit ends. The runtime and the tests read it through `query::exit_words` (CORE-3).
pub(crate) fn exit_words(app: &App) -> Option<String> {
    let again = app.docs.writes().view().again;
    let names: Vec<String> = again
        .iter()
        .map(|path| {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let again = (!names.is_empty())
        .then(|| format!("written again: {}, deleted outside", names.join(", ")));
    // The moves that the disk refused during the quit, which no screen showed (FAIL-6, B4B-90).
    let refused = app.docs.moves_refused();
    let refused = (!refused.is_empty()).then(|| refused.join("; "));
    let words: Vec<String> = again.into_iter().chain(refused).collect();
    (!words.is_empty()).then(|| words.join("; "))
}

/// A click on an answer of the question of a backup (WRITE-29, S74-12), or on its button that
/// asks Claude to explain the lost changes (WRITE-20).
pub(crate) fn click_conflict(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if p.on(&Target::ConflictExplain) {
        return explain(app, cmds);
    }
    if let Some(keep) = p.find(|t| {
        if let Target::ConflictAnswer(keep) = t {
            Some(*keep)
        } else {
            None
        }
    }) {
        conflicts_msg(
            app,
            cmds,
            ConflictsMsg::Answer(Some(if keep { Side::Backup } else { Side::File })),
        );
    }
}

/// The light model of the agent explains the lost changes of the question that shows: one
/// question, a command off the loop, with the ticket of the question (WRITE-20, ASYNC-4,
/// TICKET-1). The backups ask the model that the root gives them; with no light model, or while
/// zendo checks its login, the question says so.
fn explain(app: &mut App, cmds: &mut Commands) {
    use crate::core::conflicts::Light;
    let link = app.agent.link_view();
    let light = match (link.api, link.api_pending) {
        (Some(api), _) => Light::Ready(api.clone()),
        (None, true) => Light::Checking,
        (None, false) => Light::Missing,
    };
    let agent = info::names(app).agent;
    conflicts_msg(app, cmds, ConflictsMsg::Explain { light, agent });
}

/// The answer that keeps the backup, and the words of the question that shows.
pub fn question(app: &App) -> (String, String) {
    let view = app.docs.conflicts_view();
    (format!("keep {}~~", view.name), view.words)
}

/// What the agent says about the lost changes of the question that shows (WRITE-20).
pub fn explanation(app: &App) -> Option<String> {
    app.docs.conflicts_view().explanation
}

/// The question of the backup of `path` comes again, if it was put off: an open of the file or a
/// refused change of it (S73-8).
pub(crate) fn show(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    conflicts_msg(app, cmds, ConflictsMsg::Show(path));
}

/// A file operation met the backup of `path` that waits: the backups look at the two files, and
/// the writes of the file wait (WRITE-26, WRITE-23, S73-1).
pub(crate) fn look(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    conflicts_msg(app, cmds, ConflictsMsg::Look(path));
}

/// A move, a rename or a delete of a file whose backup waits does not go: the status bar says
/// why, and the question shows again (WRITE-26, S74-7).
pub fn holds_op(app: &mut App, cmds: &mut Commands, op: &FileOp) -> bool {
    let (FileOp::Delete { path } | FileOp::Move { old: path, .. }) = op else {
        return false;
    };
    if !app.docs.backup_holds(path) {
        return false;
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    info::flash(
        app,
        format!("{name}: {name}~~ waits for the choice of the version that stays: choose it first"),
    );
    conflicts_msg(app, cmds, ConflictsMsg::Show(path.clone()));
    true
}

/// The quit: the document in write mode is saved first, and each text whose write failed is written
/// again (S76-12). A text of zendo that waits for the choice of a version and that no file holds
/// keeps zendo open once, with a message; the second quit leaves (WRITE-7, S74-20, S74-6).
pub(crate) fn quit(app: &mut App, cmds: &mut Commands) {
    if !write_large::quit(app, cmds) {
        return;
    }
    if app.docs.writer().mode() == Mode::Write {
        files::save(app, cmds);
    }
    // A text whose write failed gets one more try; a deleted document has none (WRITE-7, S76-12,
    // S76-16).
    let unsaved: Vec<(PathBuf, String)> = app
        .docs
        .writes()
        .unsaved()
        .map(|(path, text, _)| (path.clone(), text.to_string()))
        .collect();
    unsaved
        .into_iter()
        .for_each(|(path, text)| files::write_doc(app, cmds, path, text));
    // Each such text is named (B4B-94).
    let lost: Vec<PathBuf> = app
        .docs
        .texts_in_no_file()
        .into_iter()
        .filter(|path| !app.docs.writes().stopped_for(path))
        .collect();
    if !lost.is_empty() {
        let names: Vec<String> = lost
            .iter()
            .map(|path| {
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        lost.into_iter().for_each(|path| {
            files_apply::docs_msg(app, cmds, docs::Msg::Writes(writes::Msg::ExitStopped(path)))
        });
        return info::flash(
            app,
            format!(
                "{}: the text of zendo is in no file: it waits for the choice of a version; choose it, or quit again to leave without it",
                names.join(", ")
            ),
        );
    }
    app.quit = true;
}

#[cfg(test)]
#[path = "conflict_tests.rs"]
mod tests;
