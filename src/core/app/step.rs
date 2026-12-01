//! One step of the core (chapter 2 of the zendo book): a message changes the state, and the
//! commands that the state asks for go back to the runtime (MSG-2, COMMAND-6). The messages are
//! in three groups: the input and the clock, the answers of the disk, the answers of the
//! services.
use super::*;

impl App {
    /// The only way into the state: the message changes it, and the commands that it asks for go
    /// back to the runtime (MSG-2, COMMAND-6).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Cmd> {
        self.now = at;
        self.files.today = at.today();
        // A key that comes while the model waits for the clipboard plays after the paste.
        let Some(msg) = self.held.back(msg, at) else { return self.take_out() };
        // The stack follows the overlays that a step without a message opened or closed.
        let open = overlays::open_now(self);
        self.overlays.follow(&open);
        self.side.update(crate::core::side::Msg::Follow(overlays::sides_now(self)));
        let (timer, drawn) = (matches!(msg, Msg::Tick), matches!(msg, Msg::Drawn));
        // The events of the agent come in bursts. One that changes no geometry needs no
        // correction: the transcript keeps its view by itself (PANES-58). The input of the user
        // gets a model that is corrected for all of them.
        if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_)) && std::mem::take(&mut self.unfit) {
            self.fit();
        }
        let before = matches!(msg, Msg::Agent(_)).then(|| crate::ui::layout(self));
        // Each group takes its messages and gives the others back.
        let rest = self.on_input(msg).and_then(|msg| self.on_disk(msg)).and_then(|msg| self.on_service(msg));
        debug_assert!(rest.is_none(), "a message without a handler: {rest:?}");
        // An overlay that the message opened goes on top; one that it closed leaves (OVERLAY-3).
        let open = overlays::open_now(self);
        self.overlays.follow(&open);
        self.side.update(crate::core::side::Msg::Follow(overlays::sides_now(self)));
        // The end of a draw changes no state that the steps after a message follow.
        if !drawn {
            self.after(timer);
            // The model is correct for its screen before the draw (LAYOUT-3).
            self.unfit = before.is_some_and(|before| before == crate::ui::layout(self));
            if !self.unfit {
                self.fit();
            }
        }
        self.take_out()
    }

    /// The input of the user, the clock, and the events of the agent.
    fn on_input(&mut self, msg: Msg) -> Option<Msg> {
        if matches!(msg, Msg::Key(_) | Msg::Paste(_) | Msg::Pointer(_) | Msg::Focus(_)) {
            self.input_read();
        }
        match msg {
            Msg::Drawn => self.drawn(),
            Msg::Key(key) => self.on_key(key),
            Msg::Paste(text) => self.on_paste(text),
            Msg::Pointer(pointed) => self.on_mouse(pointed),
            Msg::Focus(focused) => self.on_focus(focused),
            Msg::Resize { width, height } => (self.screen, self.sized) = (ratatui::layout::Size::new(width, height), true),
            Msg::Agent(event) => self.on_agent(event),
            // A timer message: `after` runs what the time changes.
            Msg::Tick => {}
            Msg::Pulse => self.edge_scroll(),
            Msg::Clipboard { into, image, text, files } => self.clipboard(into, image, text, files),
            Msg::ScreenText { text, chat } => self.selected(text, chat, false),
            Msg::Dropped { text, files } => {
                self.pasted_into_chat(&text, files);
                self.commit_edits();
                if self.held.answered() {
                    self.play_held();
                }
            }
            other => return Some(other),
        }
        None
    }

    /// The answers to the commands that read or write the disk and git.
    fn on_disk(&mut self, msg: Msg) -> Option<Msg> {
        match msg {
            Msg::Wrote { file, failure } => self.wrote(file, failure),
            Msg::NoteWritten { path, result } => self.note_written(path, result),
            Msg::NoteOutside { path, disk } => self.note_outside(path, disk),
            Msg::NotePlaced { asked, at } => self.note_placed(&asked, &at),
            Msg::NotesLoaded { ticket, notes, gone } => self.notes_loaded(ticket, notes, &gone),
            Msg::WasRead { why: Why::Peek(other, ticket), text } => self.peeked(other, ticket, text),
            Msg::WasRead { why: Why::DeltaHead(rel, ticket), text } => self.work.head_read(ticket, rel, text),
            Msg::WasRead { why: Why::Step { place, line }, text } => self.step_read(place, line, text.is_some()),
            Msg::WorktreeDiff { wt, diff } => self.worktree_diff(wt, diff),
            Msg::FilesListed { session, files } => self.files_listed(session, files),
            Msg::FoldersListed { parent, names } => self.files.folders_listed(parent, names),
            Msg::ChipOpened { session, ticket, label, opened } => self.chip_msg(session, crate::core::chip_window::Msg::Opened { ticket, label, opened }),
            Msg::RecapInput { auto, input } => self.recap_input(auto, input.map(|input| *input)),
            Msg::DiskSeen(seen) => self.disk_seen(*seen),
            Msg::StructureLoaded(now) => self.structure_loaded(*now),
            Msg::FilesMarked(changed) => self.files.mark_changed(changed),
            Msg::TreeScanned(answer) => {
                if self.files.tree_scanned(*answer, self.now.instant) {
                    self.mark_tree();
                }
            }
            Msg::FileDone { op, result } => self.file_done(op, result),
            Msg::ConfigSet { setting, failure } => self.config_set(setting, failure),
            Msg::KeysWritten { word, result } => self.keys_written(word, result),
            Msg::StateLoaded(saved) => self.state_loaded(saved),
            Msg::BoardStirred { alive } => self.board_msg(crate::core::board_link::Msg::Stirred(alive)),
            Msg::Board(news) => self.board_msg(crate::core::board_link::Msg::News(*news)),
            Msg::TipsLoaded(wanted) => self.tips_msg(crate::core::tips::Msg::Loaded(wanted)),
            Msg::FontsSeen { missing, works, current } => self.fonts_seen(&missing, works, current),
            Msg::FontSet { family, name, result } => self.font_set(family, &name, result),
            other => return Some(other),
        }
        None
    }

    /// What the services of the runtime tell: the find worker, the terminals, the light model,
    /// the scanner of the processes, the check for a newer zendo.
    fn on_service(&mut self, msg: Msg) -> Option<Msg> {
        match msg {
            Msg::Found(out) => self.found(out),
            Msg::FindMeta(metas) => self.find_meta_read(metas),
            Msg::FindPreview { ticket, note } => drop(self.files.find.preview.resolve(ticket, note.map(|note| *note))),
            // CMD-11: the message names no commit and no key; the top line has the button.
            Msg::UpdateFound(found) => self.version_msg(crate::core::version::Msg::Found(found)),
            Msg::SyncLabel(label) => self.files.set_sync(label),
            Msg::MusicOutput(open) => self.music_msg(crate::core::music::Msg::Output(open)),
            Msg::Procs { me, procs, exist } => self.on_procs(me, &procs, &exist),
            Msg::StopRefused { pgid, label } => {
                self.background_msg(crate::core::background::Msg::Refused { pgid, label });
            }
            Msg::Terms(news) => {
                self.cli.news(*news);
                self.cli_tick();
            }
            Msg::Screens(snaps) => self.cli.screens(snaps),
            Msg::TermFailed { n, error } => self.term_failed(n, &error),
            Msg::ApiFound { names, hints } => self.api_found(names, hints),
            Msg::ApiChecked(api) => self.link.set_api(api),
            Msg::ApiAnswer { question, result } => self.api_answer(question, result),
            other => return Some(other),
        }
        None
    }

    /// The commands that the state asked for since the last call, those of the files with them.
    pub fn take_out(&mut self) -> Vec<Cmd> {
        self.clip_out();
        self.look_for_new_paths();
        self.ask_folders();
        self.ask_delta_head();
        self.out.append(&mut self.files.asks);
        self.out.append(&mut self.link.take_out());
        self.out.append(&mut self.cli.take_out());
        self.out.extend(self.music.take_asks().into_iter().map(Cmd::Music));
        self.out.extend(self.board.take_command());
        std::mem::take(&mut self.out)
    }

    /// FAIL-1: a write of a file of zendo that fails shows once, until a write passes again.
    fn wrote(&mut self, file: Own, failure: Option<String>) {
        let failed = failure.is_some();
        let name = match file {
            Own::State => "the state of zendo",
            Own::Logs => "the undo history",
        };
        if let Some(error) = failure.filter(|_| !self.write_failed.contains(&file)) {
            self.flash(format!("{name} is not saved: {error}"));
        }
        self.write_failed.retain(|f| *f != file);
        if failed {
            self.write_failed.push(file);
        }
    }

    /// The status bar says what the button changed, and whether the config has it (CMD-19).
    fn config_set(&mut self, setting: Setting, failure: Option<String>) {
        let word = match &setting {
            Setting::Sound(on) => format!("sound {}", if *on { "on" } else { "off" }),
            Setting::Music { word, .. } => word.clone(),
            Setting::TipsOff => match failure {
                Some(error) => return self.flash(format!("tips: not saved: {error}")),
                None => return,
            },
        };
        match failure {
            None => self.flash(word),
            Some(error) => self.flash(format!("{word}; not saved: {error}")),
        }
    }
}
