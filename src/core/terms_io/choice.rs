//! The choice of a terminal as a component (COMP-1, COMP-4; docs/zendo/terminal): which terminal
//! `F5` shows, which one a shell block goes to, and a new one. The model is the terminals of the
//! app (`app::Terms`); where a terminal shows, the parent decides (COMP-7).
use crate::core::shared::SESSIONS;
use super::{TermCmd, Terminals as Terms};
use crate::core::shared::session::TERMINALS;
use crate::text::terminal::shell;
use crate::core::shared::session::agent as agent_slot;

/// A message of the choice of a terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open, in a
    /// ring (TERM-11, TERM-52).
    Next,
    /// `[+]`: a new `[>]` terminal (TERM-54).
    New,
    /// A command for the first terminal that does not run one (TERM-1, TERM-4, TERM-21).
    Put { command: String, run: bool },
    /// Terminal `i` shows now: the command that waits for it goes into its shell.
    PutInto { i: usize, command: String, run: bool },
    /// `alt-]` and `alt-[` in the chat pane: the next or the previous agent session or terminal
    /// that runs, in a ring; `session` is the agent session of the chat (TERM-41, TERM-49).
    StepInChat { forward: bool, session: usize },
    /// `alt-]` and `alt-[` on the full screen: one that runs shows on the full screen; an agent
    /// session without Claude Code shows its chat (TERM-51).
    StepFull { forward: bool },
    /// Slot `n` shows now: on the full screen when it runs.
    Full(usize),
    /// Leave the full screen of slot `n`; a terminal leaves the chat pane too (TERM-22, TERM-42).
    Leave(usize),
    /// The slot on the full screen, or none (SESSIONS-7, TERM-38).
    View(Option<usize>),
    /// The terminal in the chat pane, or none: the chat shows (TERM-37, SIDE-9).
    Pane(Option<usize>),
    /// The chat of agent session `n` shows, as `F6` to `F10` show it: a step of a test with no
    /// key (decision D3 of #188).
    Session(usize),
}

/// What the choice tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Show terminal `i` in the chat pane, and start its shell (TERM-12, TERM-37).
    Open(usize),
    /// Then the command goes into it (`Msg::PutInto`).
    Then { i: usize, command: String, run: bool },
    /// Show the chat of agent session `n`.
    Session(usize),
    /// Then slot `n` shows on the full screen when it runs (`Msg::Full`).
    ThenFull(usize),
    /// A line for the status bar.
    Flash(String),
    /// A command for the service of the terminals.
    Cmd(TermCmd),
}

impl Terms {
    pub fn choose(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Next => {
                let shown = self.view.or(self.pane).filter(|n| !agent_slot(*n));
                let open: Vec<usize> = (0..TERMINALS).filter(|i| *i == 0 || self.running(shell(*i))).map(shell).collect();
                let next = shown.map_or(shell(0), |n| ring_step(&open, n, true));
                return vec![Out::Open(next - SESSIONS)];
            }
            Msg::New => {
                return match (1..TERMINALS).find(|i| !self.running(shell(*i))) {
                    Some(i) => vec![Out::Open(i)],
                    None => vec![Out::Flash(format!("all {} [>] terminals are open", TERMINALS - 1))],
                };
            }
            Msg::Put { command, run } => {
                return match self.free_terminal() {
                    Some(i) => vec![Out::Open(i), Out::Then { i, command, run }],
                    None => vec![Out::Flash(format!("all {TERMINALS} terminals run a command: wait for one, or stop one"))],
                };
            }
            Msg::StepInChat { forward, session } => {
                let all: Vec<usize> = (0..SESSIONS + TERMINALS).filter(|n| *n <= SESSIONS || self.running(*n)).collect();
                return vec![show(ring_step(&all, self.pane.unwrap_or(session), forward))];
            }
            Msg::StepFull { forward } => {
                let Some(now) = self.view else { return Vec::new() };
                let all: Vec<usize> = (0..SESSIONS + TERMINALS).filter(|n| *n < SESSIONS || self.running(*n)).collect();
                let next = ring_step(&all, now, forward);
                if self.pane == Some(now) {
                    self.pane = None;
                }
                return vec![show(next), Out::ThenFull(next)];
            }
            Msg::Session(n) => return vec![Out::Session(n)],
            Msg::Full(n) => self.view = self.running(n).then_some(n),
            Msg::View(view) => self.view = view,
            Msg::Pane(pane) => self.pane = pane,
            Msg::Leave(n) => {
                if self.pane == Some(n) {
                    self.pane = None;
                }
                self.view = None;
            }
            Msg::PutInto { i, command, run } => {
                let mut asks = Vec::new();
                if self.running(shell(i)) {
                    self.put(i, &command, run, &mut asks);
                }
                return asks.into_iter().map(Out::Cmd).collect();
            }
        }
        Vec::new()
    }
}

/// Show slot `n`: a terminal in the chat pane, or the chat of an agent session.
fn show(n: usize) -> Out {
    match n.checked_sub(SESSIONS) {
        Some(i) => Out::Open(i),
        None => Out::Session(n),
    }
}

/// The item after `now` in the ring, or before it; the first item when `now` is not in it.
fn ring_step(all: &[usize], now: usize, forward: bool) -> usize {
    let step = if forward { 1 } else { all.len().saturating_sub(1) };
    all.iter().position(|n| *n == now).map_or(all.first().copied().unwrap_or(0), |i| all[(i + step) % all.len()])
}

#[cfg(test)]
#[path = "choice_tests.rs"]
mod tests;
