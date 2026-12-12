//! The commands of the core for the journal of the message board (ADR 0021).

/// Do what the model asks of the journal of the message board, in its order, and read the
/// journal from the place `at` that the model read to (ADR 0021).
pub(super) fn board(dir: &std::path::Path, at: (u64, u64), asks: Vec<crate::core::app::BoardAsk>) -> crate::core::app::BoardNews {
    use crate::core::app::BoardAsk;
    use crate::board::{How, Journal};
    let journal = Journal::at(dir);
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
