//! Undo and redo in every input (UNDO-1 to UNDO-16, ADR 0014). After each key, paste and mouse
//! event, the chat input records its changes in its loglet; the text fields do it by themselves.
//! A document records only what zendo saves: its loglet goes to `.zendo/db.log.json` with each
//! save, and comes back when the document opens in write mode. The undo of a change of another
//! writer asks first.
use super::{App, Commands, KeyCode, KeyEvent, Path, Pointed, Target};
use crate::core::agent;
use crate::core::app::{background, chat, docs_calls, files, files_apply, info, input, mouse};
use crate::core::docs;
use crate::core::shared::AfterWrite;
use crate::core::shared::editor_io;
use crate::keys;
use crate::keys::Pane;

/// The question before the undo of an external change (UNDO-12); it names the key of `no` from
/// the keymap (KEYMAP-11).
pub fn external_question(app: &App) -> String {
    let no = app
        .keys
        .key(Pane::Question, "no")
        .map_or("The other answer".to_string(), |key| key.clone());
    format!(
        "The next undo takes back a change of the file from outside zendo: the agent, git or another editor. Undo it? {no} keeps it and undoes your change before it; esc does nothing."
    )
}

pub(in crate::core) fn on_key(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // A key right after the question of the quit (BG-4): `ok` stops them, `esc` leaves them.
    let (ok, esc) = (
        app.keys.get::<keys::QuestionAct>(&k) == Some(keys::QuestionAct::Ok),
        k.code == KeyCode::Esc,
    );
    if background::quit_msg(app, cmds, agent::Msg::quit_answer(ok, esc)) {
        return;
    }
    input::key_in(app, cmds, k);
    commit_edits(app, cmds);
}

pub(in crate::core) fn on_paste(app: &mut App, cmds: &mut Commands, s: String) {
    chat::paste_in(app, cmds, s);
    commit_edits(app, cmds);
}

pub(in crate::core) fn on_mouse(app: &mut App, cmds: &mut Commands, p: Pointed) {
    mouse::mouse_in(app, cmds, p);
    commit_edits(app, cmds);
}

/// The chat input records what changed (UNDO-2). The text fields record their changes by
/// themselves; a document records at each save (UNDO-16).
pub(in crate::core) fn commit_edits(app: &mut App, cmds: &mut Commands) {
    super::chat::input(app, cmds, agent::Msg::input_commit);
}

/// `undo` in write mode: the save comes first, so the loglet has the text of the user, and
/// the file gets the text after the undo. Before a change of another writer, the question
/// opens and nothing changes yet (UNDO-12, UNDO-16). `None`: the work is done.
pub(super) fn write_undo(app: &mut App, cmds: &mut Commands) -> Option<bool> {
    files::save(app, cmds);
    when_written(app, cmds, AfterWrite::Undo);
    None
}

/// The save before `step` is on disk: the editor decides whether the step asks first (UNDO-12).
pub(in crate::core) fn after_write(app: &mut App, cmds: &mut Commands, step: AfterWrite) {
    undone(app, cmds, docs::Msg::editor_after_write(step));
}

/// `redo` in write mode: the save comes first, so a new change trims the tail (UNDO-3).
pub(super) fn write_redo(app: &mut App, cmds: &mut Commands) -> Option<bool> {
    files::save(app, cmds);
    when_written(app, cmds, AfterWrite::Redo);
    None
}

/// A key while the question is open: `y` undoes the external change, `n` keeps it and undoes
/// the change of the user before it, `esc` and every other key close the question and change
/// nothing (UNDO-12, UNDO-14). The undo key again keeps the question open, so that a run of
/// undos stops at it (UNDO-18).
pub(super) fn key_external_question(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{QuestionAct, WriteAct};
    if app.keys.get::<WriteAct>(&k) == Some(WriteAct::Undo) {
        return;
    }
    let answer = match app.keys.get::<QuestionAct>(&k) {
        Some(QuestionAct::Yes) => Some(true),
        Some(QuestionAct::No) => Some(false),
        _ => None,
    };
    answer_external(app, cmds, answer);
}

/// A click while the question is open: on one of its answers.
pub(super) fn click_external_question(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(undo_it) = p.find(|t| {
        if let Target::ExternalAnswer(yes) = t {
            Some(*yes)
        } else {
            None
        }
    }) {
        answer_external(app, cmds, Some(undo_it));
    }
}

/// Write mode on a document: its stored loglet goes on. A change of the file since the last
/// save is one external operation (UNDO-4, UNDO-6, UNDO-15).
pub(in crate::core) fn resume_log(app: &mut App, cmds: &mut Commands) {
    write_starts(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::Wish(docs::Wish::ResumeLog));
}

/// Write mode starts in the workspace of now: the edits of the document that it resumes belong to
/// it, and a new note forgets the document of the write mode before (UNDO-4).
pub(in crate::core) fn write_starts(app: &mut App, cmds: &mut Commands) {
    let ws = docs::Msg::Logs(docs::LogsMsg::WriteStarts(app.state.session));
    files_apply::docs_msg(app, cmds, ws);
}

/// The document is on disk in `path`: its loglet goes to `.zendo/db.log.json` (UNDO-4).
pub(in crate::core) fn keep_log(app: &mut App, cmds: &mut Commands, path: &Path) {
    let rel = info::rel(app, path);
    let ws = app.state.session;
    files_apply::docs_msg(app, cmds, docs::Msg::KeepLog { rel, ws });
}

/// `step` goes on when the save before it is on disk: the save can meet a change of another
/// writer, and the step must see it (UNDO-12).
fn when_written(app: &mut App, cmds: &mut Commands, step: AfterWrite) {
    let then = docs::Msg::Wish(docs::Wish::WritesThen(step));
    let waits = docs_calls::docs_update(app, cmds, then)
        .iter()
        .any(|o| matches!(o, docs::Out::WritesWait));
    if !waits {
        after_write(app, cmds, step);
    }
}

/// Undo or redo the document with `step`, and write the text after it to the file at once: the
/// file is the head of the loglet again.
fn undone(app: &mut App, cmds: &mut Commands, step: docs::Msg) {
    let outs = docs_calls::docs_update(app, cmds, step);
    if outs
        .iter()
        .any(|o| matches!(o, docs::Out::Editor(editor_io::Out::Edited)))
    {
        files::write_note(app, cmds);
    }
}

fn answer_external(app: &mut App, cmds: &mut Commands, undo_it: Option<bool>) {
    files_apply::docs_msg(app, cmds, docs::Msg::editor_asks_external(false));
    match undo_it {
        Some(true) => undone(app, cmds, docs::Msg::editor_rich("undo")),
        Some(false) => {
            files_apply::docs_msg(app, cmds, docs::Msg::editor_keep_external());
            write_undo(app, cmds);
        }
        None => {}
    }
}
