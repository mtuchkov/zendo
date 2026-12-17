//! The answers and the commands of the children of the agent group as the message and the
//! command of the group (COMP-5), so that the root names only its child:
//! `Msg::agent(chat_input::News::..)` (issue #187). Each `impl` is written by hand: the graph of
//! the app sees an `impl` as an item, not one that a macro writes.
use super::{Cmd, Msg};
use crate::core::chat_input::Msg as ChatMsg;
use crate::core::shared::agent;
use crate::core::shared::profile::Kind;
use crate::core::terms_io::TermCmd;
use crate::core::{board_link, chat_input, images, jobs, link, side_chats, terms_io};
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the root asks of the link and of the image names, by name: the root builds the message of
/// the group, and the group wraps the message of the child (COMP-5).
impl Msg {
    /// A command for the agent, which goes while it runs (ADR 0008).
    pub fn send(cmd: agent::Cmd) -> Msg {
        Msg::Link(link::Msg::Send(cmd))
    }

    /// Start the agent process `command` in `root`, with its log in the file `log`.
    pub fn start_agent(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::Start {
            command,
            env,
            root,
            log,
        })
    }

    /// The agent process is gone, for the reason `why`.
    pub fn agent_down(why: String) -> Msg {
        Msg::Link(link::Msg::Down(why))
    }

    /// Find the light models on the machine at the start (NAMES-15, REKEY-6, ENV-1).
    pub fn find_api(kind: Kind, hints: Option<String>, env: BTreeMap<String, String>) -> Msg {
        Msg::Link(link::Msg::FindApi { kind, hints, env })
    }

    /// A question in the throwaway session `key`, with nothing beside its text (NAMES-12, NAMES-16).
    pub fn throwaway(key: String, text: String) -> Msg {
        Msg::Link(link::Msg::Throwaway {
            key,
            text,
            attach: Vec::new(),
        })
    }

    /// Start the agent where no light model answers, or where its check is not over (NAMES-16).
    pub fn start_agent_without_api(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::StartFor {
            when: link::Need::NoApi,
            command,
            env,
            root,
            log,
        })
    }

    /// Start the agent for a title: where no light model answers, none is checked, and the agent is
    /// not down (FLOAT-18, FLOAT-19, NAMES-16).
    pub fn start_agent_for_titles(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::StartFor {
            when: link::Need::Titles,
            command,
            env,
            root,
            log,
        })
    }

    /// Ask the light model, when there is one, for the name of agent session `n`, whose Claude
    /// session is `id` (NAMES-1, NAMES-15).
    pub fn ask_name(n: usize, id: String, prompt: String) -> Msg {
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Name { n, id },
            prompt,
            image: None,
        })
    }

    /// Ask the light model, when there is one, for the title of the float that opened at `opened`,
    /// whose title of the agent is `old` (FLOAT-18, FLOAT-19).
    pub fn ask_title(opened: DateTime<Local>, old: Option<String>, prompt: String) -> Msg {
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Title { opened, old },
            prompt,
            image: None,
        })
    }

    /// The user pasted the image at `path`; `api` and `sessions` tell where its name can be asked
    /// (CLAUDE-37, CLAUDE-39).
    pub fn image_pasted(path: PathBuf, api: bool, sessions: bool) -> Msg {
        Msg::Images(images::Msg::Pasted {
            path,
            api,
            sessions,
        })
    }
}

impl From<agent::Event> for Msg {
    fn from(e: agent::Event) -> Self {
        Msg::Event(e)
    }
}

impl From<board_link::Msg> for Msg {
    fn from(msg: board_link::Msg) -> Self {
        Msg::Board(msg)
    }
}

impl From<side_chats::Told> for Msg {
    fn from(told: side_chats::Told) -> Self {
        Msg::Sides(side_chats::Msg::Told(told))
    }
}

impl From<chat_input::News> for Msg {
    fn from(news: chat_input::News) -> Self {
        Msg::Chat(ChatMsg::News(news))
    }
}

impl From<terms_io::News> for Msg {
    fn from(news: terms_io::News) -> Self {
        Msg::TermIo(terms_io::Msg::News(news))
    }
}

impl From<link::News> for Msg {
    fn from(news: link::News) -> Self {
        Msg::Link(link::Msg::News(news))
    }
}

impl From<jobs::Msg> for Msg {
    fn from(msg: jobs::Msg) -> Self {
        Msg::Jobs(msg)
    }
}

impl From<board_link::Cmd> for Cmd {
    fn from(cmd: board_link::Cmd) -> Self {
        Cmd::Board(cmd)
    }
}

impl From<side_chats::Cmd> for Cmd {
    fn from(cmd: side_chats::Cmd) -> Self {
        Cmd::Forks(cmd)
    }
}

impl From<chat_input::Cmd> for Cmd {
    fn from(cmd: chat_input::Cmd) -> Self {
        Cmd::ChatInput(cmd)
    }
}

impl From<TermCmd> for Cmd {
    fn from(cmd: TermCmd) -> Self {
        Cmd::Term(cmd)
    }
}

impl From<link::Cmd> for Cmd {
    fn from(cmd: link::Cmd) -> Self {
        Cmd::Link(cmd)
    }
}

impl From<jobs::Cmd> for Cmd {
    fn from(cmd: jobs::Cmd) -> Self {
        Cmd::Jobs(cmd)
    }
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
