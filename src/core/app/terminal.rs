//! The terminals of zendo (docs/zendo/terminal/shell-blocks.md): `F5` puts the shell block under the cursor of
//! the transcript into a terminal, `alt-F5` also runs it, and `F5` elsewhere shows the `F5`
//! terminal.
use super::*;
use crate::session::shell;

impl App {
    /// `F5` (`run`: `alt-F5`): the shell block under the cursor of the transcript goes to the first
    /// terminal that does not run a command; without a block, the `F5` terminal shows (TERM-1,
    /// TERM-4, TERM-11, TERM-21).
    pub(crate) fn terminal_key(&mut self, run: bool) {
        let on_block = self.agent.view.shown() && self.focus == Focus::Claude && self.agent.cli.pane.is_none() && self.agent.view.transcript().on();
        match self.agent.view.transcript().block().filter(|_| on_block).map(str::to_string) {
            Some(command) => crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Put { command, run })),
            None => crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Next)),
        }
    }

    /// Show terminal `i` in the chat pane; start its shell first if it does not run (TERM-12,
    /// TERM-37, TERM-42). Offline there is no chat pane: the terminal takes the full screen.
    pub(crate) fn open_terminal(&mut self, i: usize) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::OpenShell { i, root: self.cfg.root.clone() }));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(None)));
        if self.cfg.offline {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(Some(shell(i)))));
            return;
        }
        if self.docs.writer.mode() != Mode::Write {
            self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(Mode::Read)));
        }
        // The chat takes the screen: the theme picker closes, its theme stays (PANES-15); behind
        // a float the screen stays as it is.
        if self.docs.writer.float().is_none() {
            crate::app::modes::picker_msg(self, crate::core::picker::Msg::Close);
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Show));
        self.focus = Focus::Claude;
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Pane(Some(shell(i)))));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Touch(shell(i))));
    }

    /// `alt-o` in the input of a chat: the result of the terminal viewed last goes into the input;
    /// `alt-o` again takes the next terminal instead (TERM-24, TERM-28, TERM-31).
    pub(crate) fn insert_output(&mut self) {
        let order = self.agent.cli.results();
        if order.is_empty() {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::DropPick });
            return self.flash("no terminal has the result of a command yet");
        }
        let next = super::chat::input(self, crate::app::ComposerMsg::NextPick(order.len())).into_iter().find_map(|o| if let crate::app::ComposerOut::Pick(v) = o { Some(v) } else { None }).unwrap_or(0);
        let Some(o) = self.agent.cli.result(order[next]) else { return };
        let name = crate::ui::cli::name(self, order[next]);
        let text = output_text(&name, &o);
        super::chat::input(self, crate::app::ComposerMsg::TypeStr(text));
    }

    /// The terminal in the chat pane has the keys: the chat pane is on the screen and has the focus.
    pub(crate) fn pane_terminal(&self) -> Option<usize> {
        let shown = self.agent.view.shown() && self.focus == Focus::Claude && self.docs.writer.float().is_none() && !self.picker.open;
        self.agent.cli.pane.filter(|_| shown && self.agent.cli.view.is_none())
    }

    /// A key for the terminal in the chat pane: leave, the full screen, another session or
    /// terminal, or a key for the shell (TERM-13, TERM-22, TERM-38).
    pub(crate) fn key_pane_terminal(&mut self, n: usize, k: KeyEvent) {
        use crate::keys::Pane;
        if self.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
            self.did(Pane::Session, "leave");
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Pane(None)));
            return;
        }
        if self.keys.get::<crate::keys::ChatAct>(&k) == Some(crate::keys::ChatAct::Handoff) {
            self.did(Pane::Chat, "handoff");
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Terms(crate::core::terms::Msg::View(Some(n))));
            return;
        }
        match self.keys.get::<crate::keys::GlobalAct>(&k) {
            Some(a) if count::session_action(a) => drop(self.global_key(a, Pane::Chat)),
            _ => {
                let app_cursor = self.agent.cli.with_screen(n, |s| s.application_cursor()).unwrap_or(false);
                crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes: crate::session::keys::encode(&k, app_cursor) }));
            }
        }
    }
}



/// A result as text for the input: the terminal, the command, the exit code, the output
/// (TERM-27, TERM-30, TERM-32, TERM-33).
fn output_text(name: &str, o: &crate::session::output::Output) -> String {
    let state = match (o.done, o.exit) {
        (false, _) => "runs, not complete: the output so far".to_string(),
        (true, Some(code)) => format!("exit {code}"),
        (true, None) => "exit code unknown".to_string(),
    };
    let dropped = if o.dropped > 0 { format!("\n({} earlier lines dropped)", o.dropped) } else { String::new() };
    format!("Terminal {name}: `{}` · {state}{dropped}\n```text\n{}\n```\n", o.command, o.text)
}

/// What the choice of a terminal tells the root: show the terminal, switch the session (COMP-3).
pub(crate) fn terms_said(app: &mut App, out: crate::core::terms::Out) {
    use crate::core::terms::Out;
    match out {
        Out::Open(i) => app.open_terminal(i),
        Out::Session(n) => app.switch_session(n),
        Out::Flash(text) => app.flash(text),
        // After the open: the command goes into the terminal that runs now.
        Out::Then { i, command, run } => crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::PutInto { i, command, run })),
        Out::ThenFull(n) => crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Full(n))),
    }
}
