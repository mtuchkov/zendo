//! The Claude Code sessions of the agent sessions (docs/zendo/sessions.md): open them, the input of
//! the session view, the end of a session, and the question on quit.
use super::*;
use crate::keys::Pane;
use crate::session::{QUIT_AGAIN, keys};

impl App {
    /// `ctrl-o`: show the Claude Code session of the active agent session; start it first if it
    /// does not run. While the chat answers, the session view waits for the end of the turn
    /// (SESSIONS-7, HANDOFF-1).
    pub(crate) fn open_cli(&mut self) {
        if self.handoff_cli().is_none() {
            return self.flash(format!("{} has no command line with a resume", self.agent_label()));
        }
        let (n, key) = (active(self), self.key());
        if self.agent.cli.running(n) {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(Some(n))));
            return;
        }
        if self.agent.threads.get(&key).is_some_and(|t| t.busy.is_some()) {
            return crate::app::events::agent_msg(self, crate::core::agent::Msg::Hold(crate::core::hold::Msg::Start { n, at: self.now.instant }));
        }
        self.start_cli(n, None);
    }

    /// Start the Claude Code session of agent session `n` and show it; `prompt`: its first prompt
    /// (HANDOFF-5).
    pub(crate) fn start_cli(&mut self, n: usize, prompt: Option<&str>) {
        let Some(cmd) = self.handoff_cli() else { return };
        let key = session_key(n);
        let id = self.agent.threads.get(&key).and_then(|t| t.session.clone()).or_else(|| self.state.session(&self.cfg.threads_key(), &key));
        let Some(id) = id else {
            return self.flash("no thread yet: ask something first");
        };
        // The model counts the session as running at once; a start that fails comes back as a
        // message (`term_failed`).
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Open { n, command: cmd, id, prompt: prompt.map(str::to_string), root: self.cfg.root.clone() }));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(Some(n))));
    }

    /// The program of slot `n` did not start: the model shows no terminal for it.
    pub(crate) fn term_failed(&mut self, n: usize, error: &str) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Failed(n)));
        let what = if n < SESSIONS { self.handoff_cli().map_or_else(|| "Claude Code".to_string(), |cmd| cmd.program) } else { "the shell".to_string() };
        self.flash(format!("could not start {what}: {error}"));
    }

    /// A key in the session view: leave, another session, or a key for Claude Code (SESSIONS-9 to
    /// SESSIONS-11).
    pub(crate) fn key_cli(&mut self, n: usize, k: KeyEvent) {
        if self.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
            crate::app::count::did(self, Pane::Session, "leave");
            return crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Leave(n)));
        }
        use crate::keys::GlobalAct;
        let global = self.keys.get::<crate::keys::GlobalAct>(&k).filter(|a| *a != GlobalAct::TerminalRun && count::session_action(*a));
        crate::app::count::did_some(self, Pane::Global, global.map(GlobalAct::name));
        if let Some(a @ (GlobalAct::NextSession | GlobalAct::PrevSession)) = global {
            return crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::StepFull { forward: a == GlobalAct::NextSession }));
        }
        if global == Some(GlobalAct::Terminal) {
            return crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Next));
        }
        let session = match global {
            Some(GlobalAct::Session0) => Some(0),
            Some(GlobalAct::Session1) => Some(1),
            Some(GlobalAct::Session2) => Some(2),
            Some(GlobalAct::Session3) => Some(3),
            Some(GlobalAct::Session4) => Some(4),
            _ => None,
        };
        if let Some(m) = session {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Full(m)));
            return self.switch_session(m);
        }
        let app_cursor = self.agent.cli.with_screen(n, |s| s.application_cursor()).unwrap_or(false);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes: keys::encode(&k, app_cursor) }));
    }

    /// Paste in the session view.
    pub(crate) fn paste_cli(&mut self, n: usize, s: &str) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Paste { n, text: s.to_string(), soft: false, submit: false }));
    }

    /// The states, and the sessions that ended: zendo goes back, and opens the agent session again,
    /// so the chat shows what happened in Claude Code (SESSIONS-12, SESSIONS-13).
    pub(crate) fn cli_tick(&mut self) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Tick));
    }

    /// `enter` in the chat of an agent session whose Claude Code session runs: the question goes to
    /// Claude Code as typed, and Claude Code queues it while it works (SESSIONS-4). Each chip goes
    /// at its place: a text as `⟦` its text `⟧`, a file as `@path`, the file of a red chip as its
    /// label (CLAUDE-57, CLAUDE-59, CLAUDE-60).
    pub(crate) fn send_to_cli(&mut self) {
        let n = active(self);
        let message = super::chat::input(self, crate::app::ComposerMsg::TakeMessage).into_iter().find_map(|o| if let crate::app::ComposerOut::Message(q, chips) = o { Some((q, chips)) } else { None });
        let Some((q, chips)) = message else { return };
        let (root, absent) = (self.cfg.root.clone(), self.docs.files.absent().clone());
        let cli_chip = |c: &Chip| match (&c.context, &c.attach) {
            (Some(ctx), _) => format!("{}{ctx}{}", chips::OPEN, chips::CLOSE),
            (None, Some(a)) if !absent.contains(a.path()) => format!("@{}", a.path().strip_prefix(&root).unwrap_or(a.path()).display()),
            _ => c.label.clone(),
        };
        let text = chips::inline(&q, &chips, cli_chip).trim().to_string();
        let shown = chips::inline(&q, &chips, crate::app::composer::shown_chip);
        if text.is_empty() {
            return;
        }
        // Without bracketed paste a new line would send the question: alt-enter is a new line.
        let sent = crate::session::plain(&text);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Paste { n, text: text.clone(), soft: true, submit: true }));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Board(crate::core::board_link::Msg::UserAsked));
        let (key, now) = (self.key(), self.now.instant);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::ToCli { key, sent, shown, info: true, now }));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::ToEnd));
        self.save_drafts();
    }

    /// Other questions of the chat of an agent session whose Claude Code session runs, such as a
    /// split or a question about the delta, do not go (SESSIONS-4). True when it says so.
    pub(crate) fn cli_blocks(&mut self) -> bool {
        if !self.agent.cli.running(active(self)) {
            return false;
        }
        let shows = self.keys.key(Pane::Chat, "handoff").map(|k| format!(": {k} shows it")).unwrap_or_default();
        let key = self.key();
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key: key.to_string(), item: Item::Info(format!("this agent session is open in Claude Code{shows}")), now: self.now.instant }));
        true
    }

    /// No write of a document waits for its answer: the program can end.
    pub fn writes_done(&self) -> bool {
        self.docs.writes.is_empty()
    }

    /// True when zendo can quit now. While Claude Code sessions run, the first quit asks, and a
    /// second one within 5 s stops them (SESSIONS-6, SESSIONS-19).
    pub fn settle_quit(&mut self) -> bool {
        // The quit stays asked for until the service told the terminals as they are now. The
        // background processes get their signal after it, one time.
        if !self.quit || !self.agent.cli.fresh_for_quit() {
            return false;
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::QuitDecided));
        if !crate::app::background::background_msg(self, crate::core::background::Msg::Quit { at: self.now.instant }) {
            return false;
        }
        if !self.agent.cli.any_running() {
            return quit_now(self);
        }
        if self.agent.cli.quit_asked.is_some_and(|t| self.now.since(t) < QUIT_AGAIN) {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::StopAll));
            return quit_now(self);
        }
        self.quit = false;
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::QuitAsked(self.now.instant)));
        let n = self.agent.cli.count();
        let (s, run, them) = if n == 1 { ("", "runs", "it") } else { ("s", "run", "them") };
        self.flash(format!("{n} Claude Code session{s} or terminal command{s} {run}: quit again to stop {them}"));
        false
    }
}

/// The agent session of the chat.
fn active(app: &App) -> usize {
    app.state.session.min(SESSIONS - 1)
}

/// What the terminals tell the root: a Claude session started; a Claude Code session ended, so
/// zendo goes back and opens the agent session again, so the chat shows what happened in Claude
/// Code; a turn or a command ended (SESSIONS-12, SESSIONS-13, NAMES-4, ATTN-1).
pub(crate) fn io_said(app: &mut App, out: crate::core::terms_io::Out) {
    use crate::core::terms_io::Out;
    match out {
        Out::Message(n, crate::session::Message::Session { id, clear }) => crate::agent::work::names::claude_session_started(app, n, id, clear),
        Out::Message(n, message) => {
            let msg = crate::core::transcript::Msg::Cli { key: session_key(n), message, now: app.now.instant };
            crate::app::events::agent_msg(app, crate::core::agent::Msg::Transcript(msg));
        }
        Out::Ended(n) if n >= SESSIONS => {}
        Out::Ended(n) => {
            let key = session_key(n);
            crate::app::events::agent_msg(app, crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(agent::Cmd::Forget { key: key.clone() })));
            crate::app::events::agent_msg(app, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Remove(key)));
            if app.agent.view.shown() && active(app) == n {
                app.open_session();
            }
            app.flash(format!("Claude Code session {} ended", n + 1));
        }
        Out::Finished(n) => crate::app::attention::turn_ended(app, n),
    }
}

/// zendo quits: the text of write mode is saved, the visit of the open document ends, and
/// the state keeps the place in the last document of the session (FILES-54). The runtime
/// does these writes before the program ends (WRITE-7).
fn quit_now(app: &mut App) -> bool {
    if app.docs.writer.mode() == Mode::Write {
        app.save();
    }
    app.end_visit();
    crate::app::find::track_recent(app);
    app.save_drafts();
    crate::app::count::end_actions(app);
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Board(crate::core::board_link::Msg::Quit));
    true
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
