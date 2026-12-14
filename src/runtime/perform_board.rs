//! The asks of the message board on its journal (ADR 0021): the cursor keeps the place in the
//! journal after the last lines that the board got, does the asks of one batch in their order,
//! reads the journal once after them, and answers each ask with its ticket (COMP-6, TICKET-1).
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use crate::board::{How, Journal};
use crate::core::app::{BoardAsk, Msg};
use crate::core::board_link::{Cmd as Ask, Msg as Link};

/// The claims of one ask that this zendo won, for each session.
pub(super) type Won = Vec<(usize, Vec<String>)>;

/// Does one ask on the journal in a folder: `ask`, or a fake of a test.
pub(super) type Does = Box<dyn FnMut(&Path, BoardAsk) -> Won + Send>;

/// The place in the journal after the lines that the board got: its folder, the id of its file
/// and the offset in it.
type At = (PathBuf, u64, u64);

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

    /// The asks of one batch in their order, then one read of the journal: the messages for the
    /// board link, the new lines first, then the answer of each ask. A batch that panics answers
    /// each of its asks that it failed, with what the board takes twice (`BoardAsk::again`), and
    /// the failure of the command once; the place stays where it was (COMMAND-2, FAIL-1).
    pub(super) fn batch(&mut self, asks: Vec<Ask>) -> Vec<Msg> {
        let Some(first) = asks.first() else {
            return Vec::new();
        };
        let named =
            crate::core::app::Cmd::AgentGroup(crate::core::agent::Cmd::Board(first.clone()));
        let failed: Vec<Msg> = asks
            .iter()
            .map(|a| {
                link(Link::Failed {
                    ticket: a.ticket,
                    again: a.ask.again(),
                })
            })
            .collect();
        match catch_unwind(AssertUnwindSafe(|| self.run(asks))) {
            Ok(messages) => messages,
            Err(panic) => failed
                .into_iter()
                .chain([super::guard::failure(&named, panic.as_ref())])
                .collect(),
        }
    }

    fn run(&mut self, asks: Vec<Ask>) -> Vec<Msg> {
        let dir = asks.last().map(|a| a.dir.clone()).unwrap_or_default();
        let done: Vec<Msg> = asks
            .into_iter()
            .map(|a| {
                link(Link::Done {
                    ticket: a.ticket,
                    won: (self.does)(&a.dir, a.ask),
                })
            })
            .collect();
        read(&mut self.at, dir)
            .map(link)
            .into_iter()
            .chain(done)
            .collect()
    }
}

/// The lines of the journal in `dir` after the place `at`: all its lines when it is a new file,
/// a shorter one or another folder, which starts the journal again (ADR 0021); none when nothing
/// is new. The place moves after the lines.
fn read(at: &mut Option<At>, dir: PathBuf) -> Option<Link> {
    let journal = Journal::at(&dir);
    let (file, len) = journal.stamp();
    let from = at
        .as_ref()
        .filter(|(at, id, offset)| *at == dir && *id == file && *offset <= len)
        .map(|(_, _, offset)| *offset);
    let (lines, offset) = journal.read_from(from.unwrap_or(0));
    *at = Some((dir, file, offset));
    match from {
        None => Some(Link::Restart(lines)),
        Some(_) if lines.is_empty() => None,
        Some(_) => Some(Link::Events(lines)),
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
            journal.unbeat(std::process::id());
            Vec::new()
        }
    }
}

/// The message of the board link, which the root and the agent group pass down to it (COMP-6).
fn link(msg: Link) -> Msg {
    Msg::AgentGroup(crate::core::agent::Msg::Board(msg))
}
