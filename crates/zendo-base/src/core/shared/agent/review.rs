//! The review of a file that the agent wrote (docs/zendo/work.md, WORK-13): a base type, so that
//! the root and the view read it with no type of a child of the agent pillar (step S6).
use chrono::Local;
use std::collections::VecDeque;

/// The review of a file: a summary, and the confusing lines (from 0) with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub rel: String,
    pub summary: String,
    pub lines: Vec<(usize, String)>,
    pub at: chrono::DateTime<Local>,
}

/// What the screen draws of the reviews (WORK-13, VIEW-1): the review that shows, and the files
/// whose reviews wait for the agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewsView<'a> {
    pub shown: Option<&'a Review>,
    pub waiting: &'a VecDeque<String>,
}

impl ReviewsView<'_> {
    /// A review of the file `rel` waits for the agent.
    pub fn waits(&self, rel: &str) -> bool {
        self.waiting.iter().any(|r| r == rel)
    }
}

/// What the screen draws of the jobs of the agent in the background (WORK-9, WORK-13, VIEW-1): the
/// file whose recap the job writes, the file that the job reads for its review, and the reviews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobsView<'a> {
    pub recap: Option<&'a str>,
    pub review: Option<&'a str>,
    pub reviews: ReviewsView<'a>,
}
