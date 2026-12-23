//! The shells of the terminals, as the model knows them (docs/zendo/terminal/terminal.md).
use super::{QuitAsk, SESSIONS, TERMINALS, TermCmd, Terminals, agent, shell};
use crate::core::shared::session::QUIT_AGAIN;
use crate::core::shared::session::output::Output;
use std::time::Instant;

impl Terminals {
    /// The slot of the terminal of the fork `zid` while it runs (FORK-20).
    pub fn running_fork(&self, zid: usize) -> Option<usize> {
        self.slot_of_fork(zid).filter(|n| self.running(*n))
    }

    /// The slot that the fork `zid` has, also while its terminal does not run.
    pub fn slot_of_fork(&self, zid: usize) -> Option<usize> {
        self.forks
            .iter()
            .position(|f| *f == Some(zid))
            .map(|k| SESSIONS + TERMINALS + k)
    }

    /// The zendo session id of slot `n`: an agent session, or the fork of a fork slot.
    pub fn zendo_id(&self, n: usize) -> usize {
        n.checked_sub(SESSIONS + TERMINALS)
            .and_then(|k| self.forks.get(k).copied().flatten())
            .unwrap_or(n)
    }

    /// The slot of the terminal of the fork `zid`: its slot, else a slot that never had a fork,
    /// else one whose terminal ended, never the slot that waits for the end of a turn (`held`);
    /// none when all are taken (FORK-20).
    pub(in crate::core::agent::terms_io) fn fork_slot(
        &mut self,
        zid: usize,
        held: Option<usize>,
    ) -> Option<usize> {
        let first = SESSIONS + TERMINALS;
        let ended = |k: &usize| self.slots[first + k].is_none() && Some(first + k) != held;
        let k = self
            .forks
            .iter()
            .position(|f| *f == Some(zid))
            .or_else(|| self.forks.iter().position(Option::is_none))
            .or_else(|| (0..self.forks.len()).find(ended))?;
        self.forks[k] = Some(zid);
        Some(first + k)
    }

    /// Terminal `i` runs a command.
    pub fn busy(&self, i: usize) -> bool {
        self.slot(shell(i)).is_some_and(|slot| slot.fact.busy)
    }

    /// The terminal for a block: `F5` when it does not run a command, then the first `[>]` that
    /// does not, then a new `[>]`; `None` when all five run a command (TERM-1, TERM-4).
    pub fn free_terminal(&self) -> Option<usize> {
        let running = |i: usize| self.running(shell(i));
        (0..TERMINALS)
            .filter(|i| *i == 0 || running(*i))
            .find(|i| !self.busy(*i))
            .or_else(|| (1..TERMINALS).find(|i| !running(*i)))
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21).
    pub(in crate::core::agent::terms_io) fn put(
        &mut self,
        i: usize,
        command: &str,
        run: bool,
        asks: &mut Vec<TermCmd>,
    ) {
        if let Some(slot) = self.slots[shell(i)].as_mut() {
            slot.fact.pending = Some(command.to_string());
            asks.push(TermCmd::Put {
                i,
                command: command.to_string(),
                run,
            });
        }
    }

    /// The text that waits for terminal `i`.
    pub fn pending(&self, i: usize) -> Option<&str> {
        self.slot(shell(i))?.fact.pending.as_deref()
    }

    /// The user views terminal slot `n` (TERM-24).
    pub(in crate::core::agent::terms_io) fn touch(&mut self, n: usize) {
        self.viewed.retain(|m| *m != n);
        self.viewed.insert(0, n);
    }

    /// The result of the last command of slot `n` (TERM-23).
    pub(in crate::core::agent::terms_io) fn result(&self, n: usize) -> Option<Output> {
        self.slot(n).filter(|_| !agent(n))?.fact.result.clone()
    }

    /// The terminals with a result: the one viewed last first, then the others (TERM-24, TERM-28,
    /// TERM-29).
    pub fn results(&self) -> Vec<usize> {
        let rest = (SESSIONS..SESSIONS + TERMINALS).filter(|n| !self.viewed.contains(n));
        self.viewed
            .iter()
            .copied()
            .chain(rest)
            .filter(|n| self.result(*n).is_some())
            .collect()
    }

    /// The quit decides whether a command runs in a terminal: with a terminal that runs, the quit
    /// asks the service once and goes on with its answer. The service answers with a look at each
    /// shell at the ask, so a command that the shell started before the ask counts, as its group
    /// holds the terminal, but a line typed a moment before may not have started yet (TERM-18); the
    /// news that the threads of the terminals tell on their own is no answer, and neither is the
    /// answer to an earlier ask (TICKET-1). The count of the programs that run: zero when no slot
    /// runs (the slots hold the agent sessions and the terminals), else the count at the answer,
    /// also when news of an older look came after it; none while the answer has not come.
    pub(in crate::core::agent::terms_io) fn fresh_for_quit(
        &mut self,
        asks: &mut Vec<TermCmd>,
    ) -> Option<usize> {
        if self.slots.iter().all(Option::is_none) {
            return Some(0);
        }
        if self.quit_ask == QuitAsk::Idle {
            self.quit_ask = QuitAsk::Waits;
            self.asked = self.asked.wrapping_add(1);
            asks.push(TermCmd::Tell { ticket: self.asked });
        }
        match self.quit_ask {
            QuitAsk::Told(n) => Some(n),
            QuitAsk::Idle | QuitAsk::Waits => None,
        }
    }

    /// The service answered the ask of the quit with the ticket `ticket` (`TermCmd::Tell`), and
    /// its facts apply: the answer to the last ask keeps the count of the programs that run.
    pub(in crate::core::agent::terms_io) fn answered(&mut self, ticket: u64) {
        if ticket == self.asked && self.quit_ask != QuitAsk::Idle {
            self.quit_ask = QuitAsk::Told(self.count());
        }
    }

    /// The quit decided with sessions that run (SESSIONS-6, SESSIONS-19): a quit within 5 s of the
    /// question stops each session, and says so; the first one asks, at `now`.
    pub(in crate::core::agent::terms_io) fn quit_again(
        &mut self,
        now: Instant,
        asks: &mut Vec<TermCmd>,
    ) -> bool {
        let again = self
            .quit_asked
            .is_some_and(|t| now.saturating_duration_since(t) < QUIT_AGAIN);
        if again {
            self.stop_all(asks);
        } else {
            self.quit_asked = Some(now);
        }
        again
    }

    /// The quit waits for the facts of the service: it asked, and it did not decide yet.
    pub fn quit_waits(&self) -> bool {
        self.quit_ask != QuitAsk::Idle
    }

    /// The quit decided, or a step called it off: the next one asks for the facts again.
    pub(in crate::core::agent::terms_io) fn forget_ask(&mut self) {
        self.quit_ask = QuitAsk::Idle;
    }
}
