//! Files: open, reload, write mode, save, and changes on disk.
use super::*;
use super::docs_calls::{files, look_number, writes};

impl App {
    /// Read the documents again: also after the agent may have written a note. The file of the
    /// last save is no change: the editor keeps the empty lines at the end and the cursor (NOTE-3).
    pub fn reload(&mut self) {
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Reload));
    }

    /// The documents came from the disk. In write mode the editor takes a change of its file
    /// from outside as one external operation of the loglet, merged with the text that is not
    /// saved yet (UNDO-6, UNDO-13); a file whose write waits has no news here. What waited for
    /// the text of the open document goes on.
    pub(crate) fn notes_loaded(&mut self, ticket: Ticket, notes: Vec<Note>, gone: &[PathBuf]) {
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Loaded { ticket, notes, gone: gone.to_vec() }));
    }

    /// Put the reader where `place` says, now or when the text of the open document comes: a
    /// file from outside the notes is read first (DOC-9).
    pub(crate) fn when_open(&mut self, place: Place) {
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::WhenOpen(place)));
        self.place_when_open();
    }

    pub(super) fn place_when_open(&mut self) {
        // The place is in the open document: it waits while the float has the view.
        if self.note().is_none() || self.docs.writer.float().is_some() {
            return;
        }
        let place = files(self, crate::app::FilesMsg::TakePlace).into_iter().find_map(|e| if let Effect::Place(p) = e { Some(p) } else { None });
        match place {
            None => {}
            Some(Place::Row(row)) => self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::Jump(row))),
            Some(Place::Line(line)) => {
                let rows = crate::ui::source_rows(self, self.column_width() as usize);
                self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::Jump(rows.get(line).copied().unwrap_or(0))));
            }
            Some(Place::At { scroll, row, col }) => self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::SetPlace { scroll, row, col })),
        }
    }

    pub fn start_write(&mut self, new: bool) {
        self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
        if new {
            self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::StartNew));
        } else if let Some(n) = self.note() {
            let body = n.body.clone();
            let path = n.path.clone();
            self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::StartOn { text: body.trim_end_matches('\n').to_string(), path }));
            self.resume_log();
            self.cursor_to_editor();
            self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::KeepScreenRow));
        } else {
            return self.start_write(true);
        }
        self.docs.writer.not_saved();
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Write)));
        self.focus = Focus::Note;
    }

    /// Save the editor. The runtime does not write over a change of the file from outside: it
    /// answers with that change, and `note_outside` merges it (UNDO-6, WRITE-10).
    pub fn save(&mut self) {
        self.write_note();
    }

    /// Write the text of the editor to its file. A new note gets its file name from the title.
    pub(crate) fn write_note(&mut self) {
        let text = self.docs.writer.editor().text();
        let body = format!("{}\n", text.trim_end());
        let empty = text.trim().is_empty() || text.trim() == "#";
        let new = self.docs.writer.path().is_none();
        let path = match self.docs.writer.path() {
            Some(p) => p.clone(),
            None if empty => return,
            None => {
                // Without a title: the first line of the body (FLOAT-17).
                let first = crate::core::titles::body_of(&text).lines().next().unwrap_or("note").to_string();
                let title = notes::title_of(&body).unwrap_or(first);
                self.new_note_path(&title)
            }
        };
        // The model takes the text as saved now: the loglet of the document has it as the text
        // on disk (UNDO-16), and a write that fails comes back as a message.
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Flush(text.trim_end().to_string())));
        self.keep_log(&path);
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Saved { path: path.clone(), at: self.now.local }));
        self.write_doc(path.clone(), body.clone());
        // A new note does not take a file that is there (NOTE-35).
        if let Some(Cmd::WriteNote { new: fresh, .. }) = self.out.last_mut() {
            *fresh = new;
        }
        // The document of the editor is the open one; the note of a float is not, and the open
        // document of the screen behind stays.
        if self.docs.writer.float().is_none() {
            self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Saved { path, body: body.clone(), at: self.now.local }));
        }
        self.mark_edited();
    }

    /// Ask for the write of `body` to the document `path`. The list of the documents has the
    /// text at once; the command holds what the file had before (WRITE-13).
    pub(crate) fn write_doc(&mut self, path: PathBuf, body: String) {
        let known = self.docs.files.text_of(&path);
        let ask = crate::app::WritesMsg::Ask { path: path.clone(), text: body.trim_end_matches('\n').to_string(), known };
        let base = writes(self, ask).into_iter().find_map(|o| if let crate::app::WritesOut::Base(b) = o { Some(b) } else { None }).flatten();
        files(self, crate::app::FilesMsg::HasText { path: path.clone(), body: body.clone(), at: self.now.local });
        self.out.push(Cmd::WriteNote { path, body, base, new: false });
    }

    /// A job of zendo gave the document `path` the text `body`: the model has it at once, and
    /// an editor that holds the document takes it as a change from outside (SPEC-7, UNDO-13).
    pub(crate) fn change_doc(&mut self, path: PathBuf, body: String) {
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::External { path: path.clone(), text: body.trim_end_matches('\n').to_string() }));
        self.write_doc(path, body);
    }

    /// The runtime wrote the document, or could not.
    pub(crate) fn note_written(&mut self, path: PathBuf, result: Result<String, String>) {
        match result {
            Ok(disk) => {
                self.agent_msg(crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
                let steps = writes(self, crate::app::WritesMsg::Written { path, disk });
                for out in steps {
                    if let crate::app::WritesOut::Go(steps) = out {
                        steps.into_iter().for_each(|step| self.after_write(step));
                    }
                }
            }
            Err(error) => {
                writes(self, crate::app::WritesMsg::Failed(path.clone()));
                self.flash(format!("not saved: {error}"));
                // WRITE-3: the text stays in the editor, marked as not saved.
                self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::NotWritten(path)));
            }
        }
    }

    /// The file changed outside zendo since the model knew it: the change is merged into the
    /// last text that the model asked to write, and that text is written over the file as it is
    /// now. In write mode the editor takes the change as one external operation of its loglet,
    /// with the text that is not saved yet moved over it (UNDO-6, UNDO-13, WRITE-12).
    pub(crate) fn note_outside(&mut self, path: PathBuf, disk: String) {
        let outs = writes(self, crate::app::WritesMsg::Outside { path: path.clone(), disk: disk.clone() });
        let Some(merged) = outs.into_iter().find_map(|o| if let crate::app::WritesOut::Merged(m) = o { Some(m) } else { None }) else { return };
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::External { path: path.clone(), text: merged.clone() }));
        let body = format!("{merged}\n");
        files(self, crate::app::FilesMsg::HasText { path: path.clone(), body: body.clone(), at: self.now.local });
        self.out.push(Cmd::WriteNote { path, body, base: Some(disk), new: false });
    }

    pub fn finish_write(&mut self) {
        self.save();
        crate::agent::work::ask_for_meta(self);
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        // The read cursor on the char of the write cursor, at the same height on the screen.
        self.cursor_to_read();
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::KeepScreenRow));
    }

    /// Ask for a look at the disk now: an event of the user needs the facts of this moment. The
    /// changes made outside zendo (Claude Code, git pull, another editor) come by themselves: the
    /// disk is a subscription (`App::subscriptions`).
    pub(crate) fn look_now(&mut self) {
        let number = look_number(self);
        // The look asks about each path that the screen names now.
        let named = self.named_paths();
        files(self, crate::app::FilesMsg::Watch(named));
        let look = crate::docs::disk::Look { number, ..self.look(self.branch_paths()) };
        self.out.push(Cmd::LookAtDisk(look));
    }

    pub(crate) fn look(&self, branches: Vec<PathBuf>) -> crate::docs::disk::Look {
        let (notes, open) = self.docs.files.look_at();
        crate::docs::disk::Look { root: self.cfg.root.clone(), notes, open, branches, sessions: SESSIONS, exist: self.named_paths(), number: self.docs.files.last_look() }
    }

    /// A path came on the screen that no look has told about, or whose branch none has told:
    /// ask for it. The look has a number of its own, which the source of the disk takes too: the
    /// next look of the source is new to it, so a change after this look still comes (SUB-3).
    pub(crate) fn look_for_new_paths(&mut self) {
        let unknown = self.docs.files.unknown_branches(self.branch_paths());
        let named = self.named_paths();
        let new = files(self, crate::app::FilesMsg::Watch(named)).iter().any(|e| matches!(e, Effect::Watched));
        if new || !unknown.is_empty() {
            let number = look_number(self);
            let look = crate::docs::disk::Look { number, ..self.look(unknown) };
            self.out.push(Cmd::LookAtDisk(look));
        }
    }

    /// What a look at the disk found, and what follows from a change.
    pub(crate) fn disk_seen(&mut self, seen: crate::docs::disk::Seen) {
        let session = self.state.session;
        let seen = files(self, crate::app::FilesMsg::Seen { seen: Box::new(seen), session }).into_iter().find_map(|e| if let Effect::Seen(c) = e { Some(c) } else { None });
        let mut changed = seen.unwrap_or_default();
        // The facts of this look can name paths that no look was asked about, such as the last
        // document of the session in a worktree that the model did not know: the screen follows
        // the session at the answer of one more look, which asks about them (FILES-51).
        // The same holds when the worktree of the session came with this look (FILES-38).
        let watched = |app: &mut App| {
            let named = app.named_paths();
            files(app, crate::app::FilesMsg::Watch(named)).iter().any(|e| matches!(e, Effect::Watched))
        };
        if (changed.follow || changed.worktree) && watched(self) {
            changed.follow = false;
            super::tree::tree(self, crate::app::TreeMsg::FollowAtLook);
            self.look_now();
            if std::mem::take(&mut changed.worktree) && self.state.tree {
                self.scan_tree();
            }
        }
        // The file of the delta pane in git HEAD can be different now.
        if changed.git || changed.notes {
            self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::HeadAgain));
            self.agent_msg(crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
        }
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
        if changed.follow {
            self.start_has_disk();
        }
        if changed.absent && self.overlays.has(Overlay::Find) {
            // A recent file that is gone does not show (FIND-7).
            self.docs_msg(crate::core::docs::Msg::Find(crate::app::FindMsg::Run));
        }
        if changed.structure {
            self.load_structure();
        }
        if changed.notes {
            self.reload();
            self.mark_tree();
        }
    }

    /// `project-structure.toml` as the runtime read it: the tree view follows it, and the next
    /// tick fills the tree again.
    pub(crate) fn structure_loaded(&mut self, now: crate::docs::disk::StructureNow) {
        let (saved, all) = (self.state.tree_view.clone(), self.state.tree_all);
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Structure { now: Box::new(now), saved, all }));
        super::tree::tree(self, crate::app::TreeMsg::ScanAgain);
    }

    /// The steps that follow the state and the time, after a message (`App::after`).
    pub(crate) fn settle(&mut self) {
        self.tips_msg(crate::core::tips::Msg::MusicWaits(super::tips::music_waits(self)));
        self.peek_tick();
        if self.state.tree && self.docs.files.tree_stale() {
            self.scan_tree();
            self.mark_tree();
        }
        self.sync_visit();
        self.track_recent();
        self.worktree_recap_tick();
        self.api_tick();
        crate::agent::work::recap_tick(self);
        self.board_tick();
        self.agent_msg(crate::core::agent::Msg::Hold(crate::core::hold::Msg::Tick(self.now.instant)));
        self.attention_tick();
        self.doc_msg(false);
        self.settle_times();
    }

    /// Leave, build the newest zendo, and start again (see main.rs).
    /// Open any file of the repo, in the version of the active agent session (FILES-42).
    pub fn open_file(&mut self, path: PathBuf) {
        if self.docs.writer.mode() == Mode::Write {
            self.save();
            self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        }
        let path = self.session_path(&path);
        self.docs_msg(crate::core::docs::Msg::Files(crate::app::FilesMsg::Open(path)));
        // FILES-58: the tree shows the file, also when it was open before.
        self.follow_open_file();
        self.docs_msg(crate::core::docs::Msg::Reader(crate::core::reader::Msg::ToTop));
        self.docs_msg(crate::core::docs::Msg::Work(crate::app::WorkMsg::Top));
        self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
        // A file that opens closes the theme picker; the theme that shows stays, not saved.
        self.picker_msg(crate::core::picker::Msg::Close);
    }
}
