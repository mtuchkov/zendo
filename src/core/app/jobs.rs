//! Visits that count as work, and the jobs of the agent in the background: recaps, titles, reviews.
use super::*;

/// One stay on a note. It counts as work after an edit or enough scrolls and clicks.
#[derive(Clone, Debug)]
pub struct Visit {
    pub path: PathBuf,
    pub interactions: u32,
    pub edited: bool,
}

/// Scrolls and clicks that make a visit count, when there is no edit.
pub const ENGAGED: u32 = 12;
pub use crate::core::recaps::{AUTO_PER_HOUR, AUTO_REST, IDLE};

#[derive(Clone, Debug, Default)]
pub struct RecapJob {
    pub rel: String,
    pub hash: String,
    pub text: String,
    pub buf: String,
    pub auto: bool,
    pub failed: Option<String>,
    /// Not a recap: a title and front matter for the file.
    pub meta: Option<crate::core::meta::Meta>,
    /// Not a recap: the confusing lines of the file.
    pub review: bool,
    /// Not a recap: the name of an agent session and its session ID (NAMES-1).
    pub name: Option<(usize, String)>,
    /// Not a recap: the title of the note of a float (FLOAT-18, FLOAT-19).
    pub title: Option<crate::core::titles::TitleJob>,
}
