//! What the sessions tell the agent group (COMP-3): what their children tell, as plain data of the
//! base, and what the group decides for them. The agent group routes it to a sibling group or on
//! to the root (COMP-7).
use crate::core::shared::agent::{NamesOut, Pick, SideOut};
use crate::core::shared::board::BoardOut;
use crate::core::shared::session::TermOut;

/// What the sessions tell the agent group.
#[derive(Debug)]
pub enum Out {
    /// What the terminals, the board, the names and the side chats tell.
    Terms(TermOut),
    Board(BoardOut),
    Names(NamesOut),
    Sides(SideOut),
    /// No side chat opened, or no number for a fork was asked, for the reason that the user reads
    /// (ASIDE-6, FORK-9, ASIDE-22).
    Refused(&'static str),
    /// The answer `picks` of the user to the question `request` is for the agent: no fork and no
    /// board asked it.
    Unreplied {
        request: u64,
        picks: Option<Vec<Pick>>,
    },
}

impl Out {
    /// What the board tells, but the reply to a question of the board, which the group took.
    pub(super) fn of_board(o: BoardOut) -> Option<Out> {
        match o {
            BoardOut::Replied => None,
            o => Some(Out::Board(o)),
        }
    }
}
