//! The question for the title of the note of a float, as the titles, the jobs of the agent and the
//! root exchange it: the titles ask it, a job of the agent holds it while a throwaway session
//! answers, and the answer comes back with it (FLOAT-18, FLOAT-19).
use chrono::{DateTime, Local};

/// A question for the title of the note of the float that opened at `opened`. `old`: the title of
/// the agent that the answer replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleJob {
    pub opened: DateTime<Local>,
    pub old: Option<String>,
}
