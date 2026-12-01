//! The choice of a terminal as a component (COMP-1, COMP-4; docs/zendo/terminal): which terminal
//! `F5` shows, which one a shell block goes to, and a new one. The model is the terminals of the
//! app (`app::Terms`); where a terminal shows, the parent decides (COMP-7).
use crate::app::SESSIONS;
use crate::app::Terminals as Terms;
use crate::session::{TERMINALS, shell};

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
}

/// What the choice tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Show terminal `i` in the chat pane, and start its shell (TERM-12, TERM-37).
    Open(usize),
    /// Then the command goes into it (`Msg::PutInto`).
    Then { i: usize, command: String, run: bool },
    /// A line for the status bar.
    Flash(String),
}

impl Terms {
    pub fn choose(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Next => {
                let shown = self.view.or(self.pane).filter(|n| *n >= SESSIONS);
                let open: Vec<usize> = (0..TERMINALS).filter(|i| *i == 0 || self.running(shell(*i))).map(shell).collect();
                let next = shown.map_or(shell(0), |n| ring_step(&open, n, true));
                vec![Out::Open(next - SESSIONS)]
            }
            Msg::New => match (1..TERMINALS).find(|i| !self.running(shell(*i))) {
                Some(i) => vec![Out::Open(i)],
                None => vec![Out::Flash(format!("all {} [>] terminals are open", TERMINALS - 1))],
            },
            Msg::Put { command, run } => match self.free_terminal() {
                Some(i) => vec![Out::Open(i), Out::Then { i, command, run }],
                None => vec![Out::Flash(format!("all {TERMINALS} terminals run a command: wait for one, or stop one"))],
            },
            Msg::PutInto { i, command, run } => {
                if self.running(shell(i)) {
                    self.put(i, &command, run);
                }
                Vec::new()
            }
        }
    }
}

/// The item after `now` in the ring, or before it; the first item when `now` is not in it.
pub fn ring_step(all: &[usize], now: usize, forward: bool) -> usize {
    let step = if forward { 1 } else { all.len().saturating_sub(1) };
    all.iter().position(|n| *n == now).map_or(all.first().copied().unwrap_or(0), |i| all[(i + step) % all.len()])
}

#[cfg(test)]
#[path = "terms_tests.rs"]
mod tests;
