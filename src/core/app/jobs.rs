//! The jobs of the agent in the background: recaps, titles, reviews.

use crate::core::meta::Meta;
pub use crate::core::recaps::{AUTO_PER_HOUR, AUTO_REST, IDLE};
use crate::core::titles::TitleJob;

#[derive(Clone, Debug, Default)]
pub struct RecapJob {
    pub rel: String,
    pub hash: String,
    pub text: String,
    pub buf: String,
    pub auto: bool,
    pub failed: Option<String>,
    /// Not a recap: a title and front matter for the file.
    pub meta: Option<Meta>,
    /// Not a recap: the confusing lines of the file.
    pub review: bool,
    /// Not a recap: the name of an agent session and its session ID (NAMES-1).
    pub name: Option<(usize, String)>,
    /// Not a recap: the title of the note of a float (FLOAT-18, FLOAT-19).
    pub title: Option<TitleJob>,
}

impl RecapJob {
    /// The job writes a recap: not a review, a title and front matter, a name or a title of a
    /// float.
    pub fn is_recap(&self) -> bool {
        !self.review && self.meta.is_none() && self.name.is_none() && self.title.is_none()
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
