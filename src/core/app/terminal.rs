//! The terminals of zendo (docs/zendo/terminal/shell-blocks.md): `F5` puts the shell block under the cursor of
//! the transcript into a terminal, `alt-F5` also runs it, and `F5` elsewhere shows the `F5`
//! terminal.
use super::*;
use crate::session::{TERMINALS, shell};

impl App {
    /// `F5` (`run`: `alt-F5`): the shell block under the cursor of the transcript goes to the first
    /// terminal that does not run a command; without a block, the `F5` terminal shows (TERM-1,
    /// TERM-4, TERM-11, TERM-21).
    pub(crate) fn terminal_key(&mut self, run: bool) {
        let on_block = self.threads.shown() && self.focus == Focus::Claude && self.cli.pane.is_none() && self.threads.transcript().on();
        match self.threads.transcript().block().filter(|_| on_block).map(str::to_string) {
            Some(command) => self.put_into_terminal(&command, run),
            None => self.next_terminal(),
        }
    }

    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open, in a
    /// ring: `F5`, then the `[>]` terminals from the top (TERM-11, TERM-52).
    pub(crate) fn next_terminal(&mut self) {
        let shown = self.cli.view.or(self.cli.pane).filter(|n| *n >= SESSIONS);
        let open: Vec<usize> = (0..TERMINALS).filter(|i| *i == 0 || self.cli.running(shell(*i))).map(shell).collect();
        let next = shown.map_or(shell(0), |n| ring_step(&open, n, true));
        self.open_terminal(next - SESSIONS);
    }

    /// `[+]`: a new `[>]` terminal in the chat pane (TERM-54).
    pub(crate) fn new_terminal(&mut self) {
        match (1..TERMINALS).find(|i| !self.cli.running(shell(*i))) {
            Some(i) => self.open_terminal(i),
            None => self.flash(format!("all {} [>] terminals are open", TERMINALS - 1)),
        }
    }

    /// Put `command` into a terminal that does not run a command, and show it.
    pub fn put_into_terminal(&mut self, command: &str, run: bool) {
        let Some(i) = self.cli.free_terminal() else {
            return self.flash(format!("all {TERMINALS} terminals run a command: wait for one, or stop one"));
        };
        self.open_terminal(i);
        if self.cli.running(shell(i)) {
            self.cli.put(i, command, run);
        }
    }

    /// Show terminal `i` in the chat pane; start its shell first if it does not run (TERM-12,
    /// TERM-37, TERM-42). Offline there is no chat pane: the terminal takes the full screen.
    pub(crate) fn open_terminal(&mut self, i: usize) {
        self.cli.open_shell(i, &self.cfg.root);
        self.cli.view = None;
        if self.cfg.offline {
            self.cli.view = Some(shell(i));
            return;
        }
        if self.writer.mode() != Mode::Write {
            self.writer.set_mode(Mode::Read);
        }
        // The chat takes the screen: the theme picker closes, its theme stays (PANES-15); behind
        // a float the screen stays as it is.
        if self.writer.float().is_none() {
            self.picker_msg(crate::core::picker::Msg::Close);
        }
        self.threads.show();
        self.focus = Focus::Claude;
        self.cli.pane = Some(shell(i));
        self.cli.touch(shell(i));
    }

    /// `alt-o` in the input of a chat: the result of the terminal viewed last goes into the input;
    /// `alt-o` again takes the next terminal instead (TERM-24, TERM-28, TERM-31).
    pub(crate) fn insert_output(&mut self) {
        let order = self.cli.results();
        if order.is_empty() {
            self.composer_mut().drop_pick();
            return self.flash("no terminal has the result of a command yet");
        }
        let next = self.composer_mut().next_pick(order.len());
        let Some(o) = self.cli.result(order[next]) else { return };
        let name = crate::ui::cli::name(self, order[next]);
        self.composer_mut().input_mut().type_str(&output_text(&name, &o));
    }

    /// The terminal in the chat pane has the keys: the chat pane is on the screen and has the focus.
    pub(crate) fn pane_terminal(&self) -> Option<usize> {
        let shown = self.threads.shown() && self.focus == Focus::Claude && self.writer.float().is_none() && !self.picker.open;
        self.cli.pane.filter(|_| shown && self.cli.view.is_none())
    }

    /// A key for the terminal in the chat pane: leave, the full screen, another session or
    /// terminal, or a key for the shell (TERM-13, TERM-22, TERM-38).
    pub(crate) fn key_pane_terminal(&mut self, n: usize, k: KeyEvent) {
        use crate::keys::Pane;
        if self.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
            self.did(Pane::Session, "leave");
            self.cli.pane = None;
            return;
        }
        if self.keys.get::<crate::keys::ChatAct>(&k) == Some(crate::keys::ChatAct::Handoff) {
            self.did(Pane::Chat, "handoff");
            self.cli.view = Some(n);
            return;
        }
        match self.keys.get::<crate::keys::GlobalAct>(&k) {
            Some(a) if count::session_action(a) => drop(self.global_key(a, Pane::Chat)),
            _ => {
                let app_cursor = self.cli.with_screen(n, |s| s.application_cursor()).unwrap_or(false);
                self.cli.write(n, &crate::session::keys::encode(&k, app_cursor));
            }
        }
    }

    /// `alt-]` and `alt-[`: the next or the previous item for the chat pane, in a ring: the agent
    /// sessions, the `F5` terminal, the `[>]` terminals that run (TERM-41, TERM-49).
    pub(crate) fn step_in_chat(&mut self, forward: bool) {
        let all: Vec<usize> = (0..SESSIONS + TERMINALS).filter(|n| *n <= SESSIONS || self.cli.running(*n)).collect();
        let next = ring_step(&all, self.cli.pane.unwrap_or(self.state.session), forward);
        match next.checked_sub(SESSIONS) {
            Some(i) => self.open_terminal(i),
            None => self.switch_session(next),
        }
    }

    /// `alt-]` and `alt-[` on the full screen: the next or the previous agent session or terminal
    /// that runs. One that runs shows on the full screen; an agent session without Claude Code
    /// shows its chat, so the step leaves no agent session out (TERM-51).
    pub(crate) fn step_full_screen(&mut self, forward: bool) {
        let all: Vec<usize> = (0..SESSIONS + TERMINALS).filter(|n| *n < SESSIONS || self.cli.running(*n)).collect();
        let Some(now) = self.cli.view else { return };
        let next = ring_step(&all, now, forward);
        if self.cli.pane == Some(now) {
            self.cli.pane = None;
        }
        match next.checked_sub(SESSIONS) {
            Some(i) => self.open_terminal(i),
            None => self.switch_session(next),
        }
        self.cli.view = self.cli.running(next).then_some(next);
    }
}

/// The item after `now` in the ring, or before it; the first item when `now` is not in it.
fn ring_step(all: &[usize], now: usize, forward: bool) -> usize {
    let step = if forward { 1 } else { all.len().saturating_sub(1) };
    all.iter().position(|n| *n == now).map_or(all.first().copied().unwrap_or(0), |i| all[(i + step) % all.len()])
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
