//! Undo and redo in every input (UNDO-1 to UNDO-16, ADR 0014). After each key, paste and mouse
//! event, the chat input records its changes in its loglet; the text fields do it by themselves.
//! A document records only what zendo saves: its loglet goes to `.zendo/db.log.json` with each
//! save, and comes back when the document opens in write mode. The undo of a change of another
//! writer asks first.
use super::{App, Commands, KeyCode, KeyEvent, Path, Pointed, Target};
use crate::core::shared::AfterWrite;

/// The question before the undo of an external change (UNDO-12); it names the key of `no` from
/// the keymap (KEYMAP-11).
pub fn external_question(app: &App) -> String {
    let no = app
        .keys
        .key(crate::keys::Pane::Question, "no")
        .map_or("The other answer".to_string(), |key| key.clone());
    format!(
        "The next undo takes back a change of the file from outside zendo: the agent, git or another editor. Undo it? {no} keeps it and undoes your change before it; esc does nothing."
    )
}

pub(crate) fn on_key(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    // A key right after the question of the quit (BG-4): `ok` stops them, `esc` leaves them.
    let (ok, esc) = (
        app.keys.get::<crate::keys::QuestionAct>(&k) == Some(crate::keys::QuestionAct::Ok),
        k.code == KeyCode::Esc,
    );
    if crate::core::app::background::background_msg(
        app,
        cmds,
        crate::core::background::Msg::Answer { ok, esc },
    ) {
        return;
    }
    crate::core::app::input::key_in(app, cmds, k);
    commit_edits(app, cmds);
}

pub(crate) fn on_paste(app: &mut App, cmds: &mut Commands, s: String) {
    crate::core::app::chat::paste_in(app, cmds, s);
    commit_edits(app, cmds);
}

pub(crate) fn on_mouse(app: &mut App, cmds: &mut Commands, p: Pointed) {
    crate::core::app::mouse::mouse_in(app, cmds, p);
    commit_edits(app, cmds);
}

/// The chat input records what changed (UNDO-2). The text fields record their changes by
/// themselves; a document records at each save (UNDO-16).
pub(crate) fn commit_edits(app: &mut App, cmds: &mut Commands) {
    super::chat::input(app, cmds, crate::core::app::ComposerMsg::Commit);
}

/// `undo` in write mode: the save comes first, so the loglet has the text of the user, and
/// the file gets the text after the undo. Before a change of another writer, the question
/// opens and nothing changes yet (UNDO-12, UNDO-16). `None`: the work is done.
pub(super) fn write_undo(app: &mut App, cmds: &mut Commands) -> Option<bool> {
    crate::core::app::files::save(app, cmds);
    when_written(app, cmds, AfterWrite::Undo);
    None
}

pub(crate) fn after_write(app: &mut App, cmds: &mut Commands, step: AfterWrite) {
    match step {
        AfterWrite::Undo if app.docs.writer().editor().external_next() => {
            crate::core::app::files_apply::docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Editor(crate::core::editor::Msg::AsksExternal(true)),
            )
        }
        AfterWrite::Undo => undone(app, cmds, "undo"),
        AfterWrite::Redo => undone(app, cmds, "redo"),
    }
}

/// `redo` in write mode: the save comes first, so a new change trims the tail (UNDO-3).
pub(super) fn write_redo(app: &mut App, cmds: &mut Commands) -> Option<bool> {
    crate::core::app::files::save(app, cmds);
    when_written(app, cmds, AfterWrite::Redo);
    None
}

/// A key while the question is open: `y` undoes the external change, `n` keeps it and undoes
/// the change of the user before it, `esc` and every other key do nothing (UNDO-12, UNDO-14).
pub(super) fn key_external_question(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::QuestionAct;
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
pub(crate) fn resume_log(app: &mut App, cmds: &mut Commands) {
    let Some(path) = app.docs.writer().path().cloned() else {
        return;
    };
    let Some(d) = app
        .docs
        .logs()
        .get(&crate::core::app::info::rel(app, &path))
    else {
        return;
    };
    let (log, text) = (d.log.clone(), d.text.clone());
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::Resume { log, text }),
    );
}

/// The document is on disk in `path`: its loglet goes to `.zendo/db.log.json` (UNDO-4).
pub(crate) fn keep_log(app: &mut App, cmds: &mut Commands, path: &Path) {
    let rel = crate::core::app::info::rel(app, path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::KeepLog { rel });
}

/// `step` goes on when the save before it is on disk: the save can meet a change of another
/// writer, and the step must see it (UNDO-12).
fn when_written(app: &mut App, cmds: &mut Commands, step: AfterWrite) {
    let then = |path| crate::core::docs::Msg::Writes(crate::core::writes::Msg::Then { path, step });
    let waits = app.docs.writer().path().cloned().is_some_and(|path| {
        super::docs_calls::docs_update(app, cmds, then(path))
            .iter()
            .any(|o| {
                matches!(
                    o,
                    crate::core::docs::Out::Writes(crate::core::writes::Out::Waits)
                )
            })
    });
    if !waits {
        after_write(app, cmds, step);
    }
}

/// Undo or redo the document, and write the text after it to the file at once: the file is
/// the head of the loglet again.
fn undone(app: &mut App, cmds: &mut Commands, step: &'static str) {
    let outs = crate::core::app::docs_calls::docs_update(
        app,
        cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::Rich(step)),
    );
    if outs.iter().any(|o| {
        matches!(
            o,
            crate::core::docs::Out::Editor(crate::core::editor::Out::Edited)
        )
    }) {
        crate::core::app::files::write_note(app, cmds);
    }
}

fn answer_external(app: &mut App, cmds: &mut Commands, undo_it: Option<bool>) {
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::AsksExternal(false)),
    );
    match undo_it {
        Some(true) => undone(app, cmds, "undo"),
        Some(false) => {
            crate::core::app::files_apply::docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Editor(crate::core::editor::Msg::KeepExternal),
            );
            write_undo(app, cmds);
        }
        None => {}
    }
}
