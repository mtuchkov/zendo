//! A question for a name, a title or a pasted image that no light model takes: the group asks it in
//! a throwaway session of the agent, where the jobs hold the job of a name or a title until the
//! turn ends; the root only asks the group (NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, CLAUDE-39,
//! COMP-3, COMP-7).
use super::{Agent, Msg, Out};
use crate::core::agent::jobs::{self, RecapJob};
use crate::core::agent::link::AgentLink;
use crate::core::agent::{images, link, names, titles};
use crate::core::shared::TitleJob;
use crate::core::shared::agent::session_key;
use crate::core::shared::{At, RECAP_PREFIX};

/// The name of the throwaway session that writes titles.
const TITLE_KEY: &str = "title";

/// The link did not ask `question`, whose words are `prompt`, since no light model answers: a
/// name or a title goes to its throwaway session; an image goes to one only where the agent runs
/// and takes images, else it gets no name, as with no way to ask (CLAUDE-37, CLAUDE-39).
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
        link::Question::Image(path) => {
            if g.link.running() && g.link.takes_images() {
                g.route(Msg::Images(images::Msg::Unasked(path)), at, out);
            }
        }
    }
}

/// The check of a name waits, as the link knows: while the naming is off, or while zendo checks the
/// login of the light model, no question for a name is due (PROFILE-14, NAMES-21).
pub(super) fn name_waits(link: &AgentLink, msg: &names::Msg) -> bool {
    (link.naming_off() || link.api_pending()) && matches!(msg, names::Msg::Check { .. })
}

/// The question for a title waits, as the link knows: while the naming is off, none is due
/// (PROFILE-14).
pub(super) fn title_waits(link: &AgentLink, msg: &titles::Msg) -> bool {
    link.naming_off() && matches!(msg, titles::Msg::Typed { .. } | titles::Msg::Next)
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

    /// The question for the name of agent session `n`, whose Claude session is `id`: its prompt
    /// names the messages of the thread of the session and the names that the other sessions
    /// took, `taken`; with no thread, nothing is asked (NAMES-2, NAMES-15, NAMES-16).
    pub(super) fn name_question(
        &mut self,
        (n, id): (usize, String),
        taken: &[String],
        at: At,
    ) -> Vec<Out> {
        let Some(t) = self.threads.get(&session_key(n)) else {
            return Vec::new();
        };
        let prompt = names::NAME_PROMPT
            .replace("{{TAKEN}}", &taken.join(", "))
            .replace("{{MESSAGES}}", &names::conversation(&t.items));
        let mut out = Vec::new();
        self.route(Msg::ask_name(n, id, prompt), at, &mut out);
        out
    }
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
