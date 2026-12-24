//! The `claude` CLI that answers the light questions: where it is, with which model, with which
//! effort and with which variables. The runtime asks through it (`crate::agent::api`).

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
