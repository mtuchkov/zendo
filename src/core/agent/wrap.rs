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

/// What the root asks of the link and of the image names that is a request of the group, not a
/// message of one child (COMP-5): the root names no type of the link (COMP-2).
impl Msg {
    /// Start the agent process `command` in `root`, with its log in the file `log`; the link drops
    /// the start while the agent runs (ZENDO-2).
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

    /// Send the command `cmd` to the agent: the link sends it while the agent runs (ADR 0008).
    pub fn send(cmd: agent::Cmd) -> Msg {
        Msg::Link(link::Msg::Send(cmd))
    }

    /// Ask the agent `text` in the throwaway session `key`, with nothing beside it: the link sets
    /// its name model first, while the agent runs (NAMES-12, NAMES-16).
    pub fn throwaway(key: String, text: String) -> Msg {
        Msg::Link(link::Msg::Throwaway {
            key,
            text,
            attach: Vec::new(),
        })
    }

    /// Ask the light model for the name of agent session `n`, whose Claude session is `id`, with
    /// `prompt`; where none answers, the group gives the prompt back (`Out::Unasked`) (NAMES-15,
    /// NAMES-16).
    pub fn ask_name(n: usize, id: String, prompt: String) -> Msg {
        Msg::ask_light(link::Question::Name { n, id }, prompt)
    }

    /// Ask the light model for the title of the float that opened at `opened`, whose title of the
    /// agent is `old`, with `prompt`; where none answers, the group gives the prompt back
    /// (`Out::Unasked`) (FLOAT-18, FLOAT-19, NAMES-15, NAMES-16).
    pub fn ask_title(opened: DateTime<Local>, old: Option<String>, prompt: String) -> Msg {
        Msg::ask_light(link::Question::Title { opened, old }, prompt)
    }

    fn ask_light(question: link::Question, prompt: String) -> Msg {
        Msg::Link(link::Msg::AskApi {
            question,
            prompt,
            image: None,
        })
    }

    /// The agent process went down, for the reason `why`.
    pub fn agent_down(why: String) -> Msg {
        Msg::Link(link::Msg::Down(why))
    }

    /// Find the light models on the machine at the start: the one that names, and the one of the
    /// key hints `hints`, for the agent `kind`, with the variables of the agents `env` (NAMES-15,
    /// REKEY-6, ENV-1).
    pub fn find_api(kind: Kind, hints: Option<String>, env: BTreeMap<String, String>) -> Msg {
        Msg::Link(link::Msg::FindApi { kind, hints, env })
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

/// What the root tells the message board: the root names no message of the board (COMP-2,
/// COMP-5).
impl Msg {
    /// The board is in the folder `dir`, for the repository `repo` on the board (ADR 0021).
    pub fn board_open(dir: PathBuf, repo: String) -> Msg {
        Msg::Board(board_link::Msg::Open { dir, repo })
    }

    /// After a message: each session as it is now, and whether zendo is offline.
    pub fn board_tick(sessions: Vec<board_link::Session>, offline: bool) -> Msg {
        Msg::Board(board_link::Msg::Tick { sessions, offline })
    }

    /// The user asked a question: the fuse of the board starts again (BOARD-37).
    pub fn user_asked() -> Msg {
        Msg::Board(board_link::Msg::UserAsked)
    }

    /// The turn of zendo session `n` ended: the initiations that it took land (BOARD-9).
    pub fn turn_ended(n: usize) -> Msg {
        Msg::Board(board_link::Msg::TurnEnded(n))
    }

    /// zendo quits: no heartbeat stays behind (BOARD-22).
    pub fn board_quit() -> Msg {
        Msg::Board(board_link::Msg::Quit)
    }

    /// The posts that session `n` did not see yet, at the time `now` in ms (BOARD-17).
    pub fn board_context(n: usize, now: u64) -> Msg {
        Msg::Board(board_link::Msg::Context { n, now })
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
        Msg::Terms(terms_io::Msg::News(news))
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
