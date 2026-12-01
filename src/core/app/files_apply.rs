//! The app side of the file actions: what an `Effect` of the files changes in the chat, the
//! sessions, the tree and the focus (ADR 0008).
use super::*;

impl App {
    /// A message of the docs group: the root does what the group cannot do alone (COMP-3).
    pub fn docs_msg(&mut self, msg: crate::core::docs::Msg) {
        for out in self.docs.update(msg) {
            match out {
                crate::core::docs::Out::Files(effect) => files_said(self, effect),
                crate::core::docs::Out::Editor(crate::core::editor::Out::Copy(text)) => self.pointer.copy(text),
                // The keys of write mode see the edits themselves (`write.rs`).
                crate::core::docs::Out::Editor(_) => {}
                // A move by words counts as work where the read keys move (`read.rs`).
                crate::core::docs::Out::Reader(_) => {}
                crate::core::docs::Out::Find(out) => super::find::find_said(self, out),
                crate::core::docs::Out::Tree(out) => super::tree::tree_said(self, &out),
                crate::core::docs::Out::Work(out) => crate::agent::work::work_said(self, out),
                crate::core::docs::Out::Logs => self.out.push(Cmd::Write { file: Own::Logs, text: self.docs.logs.text() }),
                // The callers of the writes and of the fields read them (`writes`, `field_key`).
                crate::core::docs::Out::Writes(_) | crate::core::docs::Out::Typed(_) => {}
            }
        }
    }

    /// The keys while a question about a file is open.
    pub(crate) fn key_file_prompt(&mut self, k: KeyEvent) {
        // The name or the folder takes the keys of `[textbox]`; the files do the typing (TEXT-1).
        if self.field_action(&k, crate::core::docs::FieldAt::Prompt).is_some() {
            return;
        }
        let act = self.keys.get::<crate::keys::QuestionAct>(&k);
        let root = self.cfg.root.clone();
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Prompt { key: k, act, root }));
    }

    /// The best folder for the last part of a typed path: `docs/zen` → `docs/zendo/`.
    pub fn complete_folder(&self, text: &str) -> Option<String> {
        self.docs.files.complete_folder(text)
    }

    /// The runtime gave a new note the file `at`: a file with the name `asked` was there, of a
    /// worktree or of another program. The document, its writes that wait, its undo history and
    /// its keys follow the file (NOTE-35).
    pub(crate) fn note_placed(&mut self, asked: &Path, at: &Path) {
        self.docs_msg(crate::core::docs::Msg::Writes(crate::app::WritesMsg::Renamed { old: asked.to_path_buf(), new: at.to_path_buf() }));
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Moved { old: asked.to_path_buf(), new: at.to_path_buf() }));
        keys_moved(self, asked, at);
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf() }));
        self.agent_msg(crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: asked.to_path_buf(), new: at.to_path_buf() }));
        self.out.push(Cmd::NoteFollowed { asked: asked.to_path_buf() });
        self.flash(format!("saved as {}: a file with the first name is there", self.rel(at)));
    }

    /// Move a file, and its thread and session with it. The model has the new path at once; the
    /// runtime moves the file after the writes of the old path that wait.
    pub(crate) fn move_file(&mut self, old: &Path, target: &Path) {
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Moved { old: old.to_path_buf(), new: target.to_path_buf() }));
        keys_moved(self, old, target);
        self.out.push(Cmd::File(FileOp::Move { old: old.to_path_buf(), target: target.to_path_buf(), done: None }));
        // A load of the notes that runs now has the file under its old name: one more load,
        // after the move, makes its answer old (TICKET-1).
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Reload));
    }

    /// The runtime did a file operation, or refused it.
    pub(crate) fn file_done(&mut self, op: FileOp, result: Result<Option<String>, Refusal>) {
        let at = self.now.local;
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Done { op, result, at }));
    }
}

/// The documents of the newest load came. Each editor that writes a document takes its change:
/// the float, and the note pane behind it (WRITE-12). What waited for the text of the open
/// document goes on.
fn notes_came(app: &mut App) {
    let changes: Vec<(PathBuf, String)> = app.docs.writer.written_docs().into_iter().filter(|path| !app.docs.writes.waits(path)).filter_map(|path| app.docs.files.text_of(&path).map(|disk| (path, disk))).collect();
    for (path, text) in changes {
        app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::External { path, text }));
    }
    app.place_when_open();
    app.start_has_notes();
}

/// The thread, the session and the history of a deleted file go with it: its name is free
/// for a new note (NOTE-35).
fn file_deleted(app: &mut App, key: String) {
    app.state.forget_note(&key);
    app.state.files.remove(&key);
    app.state.recent.retain(|opened| opened.path != key);
    app.docs_msg(crate::core::docs::Msg::Logs(crate::app::LogsMsg::Remove(key.clone())));
    app.save_state();
    app.agent_msg(crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Remove(key.clone())));
    app.scan_tree();
    app.flash(format!("deleted {key}"));
}

/// A new file opens to write.
fn file_made(app: &mut App, path: PathBuf) {
    app.scan_tree();
    let rel = path.strip_prefix(&app.cfg.root).unwrap_or(&path).to_path_buf();
    super::tree::tree(app, crate::app::TreeMsg::Reveal(rel.clone()));
    app.open_file(path);
    app.focus = Focus::Note;
    app.start_write(false);
}

/// A renamed or moved file shows in the tree and the notes list under its new name.
fn file_moved(app: &mut App, old: &Path, target: &Path, done: &str) {
    keys_moved(app, old, target);
    // An editor that holds the document follows the file: its next save goes there. A save
    // that the model asked for before this answer the runtime gave to the file under its
    // new name already (FILES-13).
    app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf() }));
    app.agent_msg(crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: old.to_path_buf(), new: target.to_path_buf() }));
    app.docs_msg(crate::core::docs::Msg::Writes(crate::app::WritesMsg::Renamed { old: old.to_path_buf(), new: target.to_path_buf() }));
    app.out.push(Cmd::NoteFollowed { asked: old.to_path_buf() });
    app.scan_tree();
    // Show the file under its new name, also when a name filter found it.
    app.docs.files.close_filter();
    let new_rel = target.strip_prefix(&app.cfg.root).unwrap_or(target).to_path_buf();
    super::tree::tree(app, crate::app::TreeMsg::Reveal(new_rel.clone()));
    app.flash(format!("{done} to {}", app.rel(target)));
}

/// The session, the place in the recent files, the last document of the agent sessions and the
/// thread of a file follow its new path.
fn keys_moved(app: &mut App, old: &Path, target: &Path) {
    let (ok, nk) = (app.rel(old), app.rel(target));
    if app.state.move_note(&ok, &nk) {
        app.save_state();
    }
    app.rename_session_docs(old, target);
    app.rename_recent(&ok, &nk);
    app.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::VisitMoved { old: old.to_path_buf(), new: target.to_path_buf() }));
    // The undo history and the facts of the file follow it: the old name is free.
    if let Some(facts) = app.state.files.remove(&ok) {
        app.state.files.insert(nk.clone(), facts);
        app.save_state();
    }
    app.docs_msg(crate::core::docs::Msg::Logs(crate::app::LogsMsg::Rename { old: ok.clone(), new: nk.clone() }));
    app.agent_msg(crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Rename { old: ok, new: nk }));
}

/// A file operation that the runtime did not do shows why (FAIL-1). A move that the model
/// made by itself goes back to the old path.
fn file_refused(app: &mut App, op: FileOp, refusal: Refusal) {
    let why = match refusal {
        Refusal::Exists => return undo_move(app, &op, "a file with that name exists".to_string()),
        Refusal::Failed(error) => error,
    };
    let text = match &op {
        FileOp::Delete { .. } => format!("delete failed: {why}"),
        FileOp::Move { done, .. } => format!("{} failed: {why}", done.unwrap_or("rename")),
        FileOp::Make { .. } => format!("could not make the file: {why}"),
        FileOp::MakeFolder { .. } => format!("could not make the folder: {why}"),
    };
    undo_move(app, &op, text);
}

fn undo_move(app: &mut App, op: &FileOp, text: String) {
    if let FileOp::Move { old, target, done: None } = op {
        app.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Moved { old: target.to_path_buf(), new: old.to_path_buf() }));
        keys_moved(app, target, old);
        app.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Moved { old: target.to_path_buf(), new: old.to_path_buf() }));
        app.agent_msg(crate::core::agent::Msg::Titles(crate::core::titles::Msg::Moved { old: target.clone(), new: old.clone() }));
    }
    app.flash(text);
}

/// What the library asks the root for (ADR 0008): a flash, a file op, and what a file that went,
/// moved or came changes in the chat, the sessions, the tree and the focus.
fn files_said(app: &mut App, effect: Effect) {
    match effect {
        Effect::Flash(text) => app.flash(text),
        Effect::Deleted(key) => file_deleted(app, key),
        Effect::Moved { old, target, done } => file_moved(app, &old, &target, done),
        Effect::MadeFile(path) => file_made(app, path),
        Effect::Do(op) => app.out.push(Cmd::File(op)),
        // The model follows the file since it asked for the move (`move_file`).
        Effect::Followed(asked) => app.out.push(Cmd::NoteFollowed { asked }),
        Effect::Refused { op, refusal } => file_refused(app, op, refusal),
        Effect::Loaded => notes_came(app),
        // The callers of the looks and of the place read them (`files::files`).
        Effect::Look(_) | Effect::Watched | Effect::Seen(_) | Effect::Place(_) => {}
        Effect::MadeFolder(path) => {
            app.scan_tree();
            let rel = path.strip_prefix(&app.cfg.root).unwrap_or(&path).to_path_buf();
            super::tree::tree(app, crate::app::TreeMsg::Reveal(rel.clone()));
            app.flash(format!("made {}/ · the text view shows it", rel.display()));
        }
    }
}

#[cfg(test)]
#[path = "files_apply_tests.rs"]
mod tests;
