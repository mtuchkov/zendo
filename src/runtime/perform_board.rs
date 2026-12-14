//! The commands of the core for the journal of the message board (ADR 0021).

/// A command of the agent group: the commands of the board for its journal.
pub(super) fn agent_group(ask: crate::core::agent::Cmd) -> Vec<crate::core::app::Msg> {
    match ask {
        crate::core::agent::Cmd::Board(command) => vec![news(board(command))],
    }
}

/// The answer of the journal for the board link, which the root and the agent group pass down to
/// it (COMP-6).
pub(super) fn news(news: crate::core::app::BoardNews) -> crate::core::app::Msg {
    let news = crate::core::board_link::Msg::News(news);
    crate::core::app::Msg::AgentGroup(crate::core::agent::Msg::Board(news))
}

/// Do what the model asks of the journal of the message board, in its order, and read the
/// journal from the place `at` that the model read to (ADR 0021).
fn board(command: crate::core::board_link::Cmd) -> crate::core::app::BoardNews {
    use crate::core::app::BoardAsk;
    use crate::board::{How, Journal};
    let crate::core::board_link::Cmd { dir, at, asks, .. } = command;
    let journal = Journal::at(&dir);
    let mut won = Vec::new();
    for ask in asks {
        match ask {
            // The read at the end is the poll.
            BoardAsk::Poll => {}
            BoardAsk::Claim(claims) => {
                let mine = |(session, ids): (usize, Vec<String>)| (session, ids.into_iter().filter(|id| journal.claim(id, session, How::Delivered)).collect::<Vec<_>>());
                won.extend(claims.into_iter().map(mine).filter(|(_, ids)| !ids.is_empty()));
            }
            BoardAsk::Append(events) => drop(journal.append(&events)),
            BoardAsk::Land { session, ids } => journal.land(&ids, session),
            BoardAsk::Unbeat => journal.unbeat(std::process::id()),
        }
    }
    let (file, len) = journal.stamp();
    let reset = file != at.1 || len < at.0;
    let (lines, offset) = journal.read_from(if reset { 0 } else { at.0 });
    crate::core::app::BoardNews { file, offset, reset, lines, won, again: Vec::new() }
}
