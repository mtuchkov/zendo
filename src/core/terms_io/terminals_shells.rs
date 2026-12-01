//! The shells of the terminals, as the model knows them (docs/zendo/terminal/terminal.md).
use super::*;
use crate::session::output::Output;

impl Terminals {
    /// Terminal `i` runs a command.
    pub fn busy(&self, i: usize) -> bool {
        self.slot(shell(i)).is_some_and(|slot| slot.fact.busy)
    }

    /// The terminal for a block: `F5` when it does not run a command, then the first `[>]` that
    /// does not, then a new `[>]`; `None` when all five run a command (TERM-1, TERM-4).
    pub fn free_terminal(&self) -> Option<usize> {
        let running = |i: usize| self.running(shell(i));
        (0..TERMINALS).filter(|i| *i == 0 || running(*i)).find(|i| !self.busy(*i)).or_else(|| (1..TERMINALS).find(|i| !running(*i)))
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21).
    pub(in crate::core::terms_io) fn put(&mut self, i: usize, command: &str, run: bool, asks: &mut Vec<TermCmd>) {
        if let Some(slot) = self.slots[shell(i)].as_mut() {
            slot.fact.pending = Some(command.to_string());
            asks.push(TermCmd::Put { i, command: command.to_string(), run });
        }
    }

    /// The text that waits for terminal `i`.
    pub fn pending(&self, i: usize) -> Option<&str> {
        self.slot(shell(i))?.fact.pending.as_deref()
    }

    /// The user views terminal slot `n` (TERM-24).
    pub(in crate::core::terms_io) fn touch(&mut self, n: usize) {
        self.viewed.retain(|m| *m != n);
        self.viewed.insert(0, n);
    }

    /// The result of the last command of slot `n` (TERM-23).
    pub fn result(&self, n: usize) -> Option<Output> {
        self.slot(n).filter(|_| n >= SESSIONS)?.fact.result.clone()
    }

    /// The terminals with a result: the one viewed last first, then the others (TERM-24, TERM-28,
    /// TERM-29).
    pub fn results(&self) -> Vec<usize> {
        let rest = (SESSIONS..SLOTS).filter(|n| !self.viewed.contains(n));
        self.viewed.iter().copied().chain(rest).filter(|n| self.result(*n).is_some()).collect()
    }

    /// The quit decides whether a command runs in a terminal. The facts of the model can be a
    /// quarter of a second old, and a command that started a moment ago counts: with a terminal
    /// that runs, the quit asks the service once and goes on with its answer. True when the
    /// facts are of now.
    pub(crate) fn fresh_for_quit(&mut self, asks: &mut Vec<TermCmd>) -> bool {
        if self.slots.iter().all(Option::is_none) {
            return true;
        }
        if self.told.is_none() {
            self.told = Some(false);
            asks.push(TermCmd::Tell);
        }
        self.told == Some(true)
    }

    /// The quit decided: the next one asks for the facts again.
    pub(in crate::core::terms_io) fn quit_decided(&mut self) {
        self.told = None;
    }

    /// What the runtime told in one tick: messages of Claude Code, and slots that ended.
    #[cfg(test)]
    pub(crate) fn tick_told(&mut self, messages: Vec<(usize, crate::session::Message)>, ended: Vec<usize>) {
        self.messages.extend(messages);
        self.ended.extend(ended);
    }
}
