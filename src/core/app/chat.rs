//! The chat: the agent, threads, questions, answers to proposals, attachments.
use super::*;

impl App {
    pub fn ensure_agent(&mut self) {
        if self.agent.link.running() || self.cfg.offline {
            return;
        }
        let log = state::dir(&self.cfg.root).join("agent.log");
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Link(crate::app::LinkMsg::Start { command: self.cfg.agent.clone(), env: self.cfg.agent_env.vars.clone(), root: self.cfg.root.clone(), log, now: self.now.instant }));
    }

    pub fn open_panel(&mut self) {
        if self.cfg.offline {
            self.flash("offline: start zendo without --offline to use Claude");
            return;
        }
        self.ensure_agent();
        if self.docs.writer.mode() != Mode::Write { crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read))) }
        if self.docs.writer.float().is_none() { crate::app::modes::picker_msg(self, crate::core::picker::Msg::Close) } // the chat takes the screen (PANES-15)
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Show));
        // The float keeps the keys, and the screen behind its focus (FLOAT-3, FLOAT-10).
        if self.docs.writer.float().is_none() {
            self.focus = Focus::Claude;
            crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Focus(false)));
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::ToEnd));
        self.open_session();
    }

    /// F6 to F10, alt-] and alt-[: the chat goes to agent session `n`, after the last one the first. The
    /// chat opens on it.
    pub fn switch_session(&mut self, n: usize) {
        // The place in the document of the session that the user leaves (FILES-54).
        crate::app::find::track_recent(self);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Pane(None)));
        self.state.session = n % SESSIONS;
        // The checkout of the session and its last document can be new or gone: the look tells,
        // and the screen follows the session with its answer (`disk_seen`).
        super::tree::tree(self, crate::app::TreeMsg::FollowAtLook);
        self.look_now();
        self.save_drafts();
        // The tree lists the checkout of the session at once, as the model knows it (FILES-32).
        if self.state.tree {
            self.scan_tree();
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::ClosePicks });
        self.open_panel();
        let f = self.keys.hint(crate::keys::Pane::Global, &format!("session_{}", self.state.session), "");
        self.flash(format!("agent session {}{}", self.state.session + 1, if f.is_empty() { f } else { format!(" · {f}") }));
    }

    /// Open the session of the chat before the first question: the last session shows its
    /// messages, and the agent sends its slash commands.
    pub(crate) fn open_session(&mut self) {
        let key = self.key();
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Open(key)));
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
        if (question.is_empty() && !is_new) || crate::app::cli::cli_blocks(self) {
            return;
        }
        if self.cfg.offline {
            self.flash("offline: start zendo without --offline to use Claude");
            return;
        }
        if self.docs.writer.mode() == Mode::Write && self.docs.writer.editor().dirty {
            self.save();
        }
        self.ensure_agent();
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Board(crate::core::board_link::Msg::UserAsked));
        let key = self.key();
        // A slash command goes to the agent as the user typed it.
        let command = question.starts_with('/');
        let (text, file) = if command || question.is_empty() { (question.clone(), None) } else { prompt_text(self, &question, &scope, &key, is_new, q.doc) };
        let mut attach = input(self, crate::app::ComposerMsg::TakeAttach).into_iter().find_map(|o| if let crate::app::ComposerOut::Attach(v) = o { Some(v) } else { None }).unwrap_or_default();
        if let Some(p) = &file {
            attach.push(Attachment::File(p.clone()));
        }
        let sent = file.as_ref().map(|p| self.rel(p));
        let out = Outgoing { question: shown, text, attach, sent, command, n: self.agent.threads.number(), fresh: is_new };
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::ToEnd));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Ask { key, out }));
    }

    /// Send a question to the agent now.
    pub(crate) fn dispatch(&mut self, key: String, out: Outgoing) {
        if out.fresh {
            return crate::app::fresh::dispatch_fresh(self, key, out);
        }
        // The session that the repository kept before this question (CLAUDE-5, CLAUDE-40).
        let known = self.state.session(&self.cfg.threads_key(), &key);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Send { key, out, known, now: self.now.instant }));
    }

    /// Put a file or an image into the chat input as a chip; it goes with the next prompt.
    pub fn attach(&mut self, a: Attachment) {
        let label = chips::file_label(a.path());
        attach_as(self, label, a);
    }

    /// Put an image from the clipboard into the chat input as the chip `Image #n`, with the lowest
    /// number that no chip in the input has (CLAUDE-17).
    pub fn attach_pasted_image(&mut self, path: PathBuf) {
        let free = |n: &usize| !self.composer().chips().iter().any(|c| c.label == format!("{}Image #{n}{}", chips::OPEN, chips::CLOSE));
        let n = (1..).find(free).expect("a free number");
        attach_as(self, format!("Image #{n}"), Attachment::Image(path.clone()));
        crate::agent::work::name_image(self, path);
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
                input(self, crate::app::ComposerMsg::PasteChip(s.to_string()));
            }
            // The marks in a pasted text are text, not chips (CLAUDE-61).
            None => drop(input(self, crate::app::ComposerMsg::TypeStr(chips::escape_marks(s)))),
        }
    }

    /// A paste, before the commit of the changes of the editors (`undo.rs`).
    pub(super) fn paste_in(&mut self, s: String) {
        if self.agent.hold.is_some() {
            return;
        }
        self.tab_run.end();
        // The active panel takes it (OVERLAY-2); the float before a session behind it (FLOAT-14).
        use super::overlays::{Overlay, Panel};
        let float = match super::overlays::active(self) {
            Panel::Overlay(Overlay::Float) => true,
            Panel::Overlay(_) | Panel::Pane(_) if crate::app::field_keys::paste_into_field(self, &s) => return,
            Panel::Overlay(_) => return,
            Panel::Pane(_) => false,
        };
        if let Some(n) = self.agent.cli.view.or_else(|| crate::app::terminal::pane_terminal(self)).filter(|_| !float) {
            crate::app::cli::paste_cli(self, n, &s);
        } else if !float && self.agent.view.shown() && self.focus == Focus::Claude {
            self.paste_into_chat(s);
        } else if self.docs.writer.mode() == Mode::Write {
            crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Editor(crate::core::editor::Msg::TypeStr(s.to_string())));
            crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(self.now.instant)));
        }
    }

    /// `c` and `[ chat ]`: open the chat, or close it when it is open.
    pub fn toggle_chat(&mut self) {
        if self.agent.view.shown() {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Hide));
            crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Unpin));
            if self.focus == Focus::Claude {
                self.focus = Focus::Note;
            }
        } else {
            self.open_panel();
        }
    }

    /// Send the chat input: the chips in it bring their text as context.
    pub(crate) fn send_input(&mut self) {
        let absent = self.docs.files.absent().clone();
        let Some(q) = input(self, crate::app::ComposerMsg::TakeQuestion(absent)).into_iter().find_map(|o| if let crate::app::ComposerOut::Question(v) = o { Some(v) } else { None }) else { return };
        if !self.agent.link.images() && self.composer().sends_image() {
            self.flash(format!("{} takes no images here: they go as file links", self.agent_label()));
        }
        let scope = self.scope();
        self.ask_question(q, scope);
        self.save_drafts();
    }

    /// The chat inputs of the sessions go to the state with the rest of it (CLAUDE-45).
    pub(crate) fn save_drafts(&mut self) {
        self.state.drafts = self.agent.chat.drafts();
        crate::app::cmd::save_state(self);
        self.agent.chat.mark_saved();
    }
}

/// The text of a question with its context, and the file to attach: the file on screen when
/// it did not go with one of the last ATTACH_EVERY questions. `fresh`: for a new thread (`/new`).
/// `doc`: the file that the question is about, in place of the file on screen. A question in
/// the queue goes to the thread as the questions before it leave it (HISTORY-10).
fn prompt_text(app: &mut App, question: &str, scope: &str, key: &str, fresh: bool, doc: Option<PathBuf>) -> (String, Option<PathBuf>) {
    let mut text = String::new();
    if fresh || !app.agent.threads.get(key).is_some_and(Thread::primed_for_next) {
        text.push_str(app.docs.files.prompt_text());
        text.push_str("\n\n");
    }
    let mut file = None;
    if let Some(p) = doc {
        file = file_lines(app, &p, key, fresh, &mut text);
    } else if scope == ALL_KEY {
        text.push_str(&format!("Notes folder: {}\nSearch across all notes in that folder.\n", app.cfg.notes_dir.display()));
    } else if app.doc_line() == Some(false) {
        // The user unselected the open document: nothing of it goes (CLAUDE-55).
    } else if app.docs.files.open_missing() {
        // No version of the document in this session: no note file (FILES-40).
    } else if let Some(p) = app.docs.files.current().map(|p| crate::app::version::session_path(app, p)).filter(|_| scope != NEW_KEY) {
        file = file_lines(app, &p, key, fresh, &mut text);
        if app.docs.writer.mode() == Mode::Write
            && let Some(line) = app.docs.writer.editor().lines.get(app.docs.writer.editor().row).filter(|l| !l.trim().is_empty()) {
                text.push_str(&format!("Current line: {line}\n"));
            }
    } else {
        text.push_str(&format!("The note is not saved yet. Its text:\n{}\n", app.docs.writer.editor().text()));
    }
    if let Some(c) = input(app, crate::app::ComposerMsg::TakeContext).into_iter().find_map(|o| if let crate::app::ComposerOut::Context(v) = o { Some(v) } else { None }).flatten() {
        text.push_str(&c);
        text.push('\n');
    }
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        text.push_str(&crate::app::board::board_posts_context(app, n));
    }
    text.push_str(&format!("Question: {question}"));
    (text, file)
}

/// The lines of a question for the file `p`: its rules, when the file did not go with one of
/// the last questions, and its path. The file to attach, when it has to go.
fn file_lines(app: &App, p: &Path, key: &str, fresh: bool, text: &mut String) -> Option<PathBuf> {
    let rel = app.rel(p);
    let goes = fresh || !app.agent.threads.get(key).is_some_and(|t| t.sent_lately_for_next(&rel));
    if goes {
        text.push_str(&rules_for(app, p));
    }
    text.push_str(&format!("Note file: {}\n", p.display()));
    goes.then(|| p.to_path_buf())
}

/// The rules of project-structure.toml for a file: project rules first, then each folder.
fn rules_for(app: &App, p: &Path) -> String {
    let Some(st) = app.docs.files.structure() else { return String::new() };
    let rules = st.rules_for(app.docs.files.store().rel(p));
    if rules.is_empty() { rules } else { rules + "\n" }
}

fn attach_as(app: &mut App, label: String, a: Attachment) {
    let label = super::chat::label_of(super::chat::input(app, crate::app::ComposerMsg::AddChip { base: label, context: None, attach: Some(a), at_end: false }));
    app.flash(format!("attached {}", label.trim_matches([chips::OPEN, chips::CLOSE])));
}

/// A message of the chat input of the active agent session; its outs come back to the caller.
pub(crate) fn input(app: &mut App, msg: crate::app::ComposerMsg) -> Vec<crate::app::ComposerOut> {
    let session = app.state.session;
    input_of(app, session, msg)
}

/// A message of the chat input of agent session `session`; its outs come back to the caller, but
/// the list of the files for the suggestions, which the runtime gives.
pub(crate) fn input_of(app: &mut App, session: usize, msg: crate::app::ComposerMsg) -> Vec<crate::app::ComposerOut> {
    let outs = app.agent.update(crate::core::agent::Msg::Input { session, msg }, app.now.instant);
    let mine: Vec<crate::app::ComposerOut> = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Input { out, .. } = o { Some(out) } else { None }).collect();
    if mine.iter().any(|o| matches!(o, crate::app::ComposerOut::ListFiles)) {
        app.out.push(Cmd::ListFiles { root: app.cfg.root.clone(), session });
    }
    mine
}

/// The label that a chip got, from the outs of the chat input.
pub(crate) fn label_of(outs: Vec<crate::app::ComposerOut>) -> String {
    outs.into_iter().find_map(|o| if let crate::app::ComposerOut::Label(l) = o { Some(l) } else { None }).unwrap_or_default()
}
