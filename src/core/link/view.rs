//! What the root and the screen read of the link, as plain data that borrows the link (VIEW-1):
//! only a message changes the link (COMP-11).
use super::{AgentLink, ApiState, Question};
use crate::core::shared::agent::api::Api;
use std::time::Instant;

/// The link as the root and the screen read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View<'a> {
    /// The agent process runs, as far as the model knows.
    pub running: bool,
    /// The agent told its name.
    pub ready: bool,
    /// The name of the agent, when it is ready.
    pub name: Option<&'a str>,
    /// Why the agent went down.
    pub down: Option<&'a str>,
    /// The agent takes images in a prompt.
    pub images: bool,
    /// The agent forks sessions; none before it is ready (ASIDE-6).
    pub fork: Option<bool>,
    /// When the model asked for the agent process, while it runs and has not told its name: the
    /// root tells from it when the agent does not answer (ZENDO-2).
    pub waits_since: Option<Instant>,
    /// The light model of the names, once zendo checked it (NAMES-15, NAMES-21).
    pub api: Option<&'a Api>,
    /// zendo does not know yet whether the agent has a light model (NAMES-21).
    pub api_pending: bool,
    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub naming_off: bool,
    /// The questions to the light model without an answer yet.
    pub asks: &'a [Question],
}

impl AgentLink {
    /// The link as the root and the screen read it.
    pub fn view(&self) -> View<'_> {
        let api = match &self.api {
            ApiState::Ready(api) => api.as_ref(),
            ApiState::Pending => None,
        };
        View {
            running: self.running,
            ready: self.name.is_some(),
            name: self.name.as_deref(),
            down: self.down.as_deref(),
            images: self.images,
            fork: self.fork,
            waits_since: self
                .asked_at
                .filter(|_| self.running && self.name.is_none()),
            api,
            api_pending: matches!(self.api, ApiState::Pending),
            naming_off: self.naming_off,
            asks: &self.open,
        }
    }
}
