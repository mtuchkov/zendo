//! The commands of the link for the runtime, and what the runtime tells it back (COMP-6): the
//! agent group wraps a command in `agent::Cmd::Link`, and the runtime answers with the news of the
//! link in the message of the group, so it does not know where the link is in the tree.
use crate::core::shared::agent;
use crate::core::shared::agent::api::Api;
use crate::core::shared::profile::Kind;
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A command of the link. The services of the runtime take the start of the agent and the
/// commands for it; the light model answers in `News`.
#[derive(Debug)]
pub enum Cmd {
    /// Start the process of the agent `command` in `root`, with its log in the file `log`.
    StartAgent {
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    },
    /// A command for the agent process.
    Agent(agent::Cmd),
    /// Find the light models on the machine (`News::ApiFound`).
    FindApi(Find),
    /// Check that the light model `api` can be used: the `claude` login (NAMES-21).
    CheckApi(Api),
    /// One question to the light model.
    AskApi {
        api: Api,
        question: Question,
        prompt: String,
        image: Option<PathBuf>,
    },
}

/// The search for the light models on the machine: the one that names sessions and images, and
/// the one of the key hints (NAMES-15, REKEY-6). They get the variables of the agents, `env`
/// (ENV-1).
#[derive(Clone, Debug)]
pub struct Find {
    pub kind: Kind,
    pub names: Option<String>,
    pub hints: Option<String>,
    pub env: BTreeMap<String, String>,
}

/// What a question of the link to the light model asks for: the link names sessions, images and
/// titles; the change of a key and the backups ask their own questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// The name of agent session `n`, whose Claude session is `id` (NAMES-1).
    Name { n: usize, id: String },
    /// The name of the pasted image at this path (CLAUDE-37).
    Image(PathBuf),
    /// The title of the note of the float that opened at `opened`; `old` is the title of the agent
    /// that the answer replaces (FLOAT-18, FLOAT-19).
    Title {
        opened: DateTime<Local>,
        old: Option<String>,
    },
}

/// What the runtime tells the link (COMP-6).
#[derive(Debug)]
pub enum News {
    /// The light models on the machine: the one of the names, the one of the key hints.
    ApiFound {
        names: Option<Api>,
        hints: Option<Api>,
    },
    /// The light model can be used, or not: the answer of the check.
    ApiChecked(Option<Api>),
    /// The answer of the light model to one question, or its error.
    Answer {
        question: Question,
        result: Result<String, String>,
    },
}
