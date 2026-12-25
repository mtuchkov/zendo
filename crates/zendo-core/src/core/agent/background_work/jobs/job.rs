//! The job of the agent in the background: a recap, a review, a title and front matter, the name
//! of an agent session or the title of a float (ADR 0008).
use crate::core::agent::background_work::meta::Meta;
use crate::core::shared::TitleJob;
use crate::text::fnv;

/// The job of the agent in the background, and its answer so far.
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
    /// The review of the file `rel`, of the text `text` of the model (WORK-13).
    pub fn review(rel: String, text: String) -> RecapJob {
        RecapJob {
            rel,
            hash: fnv::hash(&text),
            text,
            buf: String::new(),
            auto: false,
            failed: None,
            meta: None,
            review: true,
            name: None,
            title: None,
        }
    }

    /// The question of what the file `rel`, of the text `text`, lacks: `meta` (NOTE-22).
    pub fn meta(rel: String, text: String, meta: Meta) -> RecapJob {
        RecapJob {
            rel,
            hash: fnv::hash(&text),
            text,
            auto: true,
            meta: Some(meta),
            ..RecapJob::default()
        }
    }

    /// The job writes a recap: not a review, a title and front matter, a name or a title of a
    /// float.
    pub fn is_recap(&self) -> bool {
        !self.review && self.meta.is_none() && self.name.is_none() && self.title.is_none()
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
