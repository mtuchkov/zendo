//! A question for a name, a title or a pasted image that no light model takes: the group asks it in
//! a throwaway session of the agent, where the jobs hold the job of a name or a title until the
//! turn ends; the root only asks the group (NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, CLAUDE-39,
//! COMP-3, COMP-7).
use super::{Agent, ChatMsg, Cmd, Msg, Out};
use crate::core::jobs::{self, RecapJob};
use crate::core::link::AgentLink;
use crate::core::shared::TitleJob;
use crate::core::shared::{At, RECAP_PREFIX};
use crate::core::{images, link, names, titles};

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

/// What the link tells (`Agent::link_said`).
pub(super) fn link_said(g: &mut Agent, o: link::Out, at: At, out: &mut Vec<Out>) {
    g.link_said(o, at, out);
}

/// What the image names tell (`Agent::image_said`).
pub(super) fn image_said(g: &mut Agent, o: images::Out, at: At, out: &mut Vec<Out>) {
    g.image_said(o, at, out);
}

impl Agent {
    /// What the link tells: a command goes up as a command of the group, the search for the light
    /// models with the commands of the root (COMP-6); the answer for the name of a pasted image goes
    /// to the image names (CLAUDE-37); a question that no light model took goes to a throwaway
    /// session (NAMES-16).
    fn link_said(&mut self, o: link::Out, at: At, out: &mut Vec<Out>) {
        match o {
            link::Out::Flash(text) => out.push(Out::Flash(text)),
            link::Out::Cmd(cmd) => out.push(Out::LinkAsk(Cmd::Link(cmd))),
            link::Out::Find(find) => out.push(Out::Ask(Cmd::Link(link::Cmd::FindApi(find)))),
            link::Out::Hints(api) => out.push(Out::Hints(api)),
            link::Out::Light { api, checking } => out.push(Out::Light { api, checking }),
            link::Out::Unasked { question, prompt } => unasked(self, question, prompt, at, out),
            link::Out::Named { n, id, answer } => out.push(Out::Named { n, id, answer }),
            link::Out::Titled {
                opened,
                old,
                answer,
            } => out.push(Out::Titled {
                opened,
                old,
                answer,
            }),
            link::Out::ImageAnswer { path, answer } => {
                self.route(Msg::Images(images::Msg::Answer { path, answer }), at, out)
            }
            // The jobs start a recap only while the agent is up (WORK-9).
            link::Out::Up(up) => self.route(Msg::Jobs(jobs::Msg::AgentUp(up)), at, out),
        }
    }

    /// What the image names tell: the link asks the light model or a throwaway session of the
    /// agent, where it sets the name model first (NAMES-12), and forgets the session; a name labels
    /// the chip of the image in the chat input (CLAUDE-37 to CLAUDE-39).
    fn image_said(&mut self, o: images::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::images::{IMAGE_PROMPT, Out as Images};
        use crate::core::shared::agent::{Attachment, Cmd};
        let send = |cmd| Msg::Link(link::Msg::Send(cmd));
        match o {
            // With the naming off, nothing names an image (PROFILE-14).
            Images::AskApi(_) if self.link.naming_off() => {}
            Images::AskApi(path) => {
                let question = link::Question::Image(path.clone());
                self.route(
                    Msg::Link(link::Msg::AskApi {
                        question,
                        prompt: IMAGE_PROMPT.into(),
                        image: Some(path),
                    }),
                    at,
                    out,
                );
            }
            Images::Ask { key, path } => {
                let attach = vec![Attachment::Image(path)];
                self.route(
                    Msg::Link(link::Msg::Throwaway {
                        key,
                        text: IMAGE_PROMPT.into(),
                        attach,
                    }),
                    at,
                    out,
                );
            }
            Images::Forget(key) => self.route(send(Cmd::Forget { key }), at, out),
            Images::Named { path, name } => {
                self.chat_msg(ChatMsg::LabelImage { path, name }, at, out)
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
}

#[cfg(test)]
#[path = "asks_tests.rs"]
mod tests;
