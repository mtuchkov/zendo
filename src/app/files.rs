//! Files: open, reload, write mode, save, and changes on disk.
use super::*;

impl App {
    pub fn reload(&mut self) {
        self.files.reload();
    }

    /// The documents came from the disk. In write mode the editor takes a change of its file
    /// from outside as one external operation of the loglet, merged with the text that is not
    /// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
    /// the text of the open document goes on.
    pub(crate) fn notes_loaded(&mut self, ticket: Ticket, notes: Vec<Note>, gone: &[PathBuf]) {
        let writes = &self.writes;
        if !self.files.loaded(ticket, notes, gone, |path| writes.waits(path)) {
            return;
        }
        let open = self.writer.path().filter(|path| self.mode == Mode::Write && !self.writes.waits(path));
        if let Some(disk) = open.and_then(|path| self.files.text_of(path)) {
            self.writer.editor_mut().external(&disk);
        }
        self.place_when_open();
    }

    /// Put the reader where `place` says, now or when the text of the open document comes: a
    /// file from outside the notes is read first (DOC-9).
    pub(crate) fn when_open(&mut self, place: Place) {
        self.files.place = Some(place);
        self.place_when_open();
    }

    fn place_when_open(&mut self) {
        if self.note().is_none() {
            return;
        }
        match self.files.place.take() {
            None => {}
            Some(Place::Row(row)) => self.reader.jump(row),
            Some(Place::Line(line)) => {
                let rows = crate::ui::source_rows(self, self.column_width() as usize);
                self.reader.jump(rows.get(line).copied().unwrap_or(0));
            }
            Some(Place::At { scroll, row, col }) => self.reader.set_place(scroll, row, col),
        }
    }

    pub fn start_write(&mut self, new: bool) {
        self.threads.unpin();
        if new {
            self.writer.start_new();
        } else if let Some(n) = self.note() {
            let body = n.body.clone();
            let path = n.path.clone();
            self.writer.start_on(body.trim_end_matches('\n'), path);
            self.resume_log();
            self.cursor_to_editor();
            self.reader.keep_screen_row();
        } else {
            return self.start_write(true);
        }
        self.writer.not_saved();
        self.mode = Mode::Write;
        self.focus = Focus::Note;
    }

    /// Save the editor. The runtime does not write over a change of the file from outside: it
    /// answers with that change, and `note_outside` merges it (UNDO-6, WRITE-10).
    pub fn save(&mut self) {
        self.write_note();
    }

    /// Write the text of the editor to its file. A new note gets its file name from the title.
    pub(crate) fn write_note(&mut self) {
        let text = self.writer.editor_mut().text();
        let body = format!("{}\n", text.trim_end());
        let empty = text.trim().is_empty() || text.trim() == "#";
        let path = match self.writer.path() {
            Some(p) => p.clone(),
            None if empty => return,
            None => {
                // Without a title: the first line of the body (FLOAT-17).
                let first = crate::agent::work::body_of(&text).lines().next().unwrap_or("note").to_string();
                let title = notes::title_of(&body).unwrap_or(first);
                self.new_note_path(&title)
            }
        };
        // The model takes the text as saved now: the loglet of the document has it as the text
        // on disk (UNDO-16), and a write that fails comes back as a message.
        self.writer.editor_mut().flush(text.trim_end());
        self.keep_log(&path);
        self.writer.saved(path.clone(), self.now.local);
        self.write_doc(path.clone(), body.clone());
        // The document of the editor is the open one.
        self.files.saved(path, &body, self.now.local);
        self.mark_edited();
    }

    /// Ask for the write of `body` to the document `path`. The list of the documents has the
    /// text at once; the command holds what the file had before (WRITE-13).
    pub(crate) fn write_doc(&mut self, path: PathBuf, body: String) {
        let known = self.files.text_of(&path);
        let base = self.writes.ask(&path, body.trim_end_matches('\n'), known.as_deref());
        self.files.has_text(path.clone(), &body, self.now.local);
        self.out.push(Cmd::WriteNote { path, body, base });
    }

    /// A job of zendo gave the document `path` the text `body`: the model has it at once, and
    /// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
    pub(crate) fn change_doc(&mut self, path: PathBuf, body: String) {
        if self.mode == Mode::Write && self.writer.path() == Some(&path) {
            self.writer.editor_mut().external(body.trim_end_matches('\n'));
        }
        self.write_doc(path, body);
    }

    /// The runtime wrote the document, or could not.
    pub(crate) fn note_written(&mut self, path: PathBuf, result: Result<String, String>) {
        match result {
            Ok(disk) => self.writes.written(&path, &disk).into_iter().for_each(|step| self.after_write(step)),
            Err(error) => {
                self.writes.failed(&path);
                self.flash(format!("not saved: {error}"));
                // WRITE-3: the text stays in the editor, marked as not saved.
                if self.writer.path() == Some(&path) {
                    self.writer.editor_mut().dirty = true;
                }
            }
        }
    }

    /// The file changed outside zendo since the model knew it: the change is merged into the
    /// last text that the model asked to write, and that text is written over the file as it is
    /// now. In write mode the editor takes the change as one external operation of its loglet,
    /// with the text that is not saved yet moved over it (UNDO-6, UNDO-13, WRITE-12).
    pub(crate) fn note_outside(&mut self, path: PathBuf, disk: String) {
        let Some(merged) = self.writes.outside(&path, &disk) else { return };
        if self.mode == Mode::Write && self.writer.path() == Some(&path) {
            self.writer.editor_mut().external(&merged);
        }
        let body = format!("{merged}\n");
        self.files.has_text(path.clone(), &body, self.now.local);
        self.out.push(Cmd::WriteNote { path, body, base: Some(disk) });
    }

    pub fn finish_write(&mut self) {
        self.save();
        self.ask_for_meta();
        self.mode = Mode::Read;
        // The read cursor on the char of the write cursor, at the same height on the screen.
        self.cursor_to_read();
        self.reader.keep_screen_row();
    }

    /// At most once a second: ask for a look at the disk, to pick up changes made outside
    /// zendo: Claude Code, git pull, another editor.
    pub(crate) fn check_disk(&mut self) {
        if self.files.look_due(self.now.instant) {
            self.look_now();
        }
    }

    /// Ask for a look at the disk now.
    pub(crate) fn look_now(&mut self) {
        let look = self.look(self.branch_paths());
        self.out.push(Cmd::LookAtDisk(look));
    }

    pub(crate) fn look(&self, branches: Vec<PathBuf>) -> crate::docs::disk::Look {
        let (notes, open) = self.files.look_at();
        crate::docs::disk::Look { root: self.cfg.root.clone(), notes, open, branches, sessions: SESSIONS, exist: self.named_paths() }
    }

    /// A path came on the screen that no look has told about, or whose branch none has told:
    /// ask for it.
    pub(crate) fn look_for_new_paths(&mut self) {
        let unknown = self.files.unknown_branches(self.branch_paths());
        let new = self.files.watch(&self.named_paths());
        if new || !unknown.is_empty() {
            let look = self.look(unknown);
            self.out.push(Cmd::LookAtDisk(look));
        }
    }

    /// What a look at the disk found, and what follows from a change.
    pub(crate) fn disk_seen(&mut self, seen: crate::docs::disk::Seen) {
        let changed = self.files.seen(seen, self.state.session);
        self.work.head_again();
        if changed.worktree || changed.follow {
            // The checkout of the active agent session came or went, or the session is a
            // different one: its version of the open document shows, and the tree lists the
            // checkout and shows the open document (FILES-38, FILES-32, FILES-58).
            self.follow_session();
            if changed.worktree && self.state.tree {
                self.scan_tree();
            }
            self.follow_open_file();
        }
        if changed.absent && self.mode == Mode::Find {
            // A recent file that is gone does not show (FIND-7).
            self.run_find();
        }
        if changed.structure {
            self.load_structure();
        }
        if changed.notes {
            self.reload_after_agent();
            self.mark_tree();
        }
    }

    /// `project-structure.toml` as the runtime read it: the tree view follows it, and the next
    /// tick fills the tree again.
    pub(crate) fn structure_loaded(&mut self, now: crate::docs::disk::StructureNow) {
        let said = self.files.structure_loaded(now, &self.state.tree_view, self.state.tree_all);
        self.apply(said);
        self.files.scan_again();
    }

    pub(crate) fn tick(&mut self) {
        self.poll_find();
        self.music_tick();
        self.tips_tick();
        self.hints_tick();
        self.peek_tick();
        // CMD-11: the message names no commit and no key; the top line has the button.
        if self.update.poll().is_some() {
            self.flash("a new version of zendo is available".to_string());
        }
        self.telemetry.tick(self.now.instant);
        self.background_tick();
        self.check_disk();
        if self.state.tree && self.files.tree_stale(self.now.instant) {
            self.scan_tree();
            self.mark_tree();
        }
        self.sync_visit();
        self.track_recent();
        self.worktree_recap_tick();
        self.api_tick();
        self.recap_tick();
        self.cli_tick();
        self.board_tick();
        self.hold_tick();
        self.attention_tick();
        self.doc_tick();
        if self.chat.due(self.now.instant) {
            self.save_drafts();
        }
        if self.mode == Mode::Write && self.writer.editor().dirty && self.writer.idle(self.now.instant) > Duration::from_millis(1500) {
            self.save();
        }
        if self.flash.as_ref().is_some_and(|(_, t)| self.now.since(*t) > Duration::from_secs(4)) {
            // The next message that waits, if there is one (ENV-7).
            self.flash = self.said_later.pop_front().map(|m| (m, self.now.instant));
        }
    }

    /// Leave, build the newest zendo, and start again (see main.rs).
    pub fn upgrade(&mut self) {
        if self.mode == Mode::Write {
            self.save();
        }
        self.update.upgrade();
        self.quit = true;
    }

    /// Open any file of the repo, in the version of the active agent session (FILES-42).
    pub fn open_file(&mut self, path: PathBuf) {
        if self.mode == Mode::Write {
            self.save();
            self.mode = Mode::Read;
        }
        let path = self.session_path(&path);
        self.files.open(path);
        // FILES-58: the tree shows the file, also when it was open before.
        self.follow_open_file();
        self.reader.to_top();
        self.work.delta_top();
        self.threads.unpin();
        if !matches!(self.mode, Mode::Read | Mode::Write) {
            self.mode = Mode::Read;
        }
    }
}
