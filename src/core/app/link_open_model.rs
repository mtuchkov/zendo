//! The model of the search of a link that waits for its answer (LINK-8, TICKET-1): the root asks
//! and opens with it (`link_open.rs`).
use crate::core::app::*;

/// Where the user is: the agent session and the document on the screen.
pub type Here = (usize, Option<PathBuf>);

/// The search of a link that waits for its answer: only the answer of the latest search counts,
/// and only while the user is where the search was asked (LINK-8, TICKET-1).
#[derive(Debug, Default)]
pub struct LinkWait {
    latest: Latest<Option<Here>>,
}

/// A message of the search that waits.
#[derive(Debug)]
pub enum WaitMsg {
    /// A search is asked for, here.
    Ask(Here),
    /// The answer of the search with this ticket came, and the user is here now.
    Answer(Ticket, Here),
}

/// What the search that waits tells.
#[derive(Debug, PartialEq, Eq)]
pub enum WaitOut {
    /// The ticket of the new search, and the ticket of the search that it replaces, which is
    /// cancelled (TICKET-6).
    Ticket(Ticket, Option<Ticket>),
    /// The answer counts: it is of the latest search, and the user did not go elsewhere.
    Counts(bool),
}

impl LinkWait {
    pub fn update(&mut self, msg: WaitMsg) -> WaitOut {
        match msg {
            WaitMsg::Ask(here) => {
                let (ticket, replaced) = self.latest.start();
                *self.latest.edit() = Some(here);
                WaitOut::Ticket(ticket, replaced)
            }
            WaitMsg::Answer(ticket, here) => {
                let asked = self.latest.value().clone();
                WaitOut::Counts(self.latest.resolve(ticket, None) && asked == Some(here))
            }
        }
    }
}

#[cfg(test)]
#[path = "link_open_model_tests.rs"]
mod tests;
