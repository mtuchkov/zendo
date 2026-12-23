//! A question for a name or a title that no light model takes: the group asks it in a throwaway
//! session of the agent, and its jobs hold the job until the turn ends; the root only asks the
//! group (NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, COMP-3, COMP-7).
use super::{Agent, Msg, Out};
use crate::core::jobs::{self, RecapJob};
use crate::core::link;
use crate::core::shared::{At, RECAP_PREFIX};
use crate::core::titles::TitleJob;

/// The name of the throwaway session that writes titles.
const TITLE_KEY: &str = "title";

/// The link did not ask `question`, whose words are `prompt`, since no light model answers: a
/// name or a title goes to its throwaway session; an image gets no name, as with no way to ask
/// (CLAUDE-37).
pub(super) fn unasked(
    g: &mut Agent,
    question: link::Question,
    prompt: String,
    at: At,
    out: &mut Vec<Out>,
) {
    match question {
        link::Question::Name { n, id } => {
            let job = RecapJob {
                name: Some((n, id)),
                ..RecapJob::default()
            };
            let key = format!("{RECAP_PREFIX}name {}", n + 1);
            g.ask_throwaway(key, job, prompt, at, out);
        }
        link::Question::Title { opened, old } => {
            let job = RecapJob {
                title: Some(TitleJob { opened, old }),
                ..RecapJob::default()
            };
            let key = format!("{RECAP_PREFIX}{TITLE_KEY}");
            g.ask_throwaway(key, job, prompt, at, out);
        }
        link::Question::Image(_) => {}
    }
}

impl Agent {
    /// The jobs hold `job` of the throwaway session `key`, and the agent gets `prompt` there,
    /// with the name model of the link (NAMES-12).
    fn ask_throwaway(
        &mut self,
        key: String,
        job: RecapJob,
        prompt: String,
        at: At,
        out: &mut Vec<Out>,
    ) {
        let start = jobs::Msg::Start {
            key: key.clone(),
            job: Box::new(job),
        };
        self.route(Msg::Jobs(start), at, out);
        let ask = link::Msg::Throwaway {
            key,
            text: prompt,
            attach: Vec::new(),
        };
        self.route(Msg::Link(ask), at, out);
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
