//! The sources of events that the core listens to now (chapter 10 of the zendo book): a pure
//! function of the model. The runtime starts the source of a new subscription, stops the one
//! of a subscription that is gone, and the sources push their events as messages: the core
//! does not poll (SUB-1, SUB-2, SUB-3).
use super::*;

/// One source of events. Its kind is its identity (SUB-4); what it holds tells the source what
/// to watch, and can change while the source runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    /// The facts of the disk beside the documents: the source looks once a second, and tells
    /// when what it sees is different.
    Disk(crate::docs::disk::Look),
    /// The scans of the process tree, once a second, with the groups whose end the model waits
    /// for (ADR 0023).
    Procs(Vec<u32>),
    /// The screen of the terminal in slot `n`, while it shows: a snapshot comes when the
    /// program prints.
    Pty(usize),
    /// The journal of the message board and the processes of its posts; the source also writes
    /// the heartbeat of this zendo.
    Board(BoardWatch),
    /// The files of the open tree: the source does the scan again from time to time, and tells
    /// when the result is different.
    Tree(crate::docs::tree::Scan),
}

impl App {
    /// What the core listens to now.
    pub fn subscriptions(&self) -> Vec<Sub> {
        let disk = Sub::Disk(self.look(self.branch_paths()));
        let screens = self.agent.cli.shown().map(Sub::Pty);
        let tree = self.docs.files.tree_watched().filter(|_| self.state.tree).cloned().map(Sub::Tree);
        std::iter::once(disk).chain(self.background_sub()).chain(self.board_sub()).chain(tree).chain(screens).collect()
    }
}


