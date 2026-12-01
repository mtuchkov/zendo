//! The chat: the agent, threads, questions, answers to proposals, attachments.
use super::*;

impl App {
    pub fn ensure_agent(&mut self) {
        if self.link.running() || self.cfg.offline {
            return;
        }
        let log = state::dir(&self.cfg.root).join("agent.log");
        self.link.start(self.cfg.agent.clone(), self.cfg.agent_env.vars.clone(), self.cfg.root.clone(), log, self.now.instant);
    }

    pub fn open_panel(&mut self) {
        if self.cfg.offline {
            self.flash("offline: start zendo without --offline to use Claude");
            return;
        }
        self.ensure_agent();
        if self.writer.mode() != Mode::Write { self.writer.set_mode(Mode::Read) }
        if self.writer.float().is_none() { self.picker_msg(crate::core::picker::Msg::Close) } // the chat takes the screen (PANES-15)
        self.threads.show();
        // The float keeps the keys, and the screen behind its focus (FLOAT-3, FLOAT-10).
        if self.writer.float().is_none() {
            self.focus = Focus::Claude;
            self.threads.transcript_mut().focus(false);
        }
        self.threads.to_end();
        self.open_session();
    }

    /// F6 to F10, alt-] and alt-[: the chat goes to agent session `n`, after the last one the first. The
    /// chat opens on it.
    pub fn switch_session(&mut self, n: usize) {
        // The place in the document of the session that the user leaves (FILES-54).
        self.track_recent();
        self.cli.pane = None;
        self.state.session = n % SESSIONS;
        // The checkout of the session and its last document can be new or gone: the look tells,
        // and the screen follows the session with its answer (`disk_seen`).
        self.files.follow_at_look();
        self.look_now();
        self.save_drafts();
        // The tree lists the checkout of the session at once, as the model knows it (FILES-32).
        if self.state.tree {
            self.scan_tree();
        }
        self.composer_mut().close_picks();
        self.open_panel();
        let f = self.keys.hint(crate::keys::Pane::Global, &format!("session_{}", self.state.session), "");
        self.flash(format!("agent session {}{}", self.state.session + 1, if f.is_empty() { f } else { format!(" · {f}") }));
    }

    /// Open the session of the chat before the first question: the last session shows its
    /// messages, and the agent sends its slash commands.
    pub(crate) fn open_session(&mut self) {
        let key = self.key();
        let known = self.state.session(&self.cfg.threads_key(), &key);
        let t = self.thread(&key);
        if t.opened || t.session.is_some() {
            return;
        }
        t.opened = true;
        self.link.send(agent::Cmd::Open { key, known });
    }

    pub fn thread(&mut self, key: &str) -> &mut Thread {
        self.threads.entry(key)
    }

    /// Ask in the one chat thread. `scope` is what the question is about: a file key, the new
    /// note, or all notes.
    pub fn ask(&mut self, question: String, scope: String) {
        self.ask_question(Question { shown: question.clone(), text: question, doc: None }, scope);
    }

    /// Ask about the file `doc`, where it is: not about the open document or its version in the
    /// checkout of the session (SPEC-1).
    pub(crate) fn ask_about(&mut self, question: String, scope: String, doc: PathBuf) {
        self.ask_question(Question { shown: question.clone(), text: question, doc: Some(doc) }, scope);
    }

    /// A question as the transcript shows it and as it goes to the agent (CLAUDE-59, CLAUDE-62).
    pub(crate) fn ask_question(&mut self, q: Question, scope: String) {
        let (shown, question) = (q.shown.trim().to_string(), q.text.trim().to_string());
        // `/new` is a command of zendo: a new thread, then the text (HISTORY-8, ADR 0027). The
        // queue keeps the command as the user typed it; the new thread shows the text (CLAUDE-34).
        let text_of_new = fresh::strip_new(&question).map(str::to_string);
        let is_new = text_of_new.is_some();
        let question = text_of_new.unwrap_or(question);
        if (question.is_empty() && !is_new) || self.cli_blocks() {
            return;
        }
        if self.cfg.offline {
            self.flash("offline: start zendo without --offline to use Claude");
            return;
        }
        if self.writer.mode() == Mode::Write && self.writer.editor_mut().dirty {
            self.save();
        }
        self.ensure_agent();
        self.board_msg(crate::core::board_link::Msg::UserAsked);
        let key = self.key();
        // A slash command goes to the agent as the user typed it.
        let command = question.starts_with('/');
        let (text, file) = if command || question.is_empty() { (question.clone(), None) } else { self.prompt_text(&question, &scope, &key, is_new, q.doc) };
        let mut attach = self.composer_mut().take_attach();
        if let Some(p) = &file {
            attach.push(Attachment::File(p.clone()));
        }
        let sent = file.as_ref().map(|p| self.rel(p));
        let out = Outgoing { question: shown, text, attach, sent, command, n: self.threads.number(), fresh: is_new };
        self.threads.to_end();
        match self.threads.get_mut(&key).filter(|t| t.busy.is_some()) {
            Some(t) => t.queue.push(out),
            None => self.dispatch(key, out),
        }
    }

    /// Send a question to the agent now.
    pub(crate) fn dispatch(&mut self, key: String, out: Outgoing) {
        if out.fresh {
            return self.dispatch_fresh(key, out);
        }
        let known = self.state.session(&self.cfg.threads_key(), &key);
        let now = self.now.instant;
        let t = self.thread(&key);
        t.push(Item::User(out.question), now);
        t.busy = Some(now);
        t.turn = Some(out.n);
        t.news = t.busy;
        t.dropped = false;
        t.primed |= !out.command;
        t.files.push(out.sent);
        self.keep_session(&key);
        self.link.send(agent::Cmd::Prompt { key, known, text: out.text, attach: out.attach });
    }

    /// The text of a question with its context, and the file to attach: the file on screen when
    /// it did not go with one of the last ATTACH_EVERY questions. `fresh`: for a new thread (`/new`).
    /// `doc`: the file that the question is about, in place of the file on screen. A question in
    /// the queue goes to the thread as the questions before it leave it (HISTORY-10).
    fn prompt_text(&mut self, question: &str, scope: &str, key: &str, fresh: bool, doc: Option<PathBuf>) -> (String, Option<PathBuf>) {
        let mut text = String::new();
        if fresh || !self.threads.get(key).is_some_and(Thread::primed_for_next) {
            text.push_str(self.files.prompt_text());
            text.push_str("\n\n");
        }
        let mut file = None;
        if let Some(p) = doc {
            file = self.file_lines(&p, key, fresh, &mut text);
        } else if scope == ALL_KEY {
            text.push_str(&format!("Notes folder: {}\nSearch across all notes in that folder.\n", self.cfg.notes_dir.display()));
        } else if self.doc_line() == Some(false) {
            // The user unselected the open document: nothing of it goes (CLAUDE-55).
        } else if self.files.open_missing() {
            // No version of the document in this session: no note file (FILES-40).
        } else if let Some(p) = self.files.current().map(|p| self.session_path(p)).filter(|_| scope != NEW_KEY) {
            file = self.file_lines(&p, key, fresh, &mut text);
            if self.writer.mode() == Mode::Write
                && let Some(line) = self.writer.editor().lines.get(self.writer.editor().row).filter(|l| !l.trim().is_empty()) {
                    text.push_str(&format!("Current line: {line}\n"));
                }
        } else {
            text.push_str(&format!("The note is not saved yet. Its text:\n{}\n", self.writer.editor_mut().text()));
        }
        if let Some(c) = self.composer_mut().take_context() {
            text.push_str(&c);
            text.push('\n');
        }
        if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
            text.push_str(&self.board_posts_context(n));
        }
        text.push_str(&format!("Question: {question}"));
        (text, file)
    }

    /// The lines of a question for the file `p`: its rules, when the file did not go with one of
    /// the last questions, and its path. The file to attach, when it has to go.
    fn file_lines(&self, p: &Path, key: &str, fresh: bool, text: &mut String) -> Option<PathBuf> {
        let rel = self.rel(p);
        let goes = fresh || !self.threads.get(key).is_some_and(|t| t.sent_lately_for_next(&rel));
        if goes {
            text.push_str(&self.rules_for(p));
        }
        text.push_str(&format!("Note file: {}\n", p.display()));
        goes.then(|| p.to_path_buf())
    }

    /// The rules of project-structure.toml for a file: project rules first, then each folder.
    fn rules_for(&self, p: &Path) -> String {
        let Some(st) = self.files.structure() else { return String::new() };
        let rules = st.rules_for(self.files.store().rel(p));
        if rules.is_empty() { rules } else { rules + "\n" }
    }

    /// The agent may have written a note. Pick up the change. The file of the last save is no
    /// change: the editor keeps the empty lines at the end and the cursor (NOTE-3). A change in
    /// write mode is one external operation of the loglet, merged with the text that is not saved
    /// yet (UNDO-6, UNDO-13).
    pub fn reload_after_agent(&mut self) {
        self.reload();
    }

    /// Put a file or an image into the chat input as a chip; it goes with the next prompt.
    pub fn attach(&mut self, a: Attachment) {
        let label = chips::file_label(a.path());
        self.attach_as(label, a);
    }

    /// Put an image from the clipboard into the chat input as the chip `Image #n`, with the lowest
    /// number that no chip in the input has (CLAUDE-17).
    pub fn attach_pasted_image(&mut self, path: PathBuf) {
        let free = |n: &usize| !self.composer().chips().iter().any(|c| c.label == format!("{}Image #{n}{}", chips::OPEN, chips::CLOSE));
        let n = (1..).find(free).expect("a free number");
        self.attach_as(format!("Image #{n}"), Attachment::Image(path.clone()));
        self.name_image(path);
    }

    fn attach_as(&mut self, label: String, a: Attachment) {
        let label = self.composer_mut().add_chip(label, None, Some(a), false);
        self.flash(format!("attached {}", label.trim_matches([chips::OPEN, chips::CLOSE])));
    }

    /// Text pasted into the chat: the runtime tells whether it is dropped files, and the input
    /// that comes before its answer waits.
    pub(crate) fn paste_into_chat(&mut self, text: String) {
        self.held.hold(self.now.instant);
        self.out.push(Cmd::DroppedFiles { text });
    }

    /// The text of a paste into the chat, with the files that it names: dropped files become
    /// chips, a long text is a chip (CLAUDE-42), the rest is text.
    pub(crate) fn pasted_into_chat(&mut self, s: &str, files: Option<Vec<PathBuf>>) {
        match files {
            Some(paths) => paths.into_iter().for_each(|p| self.attach(Attachment::of(p))),
            None if chips::paste_is_chip(s) => {
                self.composer_mut().paste_chip(s);
            }
            // The marks in a pasted text are text, not chips (CLAUDE-61).
            None => self.composer_mut().input_mut().type_str(&chips::escape_marks(s)),
        }
    }

    /// A paste, before the commit of the changes of the editors (`undo.rs`).
    pub(super) fn paste_in(&mut self, s: String) {
        if self.hold.is_some() {
            return;
        }
        self.tab_run.end();
        // The active panel takes it (OVERLAY-2); the float before a session behind it (FLOAT-14).
        use super::overlays::{Overlay, Panel};
        let float = match super::overlays::active(self) {
            Panel::Overlay(Overlay::Float) => true,
            Panel::Overlay(_) | Panel::Pane(_) if self.paste_into_field(&s) => return,
            Panel::Overlay(_) => return,
            Panel::Pane(_) => false,
        };
        if let Some(n) = self.cli.view.or_else(|| self.pane_terminal()).filter(|_| !float) {
            self.paste_cli(n, &s);
        } else if !float && self.threads.shown() && self.focus == Focus::Claude {
            self.paste_into_chat(s);
        } else if self.writer.mode() == Mode::Write {
            self.writer.editor_mut().type_str(&s);
            self.writer.touch(self.now.instant);
        }
    }

    /// `c` and `[ chat ]`: open the chat, or close it when it is open.
    pub fn toggle_chat(&mut self) {
        if self.threads.shown() {
            self.threads.hide();
            self.threads.unpin();
            if self.focus == Focus::Claude {
                self.focus = Focus::Note;
            }
        } else {
            self.open_panel();
        }
    }

    /// Send the chat input: the chips in it bring their text as context.
    pub(crate) fn send_input(&mut self) {
        let absent = self.files.absent().clone();
        let q = self.composer_mut().take_question(&absent);
        if !self.link.images() && self.composer().sends_image() {
            self.flash(format!("{} takes no images here: they go as file links", self.agent_label()));
        }
        let scope = self.scope();
        self.ask_question(q, scope);
        self.save_drafts();
    }

    /// The chat inputs of the sessions go to the state with the rest of it (CLAUDE-45).
    pub(crate) fn save_drafts(&mut self) {
        self.state.drafts = self.chat.drafts();
        self.save_state();
        self.chat.mark_saved();
    }
}
