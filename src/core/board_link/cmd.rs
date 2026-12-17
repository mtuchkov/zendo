//! What the board asks of the runtime: one command for each ask of the journal.
use crate::core::shared::board::Event;
use std::path::PathBuf;

/// A command of the board for the runtime: one ask of the journal in `dir`, with its ticket. The
/// journal worker of the runtime keeps the place in the journal, and answers the ask with its
/// ticket after the new lines of the journal (COMP-6, TICKET-1, ADR 0021).
#[derive(Clone, Debug)]
pub struct Cmd {
    pub dir: PathBuf,
    pub ticket: u64,
    pub ask: BoardAsk,
}

/// One thing that the model asks of the journal. The runtime does the asks in their order, under
/// the lock of the journal where it counts (BOARD-28).
#[derive(Clone, Debug)]
pub enum BoardAsk {
    /// Read the new lines of the journal: its source told that it changed.
    Poll,
    /// Claim each message for its session; only one zendo wins a message.
    Claim(Vec<(usize, Vec<String>)>),
    Append(Vec<Event>),
    /// The messages that the session took land: its turn ended (BOARD-9).
    Land {
        session: usize,
        ids: Vec<String>,
    },
    /// zendo quits: no heartbeat stays behind.
    Unbeat,
}

/// What a command of the board that failed with no answer asked, and the board takes twice with
/// the effect of one time: the answer of the failure gives it back, and it goes again. The first
/// choice of a task wins (`State::apply`), and a message lands once in the set of the landed
/// ones. A post or the end of a thread written twice has an effect twice, and a claim comes
/// again from the journal by itself: they do not go again.
#[derive(Clone, Debug, PartialEq)]
pub enum Again {
    /// The choices of the user for tasks without a target (BOARD-10).
    Choices(Vec<Event>),
    Land {
        session: usize,
        ids: Vec<String>,
    },
}

impl Again {
    pub fn ask(self) -> BoardAsk {
        match self {
            Again::Choices(events) => BoardAsk::Append(events),
            Again::Land { session, ids } => BoardAsk::Land { session, ids },
        }
    }
}

impl BoardAsk {
    /// The part of the ask that goes again after a command that failed with no answer.
    pub fn again(&self) -> Option<Again> {
        match self {
            BoardAsk::Land { session, ids } => Some(Again::Land {
                session: *session,
                ids: ids.clone(),
            }),
            BoardAsk::Append(events) => {
                let choices: Vec<Event> = events
                    .iter()
                    .filter(|event| matches!(event, Event::Choice { .. }))
                    .cloned()
                    .collect();
                (!choices.is_empty()).then_some(Again::Choices(choices))
            }
            BoardAsk::Poll | BoardAsk::Claim(_) | BoardAsk::Unbeat => None,
        }
    }
}
