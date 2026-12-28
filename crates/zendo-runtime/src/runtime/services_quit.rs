//! The commands of the quit for the services (WRITE-46, WRITE-47, WRITE-50): at the notice the
//! programs of the terminals get their hang-up and the journal of the board takes no new ask; at the
//! kill, which the core asks after its limit, what is left of the programs is killed and the ask of
//! the board is waited for no longer. The loop asks how many still stop.
use super::Services;
use crate::core::app::leaving_group::QuitCmd;
use crate::runtime::agent::board_worker::JournalWorker;
use crate::runtime::sink::Sink;
use std::time::Instant;
use zendo_core::core::shared::board::Cmd as BoardCmd;

/// Where the quit is for the services.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    /// No notice yet.
    Runs,
    /// The notice came: the services stop.
    Noticed,
    /// The kill came: what still stops is no more waited for.
    Killed,
}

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

    /// A command of the quit, as the core decided it. The notice: the programs of the terminals
    /// get their hang-up, and the journal of the board takes no new ask; the language servers and
    /// the sources stop with the subscriptions that the core ends with it (WRITE-46, SUB-2). The
    /// kill: what is left of the programs is killed, and the ask of the board holds the quit no
    /// more, which the end of the exit gives up (WRITE-47, WRITE-50).
    pub fn quit(&mut self, cmd: QuitCmd) {
        match cmd {
            QuitCmd::Notice => {
                self.terms.stop_all();
                if let Some(journal) = self.journal.as_mut() {
                    journal.close();
                }
                self.stop = Stop::Noticed;
            }
            QuitCmd::Kill => {
                self.terms.kill_left();
                self.stop = Stop::Killed;
            }
        }
    }

    /// The programs and works that still stop after the notice of the quit, a fact for the core;
    /// none before the notice (WRITE-46).
    pub fn stopping(&mut self) -> Option<usize> {
        let journal =
            self.stop == Stop::Noticed && self.journal.as_mut().is_some_and(JournalWorker::running);
        (self.stop != Stop::Runs).then(|| self.terms.stopping() + usize::from(journal))
    }

    /// An ask of the board goes to the journal, which starts with its first ask; after the notice
    /// of the quit no journal starts, as nothing would close it (WRITE-46).
    pub(super) fn board(&mut self, ask: BoardCmd) {
        if self.journal.is_none() && self.stop == Stop::Runs {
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
