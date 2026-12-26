//! The review of a file that the agent wrote (docs/zendo/work.md, WORK-13): a base type, so that
//! the root and the view read it with no type of a child of the agent pillar (step S6).
use chrono::Local;

/// The review of a file: a summary, and the confusing lines (from 0) with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub rel: String,
    pub summary: String,
    pub lines: Vec<(usize, String)>,
    pub at: chrono::DateTime<Local>,
}
