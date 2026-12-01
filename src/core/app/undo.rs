//! Undo and redo in every input (UNDO-1 to UNDO-16, ADR 0014). After each key, paste and mouse
//! event, the chat input records its changes in its loglet; the text fields do it by themselves.
//! A document records only what zendo saves: its loglet goes to `.zendo/db.log.json` with each
//! save, and comes back when the document opens in write mode. The undo of a change of another
//! writer asks first.
use super::writes::AfterWrite;
use super::*;

/// The question before the undo of an external change (UNDO-12).
pub const EXTERNAL_QUESTION: &str = "The next undo takes back a change of the file from outside zendo: the agent, git or another editor. Undo it? n keeps it and undoes your change before it; esc does nothing.";

impl App {
    pub(crate) fn on_key(&mut self, k: KeyEvent) {
        // A key right after the question of the quit (BG-4): `ok` stops them, `esc` leaves them.
        let (ok, esc) = (self.keys.get::<crate::keys::QuestionAct>(&k) == Some(crate::keys::QuestionAct::Ok), k.code == KeyCode::Esc);
        if self.background_msg(crate::core::background::Msg::Answer { ok, esc, at: self.now.instant }) {
            return;
        }
        self.key_in(k);
        self.commit_edits();
    }

    pub(crate) fn on_paste(&mut self, s: String) {
        self.paste_in(s);
        self.commit_edits();
    }

    pub(crate) fn on_mouse(&mut self, p: Pointed) {
        self.mouse_in(p);
        self.commit_edits();
    }

    /// The chat input records what changed (UNDO-2). The text fields record their changes by
    /// themselves; a document records at each save (UNDO-16).
    pub(crate) fn commit_edits(&mut self) {
        super::chat::input(self, crate::app::ComposerMsg::Commit);
    }

    /// `undo` in write mode: the save comes first, so the loglet has the text of the user, and
    /// the file gets the text after the undo. Before a change of another writer, the question
    /// opens and nothing changes yet (UNDO-12, UNDO-16). `None`: the work is done.
    pub(super) fn write_undo(&mut self) -> Option<bool> {
        self.save();
        when_written(self, AfterWrite::Undo);
        None
    }

    pub(crate) fn after_write(&mut self, step: AfterWrite) {
        match step {
            AfterWrite::Undo if self.docs.writer.editor().external_next() => self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::AsksExternal(true))),
            AfterWrite::Undo => undone(self, "undo"),
            AfterWrite::Redo => undone(self, "redo"),
        }
    }

    /// `redo` in write mode: the save comes first, so a new change trims the tail (UNDO-3).
    pub(super) fn write_redo(&mut self) -> Option<bool> {
        self.save();
        when_written(self, AfterWrite::Redo);
        None
    }

    /// A key while the question is open: `y` undoes the external change, `n` keeps it and undoes
    /// the change of the user before it, `esc` and every other key do nothing (UNDO-12, UNDO-14).
    pub(super) fn key_external_question(&mut self, k: KeyEvent) {
        use crate::keys::QuestionAct;
        let answer = match self.keys.get::<QuestionAct>(&k) {
            Some(QuestionAct::Yes) => Some(true),
            Some(QuestionAct::No) => Some(false),
            _ => None,
        };
        answer_external(self, answer);
    }

    /// A click while the question is open: on one of its answers.
    pub(super) fn click_external_question(&mut self, p: &Pointed) {
        if let Some(undo_it) = p.find(|t| if let Target::ExternalAnswer(yes) = t { Some(*yes) } else { None }) {
            answer_external(self, Some(undo_it));
        }
    }

    /// Write mode on a document: its stored loglet goes on. A change of the file since the last
    /// save is one external operation (UNDO-4, UNDO-6, UNDO-15).
    pub(crate) fn resume_log(&mut self) {
        let Some(path) = self.docs.writer.path().cloned() else { return };
        let Some(d) = self.docs.logs.get(&self.rel(&path)) else { return };
        let (log, text) = (d.log.clone(), d.text.clone());
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Resume { log, text }));
    }

    /// The document is on disk in `path`: its loglet goes to `.zendo/db.log.json` (UNDO-4).
    pub(crate) fn keep_log(&mut self, path: &Path) {
        let outs = self.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::History));
        let history = outs.into_iter().find_map(|o| if let crate::core::docs::Out::Editor(crate::core::editor::Out::History { log, text }) = o { Some((log, text)) } else { None });
        let Some((log, text)) = history else { return };
        let rel = self.rel(path);
        self.docs_msg(crate::core::docs::Msg::Logs(crate::app::LogsMsg::Put { rel, log, text, at: self.now.local }));
        self.out.push(Cmd::Write { file: Own::Logs, text: self.docs.logs.text() });
    }
}

/// `step` goes on when the save before it is on disk: the save can meet a change of another
/// writer, and the step must see it (UNDO-12).
fn when_written(app: &mut App, step: AfterWrite) {
    let waits = app.docs.writer.path().cloned().is_some_and(|path| super::docs_calls::writes(app, crate::app::WritesMsg::Then { path, step }).iter().any(|o| matches!(o, crate::app::WritesOut::Waits)));
    if !waits {
        app.after_write(step);
    }
}

/// Undo or redo the document, and write the text after it to the file at once: the file is
/// the head of the loglet again.
fn undone(app: &mut App, step: &'static str) {
    let outs = app.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Rich(step)));
    if outs.iter().any(|o| matches!(o, crate::core::docs::Out::Editor(crate::core::editor::Out::Edited))) {
        app.write_note();
    }
}

fn answer_external(app: &mut App, undo_it: Option<bool>) {
    app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::AsksExternal(false)));
    match undo_it {
        Some(true) => undone(app, "undo"),
        Some(false) => {
            app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::KeepExternal));
            app.write_undo();
        }
        None => {}
    }
}
