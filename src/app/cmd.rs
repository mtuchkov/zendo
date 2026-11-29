//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::*;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Write the text of the saved state to `.zendo/db.json`.
    SaveState(String),
}

impl Cmd {
    /// Whether the order of this command among the commands of its kind counts: two writes of
    /// one file end in the order in which the core asked for them.
    pub fn in_order(&self) -> bool {
        match self {
            Cmd::SaveState(_) => true,
        }
    }
}

impl App {
    /// The saved state changed: the runtime writes it.
    pub(crate) fn save_state(&mut self) {
        self.out.push(Cmd::SaveState(self.state.text()));
    }
}
