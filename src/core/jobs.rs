//! The jobs of the agent in the background as a component (COMP-1, COMP-4, ADR 0008): one job at
//! a time in a throwaway session (a recap, a review, a title and front matter, a name, a title of
//! a float), and the components that decide which job comes: the recaps, the reviews and the
//! metadata. The parent asks the agent and does what an answer brings (COMP-7).
use crate::core::app::RecapJob;
use crate::core::meta::{self, Metadata};
use crate::core::recaps::{self, Recaps};
use crate::core::reviews::{self, Reviews};

/// The job of the agent, and the components that wait for it.
#[derive(Default)]
pub struct Jobs {
    /// The job of the agent in the background: one at a time.
    job: Option<RecapJob>,
    recaps: Recaps,
    reviews: Reviews,
    meta: Metadata,
}

/// A message of the jobs.
#[derive(Debug)]
pub enum Msg {
    /// The job starts: its prompt went to the agent.
    Start(Box<RecapJob>),
    /// A part of the answer of the job.
    Text(String),
    /// The turn of the job failed with this error.
    Failed(String),
    /// The turn of the job in the throwaway session `key` ended.
    Ended(String),
    /// The agent went down: its job goes.
    Drop,
    Recaps(recaps::Msg),
    Reviews(reviews::Msg),
    Meta(meta::Msg),
}

/// What the jobs tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The job of the throwaway session `key` ended with its answer.
    Ended {
        key: String,
        job: Box<RecapJob>,
    },
    Recaps(recaps::Out),
    Reviews(reviews::Out),
    Meta(meta::Out),
}

impl Jobs {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Start(job) => self.job = Some(*job),
            Msg::Text(text) => self.job.iter_mut().for_each(|j| j.buf.push_str(&text)),
            Msg::Failed(error) => self
                .job
                .iter_mut()
                .for_each(|j| j.failed = Some(error.clone())),
            Msg::Ended(key) => {
                return self
                    .job
                    .take()
                    .map(|job| Out::Ended {
                        key,
                        job: Box::new(job),
                    })
                    .into_iter()
                    .collect();
            }
            Msg::Drop => self.job = None,
            Msg::Recaps(msg) => {
                return self
                    .recaps
                    .update(msg)
                    .into_iter()
                    .map(Out::Recaps)
                    .collect();
            }
            Msg::Reviews(msg) => {
                return self
                    .reviews
                    .update(msg)
                    .into_iter()
                    .map(Out::Reviews)
                    .collect();
            }
            Msg::Meta(msg) => return self.meta.update(msg).into_iter().map(Out::Meta).collect(),
        }
        Vec::new()
    }

    /// The job of the agent in the background.
    pub fn job(&self) -> Option<&RecapJob> {
        self.job.as_ref()
    }

    /// The agent has no job in the background, and no input of a recap is read.
    pub fn free(&self) -> bool {
        self.job.is_none() && !self.recaps.reads()
    }

    /// The recaps: the ones that wait, and when an automatic one can start.
    pub fn recaps(&self) -> &Recaps {
        &self.recaps
    }

    /// The reviews: the ones that wait, and the one on the screen.
    pub fn reviews(&self) -> &Reviews {
        &self.reviews
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
