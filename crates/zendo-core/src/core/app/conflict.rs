//! The root side of the backups that wait (WRITE-23): the answers of the runtime and the looks of
//! the disk go to the docs group, and the question of a backup takes the keys of `[question]`
//! while it shows.
use super::{App, Commands, FileOp, KeyCode, KeyEvent, Path, PathBuf, Pointed, Target};
use crate::core::app::shown;
use crate::core::app::{files_apply, info, write_large};
use crate::core::screen::status;
use crate::core::shared::agent::api::Api;
use crate::core::shared::backup::Side;
use crate::core::shared::backup_io::Light;
use crate::core::{docs, ui};

fn conflicts_msg(app: &mut App, cmds: &mut Commands, msg: docs::Msg) {
    files_apply::docs_msg(app, cmds, msg);
}

/// A command of a backup failed for a text that kept a quit once, and no quit waits: the message
/// keeps the words of the quit (WRITE-7, S74-26). The docs group decides that the text kept it.
pub(in crate::core) fn backup_failed(app: &mut App) {
    if !app.quit {
        app.status.update(
            status::Msg::Append("zendo stays open: quit again to leave without it".into()),
            app.now.instant,
        );
    }
}

/// A key while the question of a backup shows: `yes` keeps the backup, `no` keeps the file, and
/// `esc` decides later (WRITE-29, WRITE-26). The keys that scroll a window move the list of the
/// changes: a row, a page of the rows that show, the top or the bottom (WRITE-20, S77-3).
pub(in crate::core) fn key_conflict(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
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
    conflicts_msg(app, cmds, docs::Msg::backup_answer(answer));
}

/// The list of the changes of the question moves by `by` rows, within the rows that it has on
/// the screen (WRITE-20, S77-1).
pub(in crate::core) fn scroll_conflict(app: &mut App, cmds: &mut Commands, by: isize) {
    let room = ui::conflict_list_room(app);
    conflicts_msg(app, cmds, docs::Msg::backup_scroll(by, room));
}

/// The list of the changes of the question moves by a page, `up` or down, within the rows that it
/// has on the screen (S77-3, S77-9).
fn page_conflict(app: &mut App, cmds: &mut Commands, up: bool) {
    let room = ui::conflict_list_room(app);
    conflicts_msg(app, cmds, docs::Msg::backup_page(up, room));
}

/// The words for the terminal after the exit: the files that another program deleted after their
/// write failed, which the one more try wrote again (S76-17, S76-22, S76-24). The screen is gone
/// when the exit ends. The runtime and the tests read it through `query::exit_words` (CORE-3).
pub(in crate::core) fn exit_words(app: &App) -> Option<String> {
    let again = app.docs.writes_again();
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
    // The writes in order that failed at the quit, which the screen showed only for a moment
    // (WRITE-43, FAIL-6).
    let failed = app.leaving.failed();
    let failed = (!failed.is_empty()).then(|| failed.join("; "));
    let words: Vec<String> = again.into_iter().chain(refused).chain(failed).collect();
    (!words.is_empty()).then(|| words.join("; "))
}

/// A click on an answer of the question of a backup (WRITE-29, S74-12), or on its button that
/// asks Claude to explain the lost changes (WRITE-20).
pub(in crate::core) fn click_conflict(app: &mut App, cmds: &mut Commands, p: &Pointed) {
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
            docs::Msg::backup_answer(Some(if keep { Side::Backup } else { Side::File })),
        );
    }
}

/// The light model of the agent explains the lost changes of the question that shows: one
/// question, a command off the loop, with the ticket of the question (WRITE-20, ASYNC-4,
/// TICKET-1). The backups ask the light model that the link told; with no light model, or while
/// zendo checks its login, the question says so.
fn explain(app: &mut App, cmds: &mut Commands) {
    let agent = info::names(app).agent;
    conflicts_msg(app, cmds, docs::Msg::backup_explain(agent));
}

/// The light model of the names changed, as the link told it: the backups keep it for the next
/// explanation (WRITE-20, NAMES-21).
pub(in crate::core) fn light(app: &mut App, cmds: &mut Commands, api: Option<Api>, checking: bool) {
    let light = match (api, checking) {
        (Some(api), _) => Light::Ready(api),
        (None, true) => Light::Checking,
        (None, false) => Light::Missing,
    };
    conflicts_msg(app, cmds, docs::Msg::backup_light(light));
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
pub(in crate::core) fn show(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    conflicts_msg(app, cmds, docs::Msg::backup_show(path));
}

/// A file operation met the backup of `path` that waits: the backups look at the two files, and
/// the writes of the file wait (WRITE-26, WRITE-23, S73-1).
pub(in crate::core) fn look(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    conflicts_msg(app, cmds, docs::Msg::backup_look(path));
}

/// A move, a rename or a delete of a file whose backup waits does not go: the status bar says
/// why, and the question shows again (WRITE-26, S74-7).
pub(in crate::core) fn holds_op(app: &mut App, cmds: &mut Commands, op: &FileOp) -> bool {
    let (FileOp::Delete { path } | FileOp::Move { old: path, .. }) = op else {
        return false;
    };
    let mut held = false;
    let ask = docs::Msg::Wish(docs::Wish::HoldsOp(path.clone()));
    for out in shown::docs(app, ask) {
        match out {
            docs::Out::HeldBack(path) => {
                held = true;
                held_back(app, &path);
            }
            out => files_apply::docs_said(app, cmds, out),
        }
    }
    held
}

/// A backup of `path` waits for its choice: the op waits, and the status bar says so.
fn held_back(app: &mut App, path: &Path) {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    info::flash(
        app,
        format!("{name}: {name}~~ waits for the choice of the version that stays: choose it first"),
    );
}

/// The quit: the document in write mode is saved first, and the docs group writes each text whose
/// write failed again (S76-12). A text of zendo that waits for the choice of a version and that no
/// file holds keeps zendo open once, with a message; the second quit leaves (WRITE-7, S74-20,
/// S74-6). The docs group decides each step; the root passes its answer on.
pub(in crate::core) fn quit(app: &mut App, cmds: &mut Commands) {
    if !write_large::quit(app, cmds) {
        return;
    }
    files_apply::docs_msg(app, cmds, docs::Msg::editor_save_writing());
    if !write_large::docs_stays(app, cmds, docs::Msg::Quit) {
        app.quit = true;
    }
}

#[cfg(test)]
#[path = "conflict_tests.rs"]
mod tests;
