//! The `claude` CLI that answers the light questions: where it is, with which model, with which
//! effort and with which variables. The runtime asks through it (`crate::agent::api`).

use crate::core::shared::profile::Kind;
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The `claude` CLI that answers, and the model and the effort of its questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Api {
    /// The `claude` CLI, with the login of the user, also a subscription (NAMES-21).
    pub path: PathBuf,
    pub model: String,
    /// The effort of the model, as `low`: the key hints ask with low effort (REKEY-6).
    pub effort: Option<String>,
    /// The variables of the agents over the environment of zendo (ENV-1).
    pub env: BTreeMap<String, String>,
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

/// What a question of the agent pillar to the light model asks for: it names sessions, images and
/// titles; the change of a key and the backups ask their own questions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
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

/// What the agent pillar asks of the light model: the search for the models on the machine, the
/// check of the `claude` login of `api` (NAMES-21), or one question with `prompt` and the image at
/// `image`. The runtime answers each with the news of the pillar.
#[derive(Clone, Debug)]
pub enum Light {
    Find(Find),
    Check(Api),
    Ask {
        api: Api,
        question: Asked,
        prompt: String,
        image: Option<PathBuf>,
    },
}

impl Light {
    /// A check or a question takes its time; the search at the start does not (REKEY-4).
    pub fn takes_time(&self) -> bool {
        !matches!(self, Light::Find(_))
    }
}
