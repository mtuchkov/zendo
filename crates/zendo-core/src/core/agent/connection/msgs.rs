//! The messages that the agent group gives the connection, built here, so that the group names no
//! message of the link or of the log (COMP-5); and the news of the runtime for the link (COMP-6).
use super::Msg;
use super::agent_log;
use super::link::{self, Need};
use crate::core::shared::LogFailure;
use crate::core::shared::agent::api::{Api, Asked};
use crate::core::shared::agent::{self, Attachment, Launch};
use crate::core::shared::profile::Kind;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the runtime tells the connection: the light models, the check of the login, an answer.
#[derive(Debug, PartialEq, Eq)]
pub struct News(link::News);

impl News {
    /// The runtime found the light model `names` that names, and `hints` of the key hints.
    pub(in crate::core::agent) fn light_found(names: Option<Api>, hints: Option<Api>) -> News {
        News(link::News::ApiFound { names, hints })
    }

    /// The runtime checked the login of the light model: `api` answers, or none (NAMES-21).
    pub(in crate::core::agent) fn light_checked(api: Option<Api>) -> News {
        News(link::News::ApiChecked(api))
    }

    /// The answer of the light model to `question`, or its error.
    pub(in crate::core::agent) fn light_answer(
        question: Asked,
        result: Result<String, String>,
    ) -> News {
        News(link::News::Answer { question, result })
    }

    /// The message of the link that the news is.
    pub(super) fn into_link(self) -> link::Msg {
        link::Msg::News(self.0)
    }
}

impl Msg {
    /// Send the command `cmd` to the agent while it runs (ADR 0008).
    pub(in crate::core::agent) fn send(cmd: agent::Cmd) -> Msg {
        Msg::Link(link::Msg::Send(cmd))
    }

    /// Start the agent; the link drops the start while the agent runs (ZENDO-2).
    pub(in crate::core::agent) fn start(s: Launch) -> Msg {
        let Launch {
            command,
            env,
            root,
            log,
        } = s;
        Msg::Link(link::Msg::Start {
            command,
            env,
            root,
            log,
        })
    }

    /// Start the agent where no light model answers, or where its check is not over (NAMES-16);
    /// with `titles`, also where none is checked and the agent is not down (FLOAT-18, FLOAT-19).
    pub(in crate::core::agent) fn start_without_api(s: Launch, titles: bool) -> Msg {
        let Launch {
            command,
            env,
            root,
            log,
        } = s;
        let when = if titles { Need::Titles } else { Need::NoApi };
        Msg::Link(link::Msg::StartFor {
            when,
            command,
            env,
            root,
            log,
        })
    }

    /// Ask the light model `question` with `prompt` and the image at `image`; where none answers,
    /// the question comes back unasked (NAMES-15, NAMES-16).
    pub(in crate::core::agent) fn ask_light(
        question: Asked,
        prompt: String,
        image: Option<PathBuf>,
    ) -> Msg {
        Msg::Link(link::Msg::AskApi {
            question,
            prompt,
            image,
        })
    }

    /// Ask the agent `text` with `attach` in the throwaway session `key`, with the name model of
    /// the link (NAMES-12, NAMES-16, CLAUDE-39).
    pub(in crate::core::agent) fn throwaway(
        key: String,
        text: String,
        attach: Vec<Attachment>,
    ) -> Msg {
        Msg::Link(link::Msg::Throwaway { key, text, attach })
    }

    /// The agent process went down, for the reason `why`.
    pub(in crate::core::agent) fn down(why: String) -> Msg {
        Msg::Link(link::Msg::Down(why))
    }

    /// The agent told its name, whether it takes images and whether it forks a session.
    pub(in crate::core::agent) fn ready(name: String, images: bool, fork: bool) -> Msg {
        Msg::Link(link::Msg::Ready { name, images, fork })
    }

    /// What the agent announced about the messages during a turn (INTER-1, CLAUDE-78).
    pub(in crate::core::agent) fn steering(zendo: Option<u32>, steers: bool) -> Msg {
        Msg::Link(link::Msg::Steering { zendo, steers })
    }

    /// The model that names the agent sessions (NAMES-12).
    pub(in crate::core::agent) fn name_model(model: Option<String>) -> Msg {
        Msg::Link(link::Msg::NameModel(model))
    }

    /// Find the light models on the machine for the agent `kind` (NAMES-15, REKEY-6, ENV-1).
    pub(in crate::core::agent) fn find_api(
        kind: Kind,
        hints: Option<String>,
        env: BTreeMap<String, String>,
    ) -> Msg {
        Msg::Link(link::Msg::FindApi { kind, hints, env })
    }

    /// Add the lines of the start to the log of the agent (TRUST-10).
    pub(in crate::core::agent) fn log_lines(lines: Vec<String>) -> Msg {
        Msg::Log(agent_log::Msg::Append(lines))
    }

    /// A line did not go into the log of the agent (COMMAND-8).
    pub(in crate::core::agent) fn log_failed(failure: LogFailure) -> Msg {
        Msg::Log(agent_log::Msg::Failed(failure))
    }
}
