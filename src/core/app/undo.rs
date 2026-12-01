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
        self.composer_mut().input_mut().commit();
    }

    /// `undo` in write mode: the save comes first, so the loglet has the text of the user, and
    /// the file gets the text after the undo. Before a change of another writer, the question
    /// opens and nothing changes yet (UNDO-12, UNDO-16). `None`: the work is done.
    pub(super) fn write_undo(&mut self) -> Option<bool> {
        self.save();
        self.when_written(AfterWrite::Undo);
        None
    }

    /// `step` goes on when the save before it is on disk: the save can meet a change of another
    /// writer, and the step must see it (UNDO-12).
    fn when_written(&mut self, step: AfterWrite) {
        let waits = self.writer.path().cloned().is_some_and(|path| self.writes.then(&path, step));
        if !waits {
            self.after_write(step);
        }
    }

    pub(crate) fn after_write(&mut self, step: AfterWrite) {
        match step {
            AfterWrite::Undo if self.writer.editor().external_next() => self.writer.set_asks_external(true),
            AfterWrite::Undo => self.undone(Editor::undo),
            AfterWrite::Redo => self.undone(Editor::redo),
        }
    }

    /// `redo` in write mode: the save comes first, so a new change trims the tail (UNDO-3).
    pub(super) fn write_redo(&mut self) -> Option<bool> {
        self.save();
        self.when_written(AfterWrite::Redo);
        None
    }

    /// Undo or redo the document, and write the text after it to the file at once: the file is
    /// the head of the loglet again.
    fn undone(&mut self, step: fn(&mut Editor) -> bool) {
        if step(self.writer.editor_mut()) {
            self.write_note();
        }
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
        self.answer_external(answer);
    }

    /// A click while the question is open: on one of its answers.
    pub(super) fn click_external_question(&mut self, p: &Pointed) {
        if let Some(undo_it) = p.find(|t| if let Target::ExternalAnswer(yes) = t { Some(*yes) } else { None }) {
            self.answer_external(Some(undo_it));
        }
    }

    fn answer_external(&mut self, undo_it: Option<bool>) {
        self.writer.set_asks_external(false);
        match undo_it {
            Some(true) => self.undone(Editor::undo),
            Some(false) => {
                self.writer.editor_mut().keep_external();
                self.write_undo();
            }
            None => {}
        }
    }

    /// Write mode on a document: its stored loglet goes on. A change of the file since the last
    /// save is one external operation (UNDO-4, UNDO-6, UNDO-15).
    pub(crate) fn resume_log(&mut self) {
        let Some(path) = self.writer.path().cloned() else { return };
        let Some(d) = self.logs.get(&self.rel(&path)) else { return };
        let (log, text) = (d.log.clone(), d.text.clone());
        self.writer.editor_mut().resume(log, &text);
    }

    /// The document is on disk in `path`: its loglet goes to `.zendo/db.log.json` (UNDO-4).
    pub(crate) fn keep_log(&mut self, path: &Path) {
        let (log, text) = self.writer.editor_mut().history();
        let rel = self.rel(path);
        self.logs.put(&rel, log, text, self.now.local);
        self.out.push(Cmd::Write { file: Own::Logs, text: self.logs.text() });
    }
}
