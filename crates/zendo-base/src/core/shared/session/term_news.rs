//! What the runtime tells the terminals (docs/zendo/sessions.md, docs/zendo/terminal): a base type,
//! so that the runtime and the groups of the agent read it with no type of a child (ADR 0043, step
//! S6).
use super::{News, Snap};

/// What the runtime tells the terminals (COMP-6).
#[derive(Clone, Debug)]
pub enum TermNews {
    /// What is new in the terminals: their facts, the ones that ended, the turns and the commands
    /// that ended, and the messages of Claude Code.
    Terms(Box<News>),
    /// The answer to `TermCmd::Tell` with its `ticket`: the facts of the terminals with a look at
    /// each shell at the ask, and what else is new (TERM-18).
    Told { ticket: u64, news: Box<News> },
    /// The screens of the terminals that changed.
    Screens(Vec<(usize, Snap)>),
    /// The program of slot `n` did not start, with the error of the system (COMMAND-2).
    Failed { n: usize, error: String },
}
