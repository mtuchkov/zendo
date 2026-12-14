//! The actions of the root that wait for an answer of the runtime about the checkouts of the
//! forks, by the ticket of their question (FORK-7, FORK-19, HISTORY-12, TICKET-1): the side chats
//! ask the runtime, and the answer comes back with the ticket.
use super::io::Then;
use crate::core::app::Question;

/// The actions that wait for an answer about the checkouts; an answer whose ticket does not wait
/// does nothing (TICKET-1).
#[derive(Debug, Default)]
pub struct Waits {
    /// The ticket of the last question.
    last: u64,
    of: std::collections::BTreeMap<u64, Waiting>,
}

/// An action that waits for an answer about the checkouts.
#[derive(Debug)]
pub enum Waiting {
    /// The fork that `q` asks for in agent session `parent` waits for its number (FORK-7).
    Number {
        parent: usize,
        q: Question,
        scope: String,
    },
    /// The action waits for the look at its checkouts (FORK-19, FORK-21, HISTORY-12).
    Dirty(Then),
}

/// A message of the actions that wait.
#[derive(Debug)]
pub enum WaitMsg {
    /// The action `waiting` waits for the answer to the question `ticket`.
    Wait { ticket: u64, waiting: Waiting },
    /// The answer to the question `ticket` came.
    Answered(u64),
}

impl Waits {
    /// The ticket of the next question: one that no action had.
    pub fn next(&self) -> u64 {
        self.last + 1
    }

    /// An answer gives the action that waited for it, which waits no more.
    pub fn update(&mut self, msg: WaitMsg) -> Option<Waiting> {
        match msg {
            WaitMsg::Wait { ticket, waiting } => {
                self.last = self.last.max(ticket);
                self.of.insert(ticket, waiting);
                None
            }
            WaitMsg::Answered(ticket) => self.of.remove(&ticket),
        }
    }
}
