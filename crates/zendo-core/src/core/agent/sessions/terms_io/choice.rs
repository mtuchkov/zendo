//! The choice of a terminal, a part of the terminals (COMP-1, COMP-4; docs/zendo/terminal): which
//! terminal `F5` shows, which one a shell block goes to, and a new one. Its messages and outs are
//! those of the terminals (COMP-5); where a terminal shows, the parent decides (COMP-7).
use super::{Out, TermCmd, Terminals as Terms};
use crate::core::shared::SESSIONS;
use crate::core::shared::session::TERMINALS;
use crate::core::shared::session::agent as agent_slot;
use crate::text::terminal::shell;

impl Terms {
    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open.
    pub(super) fn next_terminal(&self) -> Vec<Out> {
        let shown = self.view.or(self.pane).filter(|n| !agent_slot(*n));
        let open: Vec<usize> = (0..TERMINALS)
            .filter(|i| *i == 0 || self.running(shell(*i)))
            .map(shell)
            .collect();
        let next = shown.map_or(shell(0), |n| ring_step(&open, n, true));
        vec![Out::Open(next - SESSIONS)]
    }

    /// `[+]`: the first `[>]` terminal that does not run, else a line for the status bar.
    pub(super) fn new_terminal(&self) -> Vec<Out> {
        match (1..TERMINALS).find(|i| !self.running(shell(*i))) {
            Some(i) => vec![Out::Open(i)],
            None => vec![Out::Flash(format!(
                "all {} [>] terminals are open",
                TERMINALS - 1
            ))],
        }
    }

    /// A command for the first terminal that does not run one.
    pub(super) fn put_command(&self, command: String, run: bool) -> Vec<Out> {
        match self.free_terminal() {
            Some(i) => vec![Out::Open(i), Out::Then { i, command, run }],
            None => vec![Out::Flash(format!(
                "all {TERMINALS} terminals run a command: wait for one, or stop one"
            ))],
        }
    }

    /// The next or the previous agent session or terminal that runs, from the chat pane.
    pub(super) fn step_in_chat(&self, forward: bool, session: usize) -> Vec<Out> {
        let all: Vec<usize> = (0..SESSIONS + TERMINALS)
            .filter(|n| *n <= SESSIONS || self.running(*n))
            .collect();
        vec![show(ring_step(&all, self.pane.unwrap_or(session), forward))]
    }

    /// The next or the previous one that runs, from the full screen.
    pub(super) fn step_full(&mut self, forward: bool) -> Vec<Out> {
        let Some(now) = self.view else {
            return Vec::new();
        };
        let all: Vec<usize> = (0..SESSIONS + TERMINALS)
            .filter(|n| *n < SESSIONS || self.running(*n))
            .collect();
        let next = ring_step(&all, now, forward);
        if self.pane == Some(now) {
            self.pane = None;
        }
        vec![show(next), Out::ThenFull(next)]
    }

    /// Slot `n` shows on the full screen when it runs.
    pub(super) fn show_full(&mut self, n: usize) {
        self.view = self.running(n).then_some(n);
    }

    /// Slot `n` leaves the full screen; a terminal leaves the chat pane too.
    pub(super) fn leave(&mut self, n: usize) {
        if self.pane == Some(n) {
            self.pane = None;
        }
        self.view = None;
    }

    /// The command that waited for terminal `i` goes into its shell.
    pub(super) fn put_into(&mut self, i: usize, command: &str, run: bool, asks: &mut Vec<TermCmd>) {
        if self.running(shell(i)) {
            self.put(i, command, run, asks);
        }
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
    let step = if forward {
        1
    } else {
        all.len().saturating_sub(1)
    };
    all.iter()
        .position(|n| *n == now)
        .map_or(all.first().copied().unwrap_or(0), |i| {
            all[(i + step) % all.len()]
        })
}

#[cfg(test)]
#[path = "choice_tests.rs"]
mod tests;
