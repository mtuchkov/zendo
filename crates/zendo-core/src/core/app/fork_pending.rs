//! The actions of the root that wait for an answer of the runtime about the checkouts of the
//! forks, by the ticket of their question (FORK-7, FORK-19, HISTORY-12, TICKET-1): the side chats
//! ask the runtime, and the answer comes back with the ticket.
use super::io::Then;
use crate::core::app::Question;
use std::collections::BTreeMap;

/// The actions that wait for an answer about the checkouts; an answer whose ticket does not wait
/// does nothing (TICKET-1). A question that fails answers with its ticket too (`Told::Failed`), so
/// no action waits for a question that has no answer.
#[derive(Debug, Default)]
pub struct Waits {
    /// The ticket of the last question.
    last: u64,
    of: BTreeMap<u64, Waiting>,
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
    /// The action waits for the answer to a new question.
    Wait(Waiting),
    /// The answer to the question `ticket` came, or the question failed.
    Answered(u64),
}

/// What the actions that wait tell.
#[derive(Debug)]
pub enum WaitOut {
    /// The ticket of the new question: one that no question had before.
    Asked(u64),
    /// The action that waited for the answer, which waits no more.
    Answered(Waiting),
}

impl Waits {
    /// A new question gets its ticket, and an answer gives the action that waited for it, once.
    pub fn update(&mut self, msg: WaitMsg) -> Option<WaitOut> {
        match msg {
            WaitMsg::Wait(waiting) => {
                self.last += 1;
                self.of.insert(self.last, waiting);
                Some(WaitOut::Asked(self.last))
            }
            WaitMsg::Answered(ticket) => self.of.remove(&ticket).map(WaitOut::Answered),
        }
    }
}

#[cfg(test)]
#[path = "fork_pending_tests.rs"]
mod tests;
