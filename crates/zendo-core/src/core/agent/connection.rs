//! The connection of the agent pillar, a group of the agent group (COMP-1, COMP-8): the link to the
//! agent process and its light model, and the log of the agent. It tells the agent group what the
//! link and the log tell, as plain data (COMP-3, COMP-7); the agent group routes what a sibling
//! group needs.
pub(in crate::core::agent) mod agent_log;
pub(in crate::core::agent) mod link;
mod msgs;
mod said;

pub(in crate::core::agent) use msgs::News;

use crate::core::shared::agent::api::{Api, Asked, Light};
use crate::core::shared::agent::{self, Launch};
use agent_log::AgentLog;
use chrono::{DateTime, Local};
use link::AgentLink;
use std::path::PathBuf;
use std::time::Instant;

/// The models of the connection.
#[derive(Default)]
pub struct Connection {
    /// The connection to the agent, and the questions for the names of sessions and images.
    link: AgentLink,
    /// The log of the agent: the lines of the start, and whether a line did not go into it
    /// (TRUST-10, COMMAND-8).
    log: AgentLog,
}

/// A message of the connection: the message of one child (COMP-5), or the news of the runtime.
#[derive(Debug)]
pub enum Msg {
    Link(link::Msg),
    Log(agent_log::Msg),
    News(News),
}

/// What the connection tells the agent group.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar: an error of the light model shows once (NAMES-19).
    Flash(String),
    /// Start the process of the agent (ZENDO-2); it goes in the order of the link, after the asks
    /// of the library, as `Send` and `Ask` do.
    Launch(Launch),
    /// A command for the agent process, while it runs (ADR 0008).
    Send(agent::Cmd),
    /// A check or a question for the light model (NAMES-15, NAMES-21).
    Ask(Light),
    /// The search for the light models at the start, which goes with the commands of the root.
    Find(Light),
    /// The lines of the start for the log of the agent, with the commands of the root (TRUST-10).
    Log(Vec<String>),
    /// The light model of the key hints that the runtime found (REKEY-6).
    Hints(Option<Api>),
    /// The light model of the names changed (NAMES-15, NAMES-21, WRITE-20).
    Light { api: Option<Api>, checking: bool },
    /// The answer for the name of agent session `n`, whose Claude session is `id` (NAMES-10).
    Named {
        n: usize,
        id: String,
        answer: String,
    },
    /// The answer for the title of the float that opened at `opened` (FLOAT-19).
    Titled {
        opened: DateTime<Local>,
        old: Option<String>,
        answer: String,
    },
    /// The answer for the name of the pasted image at `path` (CLAUDE-37).
    ImageAnswer { path: PathBuf, answer: String },
    /// The agent came up, running with its name told, or went down (ADR 0008).
    Up(bool),
    /// No light model answers: `question`, whose words were `prompt`, was not asked (NAMES-16).
    Unasked { question: Asked, prompt: String },
    /// Words for the status bar after the words that show: the log of the agent failed once
    /// (FAIL-1, COMMAND-8).
    Tell(String),
}

/// What the connection shows: the agent process as the link knows it, and the log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The agent process runs and has not told its name yet (ZENDO-2).
    pub starting: bool,
    /// The name that the agent told.
    pub name: Option<String>,
    /// Why the agent went down.
    pub down: Option<String>,
    /// When zendo asked for the agent process, while it starts (ZENDO-2).
    pub waits_since: Option<Instant>,
    /// A line did not go into the log of the agent (COMMAND-8).
    pub log_failed: bool,
}

impl Connection {
    /// A link that names sessions with `name_model`; with `naming_off` nothing names (PROFILE-14).
    pub(in crate::core::agent) fn of(name_model: Option<String>, naming_off: bool) -> Connection {
        Connection {
            link: AgentLink::with_name_model(name_model, naming_off),
            log: AgentLog::default(),
        }
    }

    /// The message goes to its child; what the child tells goes up as plain data. `now`: the time
    /// of the message (MSG-3).
    pub(in crate::core::agent) fn update(&mut self, msg: Msg, now: Instant) -> Vec<Out> {
        match msg {
            Msg::Link(msg) => self.link_msg(msg, now),
            Msg::News(news) => self.link_msg(news.into_link(), now),
            Msg::Log(msg) => self
                .log
                .update(msg)
                .into_iter()
                .map(said::log_said)
                .collect(),
        }
    }

    fn link_msg(&mut self, msg: link::Msg, now: Instant) -> Vec<Out> {
        let outs = self.link.update(msg, now);
        outs.into_iter().map(said::link_said).collect()
    }

    /// What the connection shows now.
    pub(in crate::core::agent) fn view(&self) -> View {
        let link = self.link.view();
        View {
            starting: link.starting,
            name: link.name,
            down: link.down,
            waits_since: link.waits_since,
            log_failed: self.log.view().failed,
        }
    }

    /// The agent process runs, as far as the link knows (ADR 0008).
    pub(in crate::core::agent) fn running(&self) -> bool {
        self.link.running()
    }

    /// The agent told its name (ADR 0008).
    pub(in crate::core::agent) fn ready(&self) -> bool {
        self.link.ready()
    }

    /// The agent takes images in a prompt (CLAUDE-37).
    pub(in crate::core::agent) fn takes_images(&self) -> bool {
        self.link.takes_images()
    }

    /// The agent copies no session, so it has no side chats and no forks (ASIDE-6).
    pub(in crate::core::agent) fn cannot_fork(&self) -> bool {
        self.link.cannot_fork()
    }

    /// A light model of the names answers (NAMES-15, NAMES-21).
    pub(in crate::core::agent) fn api_ready(&self) -> bool {
        self.link.api_ready()
    }

    /// zendo checks the login of the light model (NAMES-21).
    pub(in crate::core::agent) fn api_pending(&self) -> bool {
        self.link.api_pending()
    }

    /// A question to the light model has no answer yet.
    pub(in crate::core::agent) fn asks(&self) -> bool {
        self.link.asks()
    }

    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub(in crate::core::agent) fn naming_off(&self) -> bool {
        self.link.naming_off()
    }

    /// The light model has the question for the title of the float that opened at `opened`
    /// (FLOAT-19).
    pub(in crate::core::agent) fn asks_title(&self, opened: DateTime<Local>) -> bool {
        self.link.asks_title(opened)
    }
}

#[cfg(test)]
#[path = "connection_tests.rs"]
mod tests;
