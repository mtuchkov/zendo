//! The commands of the link for the runtime, and what the runtime tells it back (COMP-6): the
//! agent group wraps a command in `agent::Cmd::Link`, and the runtime answers with the news of the
//! pillar (`agent::News`), so it does not know where the link is in the tree.
use crate::core::shared::agent;
use crate::core::shared::agent::Launch;
use crate::core::shared::agent::api::{Api, Light};
pub use crate::core::shared::agent::api::{Asked as Question, Find};

/// A command of the link. The services of the runtime take the start of the agent and the
/// commands for it; the light model answers in `News`.
#[derive(Debug)]
pub enum Cmd {
    /// Start the process of the agent.
    StartAgent(Launch),
    /// A command for the agent process.
    Agent(agent::Cmd),
    /// The search for the light models (`News::ApiFound`), the check of the `claude` login
    /// (NAMES-21) or one question to the light model.
    Light(Light),
}

/// What the runtime tells the link (COMP-6).
#[derive(Debug, PartialEq, Eq)]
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
