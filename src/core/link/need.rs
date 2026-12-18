//! When a job needs the agent: the link decides (NAMES-16, FLOAT-18, FLOAT-19).
use super::{AgentLink, ApiState, Need};

impl AgentLink {
    /// A job that needs the agent starts it only where no light model answers (`NoApi`), and a
    /// title not while the login of the light model is checked, nor after the agent went down
    /// (`Titles`).
    pub(super) fn needs(&self, need: Need) -> bool {
        let none = !matches!(self.api, ApiState::Ready(Some(_)));
        match need {
            Need::NoApi => none,
            Need::Titles => none && !matches!(self.api, ApiState::Pending) && self.down.is_none(),
        }
    }
}
