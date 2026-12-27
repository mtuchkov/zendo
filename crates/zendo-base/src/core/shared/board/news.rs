//! What the runtime tells the board link (ADR 0021): a base type, so that the runtime gives the
//! answers of the journal and of its source with no type of a child of the agent pillar (ADR 0043,
//! step S6).
use super::Line;

/// What the runtime tells the board link (COMP-6).
#[derive(Debug)]
pub enum BoardNews {
    /// The source told that the journal changed, or that a process of a post came or went:
    /// `alive` are the posts whose process runs.
    Stirred(Vec<String>),
    /// The new lines of the journal, after the lines that came before them (ADR 0021).
    Events(Vec<Line>),
    /// The journal starts again: a new file after a compaction, or a shorter one. The lines are
    /// all its lines, and the state folds them from the start (ADR 0021).
    Restart(Vec<Line>),
    /// The ask `ticket` is done: the messages that this zendo won for each session, after the
    /// lines that the ask read (TICKET-1).
    Done {
        ticket: u64,
        won: Vec<(usize, Vec<String>)>,
    },
}
