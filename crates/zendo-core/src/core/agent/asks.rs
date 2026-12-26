//! A question for a name, a title or a pasted image that no light model takes: the group asks it in
//! a throwaway session of the agent, where the jobs hold the job of a name or a title until the
//! turn ends; the root only asks the group (NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, CLAUDE-39,
//! COMP-3, COMP-7).
use super::{Agent, Msg, Out};
use crate::core::agent::background_work as work;
use crate::core::agent::connection;
use crate::core::agent::conversation;
use crate::core::shared::TitleJob;
use crate::core::shared::agent::api::Asked;
use crate::core::shared::{At, RECAP_PREFIX};

/// The name of the throwaway session that writes titles.
const TITLE_KEY: &str = "title";

/// The link did not ask `question`, whose words are `prompt`, since no light model answers: a
/// name or a title goes to its throwaway session, and so does an image, which the link gives back
/// only where the agent runs and takes images (CLAUDE-37, CLAUDE-39).
pub(super) fn unasked(g: &mut Agent, question: Asked, prompt: String, at: At, out: &mut Vec<Out>) {
    match question {
        Asked::Name { n, id } => {
            let key = format!("{RECAP_PREFIX}name {}", n + 1);
            let job = work::Msg::name_job(key.clone(), n, id);
            g.ask_throwaway(key, job, prompt, at, out);
        }
        Asked::Title { opened, old } => {
            let key = format!("{RECAP_PREFIX}{TITLE_KEY}");
            let job = work::Msg::title_job(key.clone(), TitleJob { opened, old });
            g.ask_throwaway(key, job, prompt, at, out);
        }
        Asked::Image(path) => {
            let unasked = conversation::Msg::image_unasked(path);
            g.route(Msg::Conversation(unasked), at, out);
        }
    }
}

impl Agent {
    /// The jobs hold the job that `start` starts in the throwaway session `key`, and the agent gets
    /// `prompt` there, with the name model of the link (NAMES-12).
    fn ask_throwaway(
        &mut self,
        key: String,
        start: work::Msg,
        prompt: String,
        at: At,
        out: &mut Vec<Out>,
    ) {
        self.route(Msg::Work(start), at, out);
        let ask = connection::Msg::throwaway(key, prompt, Vec::new());
        self.route(Msg::Connection(ask), at, out);
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
