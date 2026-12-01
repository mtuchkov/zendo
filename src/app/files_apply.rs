//! The app side of the file actions: what an `Effect` of the files changes in the chat, the
//! sessions, the tree and the focus (ADR 0008).
use super::*;

impl App {
    /// Do what a sub-state asked for.
    pub(crate) fn apply(&mut self, effect: Option<Effect>) {
        match effect {
            None => {}
            Some(Effect::Flash(text)) => self.flash(text),
            Some(Effect::Deleted(key)) => self.file_deleted(key),
            Some(Effect::Moved { old, target, done }) => self.file_moved(&old, &target, done),
            Some(Effect::MadeFile(path)) => self.file_made(path),
            Some(Effect::Do(op)) => {
                // The runtime moves the file before the writes that come after this command:
                // the document, the editor and its writes follow the file at once, so a save
                // that comes before the answer goes to the new name (FILES-13).
                if let FileOp::Move { old, target, .. } = &op {
                    self.files.moved(old, target);
                    self.writer.moved(old, target);
                    self.writes.renamed(old, target);
                }
                self.out.push(Cmd::File(op));
                // A load of the notes that runs now has the file under its old name (TICKET-1).
                if matches!(self.out.last(), Some(Cmd::File(FileOp::Move { .. }))) {
                    self.files.reload();
                }
            }
            Some(Effect::MadeFolder(path)) => {
                self.scan_tree();
                let rel = path.strip_prefix(&self.cfg.root).unwrap_or(&path).to_path_buf();
                self.files.reveal(&rel);
                self.flash(format!("made {}/ · the text view shows it", rel.display()));
            }
        }
    }

    /// The keys while a question about a file is open.
    pub(crate) fn key_file_prompt(&mut self, k: KeyEvent) {
        // The name or the folder takes the keys of `[textbox]`; the files do the typing (TEXT-1).
        if self.field_action(&k, |a| a.files.prompt_field()).is_some() {
            return;
        }
        let act = self.keys.local(crate::keys::Pane::Question, &k);
        let done = self.files.key_prompt(k, act, &self.cfg.root);
        self.apply(done);
    }

    /// The best folder for the last part of a typed path: `docs/zen` → `docs/zendo/`.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        self.files.complete_folder(text)
    }

    /// The thread, the session and the history of a deleted file go with it: its name is free
    /// for a new note (NOTE-35).
    fn file_deleted(&mut self, key: String) {
        self.state.forget_note(&key);
        self.state.files.remove(&key);
        self.state.recent.retain(|opened| opened.path != key);
        if self.logs.remove(&key) {
            self.out.push(Cmd::Write { file: Own::Logs, text: self.logs.text() });
        }
        self.save_state();
        self.threads.remove(&key);
        self.scan_tree();
        self.flash(format!("deleted {key}"));
    }

    /// A new file opens to write.
    fn file_made(&mut self, path: PathBuf) {
        self.scan_tree();
        let rel = path.strip_prefix(&self.cfg.root).unwrap_or(&path).to_path_buf();
        self.files.reveal(&rel);
        self.open_file(path);
        self.focus = Focus::Note;
        self.start_write(false);
    }

    /// A renamed or moved file shows in the tree and the notes list under its new name.
    fn file_moved(&mut self, old: &Path, target: &Path, done: &str) {
        self.keys_moved(old, target);
        self.scan_tree();
        // Show the file under its new name, also when a name filter found it.
        self.files.close_filter();
        let new_rel = target.strip_prefix(&self.cfg.root).unwrap_or(target).to_path_buf();
        self.files.reveal(&new_rel);
        self.flash(format!("{done} to {}", self.rel(target)));
    }

    /// The session, the place in the recent files, the last document of the agent sessions and the
    /// thread of a file follow its new path.
    fn keys_moved(&mut self, old: &Path, target: &Path) {
        let (ok, nk) = (self.rel(old), self.rel(target));
        if self.state.move_note(&ok, &nk) {
            self.save_state();
        }
        self.rename_session_docs(old, target);
        self.rename_recent(&ok, &nk);
        self.work.visit_moved(old, target);
        // The undo history and the facts of the file follow it: the old name is free.
        if let Some(facts) = self.state.files.remove(&ok) {
            self.state.files.insert(nk.clone(), facts);
            self.save_state();
        }
        if self.logs.rename(&ok, &nk) {
            self.out.push(Cmd::Write { file: Own::Logs, text: self.logs.text() });
        }
        self.threads.rename(&ok, nk);
    }

    /// The runtime gave a new note the file `at`: a file with the name `asked` was there, of a
    /// worktree or of another program. The document, its writes that wait, its undo history and
    /// its keys follow the file (NOTE-35).
    pub(crate) fn note_placed(&mut self, asked: &Path, at: &Path) {
        self.writes.renamed(asked, at);
        self.files.moved(asked, at);
        self.keys_moved(asked, at);
        self.writer.moved(asked, at);
        self.out.push(Cmd::NoteFollowed { asked: asked.to_path_buf() });
        self.flash(format!("saved as {}: a file with the first name is there", self.rel(at)));
    }

    /// Move a file, and its thread and session with it. The model has the new path at once; the
    /// runtime moves the file after the writes of the old path that wait.
    pub(crate) fn move_file(&mut self, old: &Path, target: &Path) {
        self.files.moved(old, target);
        self.keys_moved(old, target);
        self.out.push(Cmd::File(FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }));
        // A load of the notes that runs now has the file under its old name: one more load,
        // after the move, makes its answer old (TICKET-1).
        self.files.reload();
    }

    /// The runtime did a file operation, or refused it.
    pub(crate) fn file_done(&mut self, op: FileOp, result: Result<Option<String>, Refusal>) {
        match (op, result) {
            (FileOp::Delete { path }, Ok(_)) => {
                let key = self.files.deleted(&path);
                self.file_deleted(key);
            }
            (FileOp::Move { old, target, done: Some(done) }, Ok(_)) => {
                self.files.moved(&old, &target);
                self.file_moved(&old, &target, done);
            }
            (FileOp::Move { done: None, .. }, Ok(_)) => {}
            (FileOp::Make { path, .. }, Ok(body)) => {
                self.files.made(&path, &body.unwrap_or_default(), self.now.local);
                self.file_made(path);
            }
            (FileOp::MakeFolder { path }, Ok(_)) => {
                self.files.folder_made();
                self.apply(Some(Effect::MadeFolder(path)));
            }
            (op, Err(refusal)) => self.file_refused(op, refusal),
        }
    }

    /// A file operation that the runtime did not do shows why (FAIL-1). A move that the model
    /// made by itself goes back to the old path.
    fn file_refused(&mut self, op: FileOp, refusal: Refusal) {
        let why = match refusal {
            Refusal::Exists => return self.undo_move(&op, "a file with that name exists".to_string()),
            Refusal::Failed(error) => error,
        };
        let text = match &op {
            FileOp::Delete { .. } => format!("delete failed: {why}"),
            FileOp::Move { done, .. } => format!("{} failed: {why}", done.unwrap_or("rename")),
            FileOp::Make { .. } => format!("could not make the file: {why}"),
            FileOp::MakeFolder { .. } => format!("could not make the folder: {why}"),
        };
        self.undo_move(&op, text);
    }

    fn undo_move(&mut self, op: &FileOp, text: String) {
        match op {
            FileOp::Move { old, target, done: None } => {
                self.files.moved(target, old);
                self.keys_moved(target, old);
                self.writer.moved(target, old);
            }
            // The document, the editor and its writes followed the file when the move was asked
            // for.
            FileOp::Move { old, target, done: Some(_) } => {
                self.files.moved(target, old);
                self.writer.moved(target, old);
                self.writes.renamed(target, old);
            }
            _ => {}
        }
        self.flash(text);
    }
}

#[cfg(test)]
#[path = "files_apply_tests.rs"]
mod tests;
