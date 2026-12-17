//! The asks of the message board on its journal (ADR 0021): the cursor keeps the place in the
//! journal after the last lines that the board got, does the asks of one batch in their order,
//! reads the journal once after them, and answers each ask with its ticket (COMP-6, TICKET-1).
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use crate::board::{Journal, Place};
use crate::core::app;
use crate::core::app::{BoardAsk, Msg};
use crate::core::board_link::{Cmd as Ask, Msg as Link};
use crate::core::shared::board::How;
use std::process;

/// The claims of one ask that this zendo won, for each session.
pub(super) type Won = Vec<(usize, Vec<String>)>;

/// Does one ask on the journal in a folder: `ask`, or a fake of a test.
pub(super) type Does = Box<dyn FnMut(&Path, BoardAsk) -> Won + Send>;

/// The answers of one batch: the messages of the board link, and the failure of the guard when
/// the batch panicked, which goes after them (COMMAND-10).
pub(super) type Batch = (Vec<Link>, Option<Msg>);

/// The place in the journal after the lines that the board got, and its folder.
type At = (PathBuf, Place);

/// The place in the journal, and how the asks are done. None: the board got no line yet.
pub(super) struct Cursor {
    at: Option<At>,
    does: Does,
}

impl Default for Cursor {
    fn default() -> Self {
        Self::with(Box::new(ask))
    }
}

impl Cursor {
    pub(super) fn with(does: Does) -> Self {
        Self { at: None, does }
    }

    /// The asks of one batch in their order, then one read of the journal: the messages of the
    /// board link, the new lines first, then the answer of each ask, which the sink of the board
    /// wraps (ADR 0043, COMP-6). A batch that panics answers each of its asks that
    /// it failed, with what the board takes twice (`BoardAsk::again`), and the failure of the
    /// command once, which the guard gives (COMMAND-10); the place stays where it was (COMMAND-2,
    /// FAIL-1).
    pub(super) fn batch(&mut self, asks: Vec<Ask>) -> Batch {
        let Some(first) = asks.first() else {
            return (Vec::new(), None);
        };
        let named = app::Cmd::agent(first.clone());
        let failed: Vec<Link> = asks
            .iter()
            .map(|a| Link::Failed {
                ticket: a.ticket,
                again: a.ask.again(),
            })
            .collect();
        match catch_unwind(AssertUnwindSafe(|| self.run(asks))) {
            Ok(links) => (links, None),
            Err(panic) => (failed, Some(super::guard::failure(&named, panic.as_ref()))),
        }
    }

    /// The asks of one batch, then one read of the journal: the messages of the board link only
    /// (ADR 0043, COMP-6).
    fn run(&mut self, asks: Vec<Ask>) -> Vec<Link> {
        let dir = asks.last().map(|a| a.dir.clone()).unwrap_or_default();
        let done: Vec<Link> = asks
            .into_iter()
            .map(|a| Link::Done {
                ticket: a.ticket,
                won: (self.does)(&a.dir, a.ask),
            })
            .collect();
        read(&mut self.at, dir).into_iter().chain(done).collect()
    }
}

/// The lines of the journal in `dir` after the place `at`, from one open file: all its lines
/// when it is a new file, a shorter one or another folder, which starts the journal again
/// (ADR 0021); none when nothing is new. The place moves after the lines.
fn read(at: &mut Option<At>, dir: PathBuf) -> Option<Link> {
    let since = at
        .take()
        .filter(|(at, _)| *at == dir)
        .map(|(_, place)| place);
    let (place, restart, lines) = Journal::at(&dir).read_since(since);
    *at = Some((dir, place));
    match () {
        () if restart => Some(Link::Restart(lines)),
        () if lines.is_empty() => None,
        () => Some(Link::Events(lines)),
    }
}

/// Does one ask on the journal: the read after the batch is the poll; a claim gives the
/// messages that this zendo won (BOARD-1, BOARD-28).
pub(super) fn ask(dir: &Path, ask: BoardAsk) -> Won {
    let journal = Journal::at(dir);
    match ask {
        BoardAsk::Poll => Vec::new(),
        BoardAsk::Claim(claims) => {
            let mine = |(session, ids): (usize, Vec<String>)| {
                (
                    session,
                    ids.into_iter()
                        .filter(|id| journal.claim(id, session, How::Delivered))
                        .collect::<Vec<_>>(),
                )
            };
            claims
                .into_iter()
                .map(mine)
                .filter(|(_, ids)| !ids.is_empty())
                .collect()
        }
        BoardAsk::Append(events) => {
            drop(journal.append(&events));
            Vec::new()
        }
        BoardAsk::Land { session, ids } => {
            journal.land(&ids, session);
            Vec::new()
        }
        BoardAsk::Unbeat => {
            journal.unbeat(process::id());
            Vec::new()
        }
    }
}

#[cfg(test)]
#[path = "perform_board_tests.rs"]
mod tests;
