//! The news of the pillar: what the runtime tells the agent group back, built by constructors, so
//! that the runtime names no type of a child (PILLAR-4). Each kind of effect has its own
//! constructors: the runtime cannot build a key, a click or any other message of the group from
//! the answer of a command (COMP-6, ADR 0043).
use super::{Msg, connection};
use crate::core::shared::agent::api::{Api, Asked};

/// What the runtime tells the agent group: the answer to a command of the group.
#[derive(Debug)]
pub struct News(Kind);

/// The child whose command the news answers.
#[derive(Debug)]
enum Kind {
    /// The light model: the models on the machine, the check of the login, an answer.
    Connection(connection::News),
}

impl News {
    /// The runtime found the light model `names` that names, and `hints` of the key hints
    /// (NAMES-15, REKEY-6).
    pub fn light_found(names: Option<Api>, hints: Option<Api>) -> News {
        News(Kind::Connection(connection::News::light_found(
            names, hints,
        )))
    }

    /// The runtime checked the login of the light model: `api` answers, or none (NAMES-21).
    pub fn light_checked(api: Option<Api>) -> News {
        News(Kind::Connection(connection::News::light_checked(api)))
    }

    /// The answer of the light model to `question`, or its error (NAMES-15, CLAUDE-37, FLOAT-19).
    pub fn light_answer(question: Asked, result: Result<String, String>) -> News {
        News(Kind::Connection(connection::News::light_answer(
            question, result,
        )))
    }
}

impl News {
    /// The message of the child that the news answers (COMP-5, COMP-6).
    pub(super) fn into_child(self) -> Msg {
        match self.0 {
            Kind::Connection(news) => Msg::Connection(connection::Msg::News(news)),
        }
    }
}

impl From<News> for Msg {
    fn from(news: News) -> Self {
        Msg::News(news)
    }
}
