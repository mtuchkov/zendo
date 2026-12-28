//! The notice of the quit for the services (WRITE-46, WRITE-47): the programs of the terminals get
//! their hang-up and are killed after `STOP_LIMIT`, the language servers get their stop, and the
//! journal of the board ends after its asks; the loop asks how many still stop.
use super::Services;
use crate::runtime::agent::board_worker::JournalWorker;
use crate::runtime::sink::Sink;
use std::time::{Duration, Instant};
use zendo_core::core::shared::board::Cmd as BoardCmd;

/// The time that a program of a terminal has to end after the hang-up of the quit (WRITE-47).
pub const STOP_LIMIT: Duration = Duration::from_secs(2);

impl Services {
    /// At the exit: the programs of the terminals end by `until`, the end of the limit of the
    /// exit (S81-53), the log of the actions is written (TELEM-9), and then the asks of the
    /// board are done (BOARD-22): the journal worker goes on beside the telemetry, and a lock of
    /// the journal that a peer holds does not take the time of its last write. An ask of the
    /// board that still runs at the limit is what the exit gives up (WRITE-7).
    pub fn finish(&mut self, until: Instant) -> Option<&'static str> {
        self.terms.finish(until);
        // The language servers get their stop and take no time of the exit.
        self.servers.finish();
        self.telemetry.finish_until(until);
        let board = self
            .journal
            .as_mut()
            .is_some_and(|journal| !journal.finish(until));
        board.then_some("a command")
    }

    /// The notice of the quit: the programs of the terminals get their hang-up, the language
    /// servers their stop, and the journal of the board takes no new ask (WRITE-46).
    pub fn quit(&mut self) {
        self.terms.stop_all();
        self.servers.finish();
        if let Some(journal) = self.journal.as_mut() {
            journal.close();
        }
        self.kill_at = Some(Instant::now() + STOP_LIMIT);
    }

    /// The programs and works that still stop at `now` after the notice of the quit: a program of
    /// a terminal that did not end within `STOP_LIMIT` is killed, and an ask of the board that
    /// still runs then holds the quit no more: the end of the exit gives it up (WRITE-46,
    /// WRITE-47, WRITE-50).
    pub fn stopping(&mut self, now: Instant) -> usize {
        let over = self.kill_at.is_some_and(|at| now >= at);
        if over {
            self.terms.kill_left();
        }
        let journal = !over && self.journal.as_mut().is_some_and(JournalWorker::running);
        self.terms.stopping() + usize::from(journal)
    }

    /// An ask of the board goes to the journal, which starts with its first ask; after the notice
    /// of the quit no journal starts, as nothing would close it (WRITE-46).
    pub(super) fn board(&mut self, ask: BoardCmd) {
        if self.journal.is_none() && self.kill_at.is_none() {
            self.journal = Some(JournalWorker::start(Sink::new(&self.queue)));
        }
        if let Some(journal) = &self.journal {
            journal.ask(ask);
        }
    }
}

#[cfg(test)]
#[path = "services_quit_tests.rs"]
mod tests;
