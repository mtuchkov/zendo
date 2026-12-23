//! What the agent group reads of the link (VIEW-1, pattern 4 of docs/guides/elm-refactoring.md):
//! the facts that the group, the root and the screen read, each by its own query, and the view of
//! the link, the same facts of the agent process in one value (COMP-1). Only a message changes the
//! link (COMP-11).
use super::{AgentLink, ApiState, Question};
use crate::core::shared::agent::api::Api;
use chrono::{DateTime, Local};
use std::time::Instant;

/// The agent process as plain data: its name, why it went down, that it starts, and from when it
/// has not answered (ZENDO-2). The queries below give each fact alone, with no copy of the rest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// The name of the agent, from the time it is ready.
    pub name: Option<String>,
    /// Why the agent went down.
    pub down: Option<String>,
    /// The agent process runs and has not told its name yet.
    pub starting: bool,
    /// When the model asked for the agent process, while it starts: the root tells from it when
    /// the agent does not answer.
    pub waits_since: Option<Instant>,
}

impl AgentLink {
    /// The agent process as plain data.
    pub fn view(&self) -> View {
        View {
            name: self.name(),
            down: self.down(),
            starting: self.starting(),
            waits_since: self.waits_since(),
        }
    }

    /// The name of the agent, from the time it is ready.
    pub fn name(&self) -> Option<String> {
        self.name.clone()
    }

    /// Why the agent went down.
    pub fn down(&self) -> Option<String> {
        self.down.clone()
    }

    /// The agent process runs and has not told its name yet (ZENDO-2).
    pub fn starting(&self) -> bool {
        self.running && self.name.is_none()
    }

    /// When the model asked for the agent process, while it starts: the root tells from it when
    /// the agent does not answer (ZENDO-2).
    pub fn waits_since(&self) -> Option<Instant> {
        self.asked_at.filter(|_| self.starting())
    }

    /// The agent process runs, as far as the model knows.
    pub fn running(&self) -> bool {
        self.running
    }

    /// The agent told its name; the name stays after the agent goes down.
    pub fn ready(&self) -> bool {
        self.name.is_some()
    }

    /// The agent takes images in a prompt (CLAUDE-37).
    pub fn takes_images(&self) -> bool {
        self.images
    }

    /// The agent told that it copies no session (ASIDE-6); before it is ready, nothing is told.
    pub fn cannot_fork(&self) -> bool {
        self.fork == Some(false)
    }

    /// The light model of the names, once zendo checked it (NAMES-15, NAMES-21).
    pub(super) fn api(&self) -> Option<Api> {
        self.api.checked().cloned()
    }

    /// A light model of the names answers: zendo checked it (NAMES-15, NAMES-21).
    pub fn api_ready(&self) -> bool {
        self.api.checked().is_some()
    }

    /// zendo does not know yet whether the agent has a light model (NAMES-21).
    pub fn api_pending(&self) -> bool {
        self.api.pending()
    }

    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub fn naming_off(&self) -> bool {
        self.naming_off
    }

    /// A question to the light model has no answer yet.
    pub fn asks(&self) -> bool {
        !self.open.is_empty()
    }

    /// A question to the light model for the title of the float that opened at `opened` has no
    /// answer yet (FLOAT-19).
    pub fn asks_title(&self, opened: DateTime<Local>) -> bool {
        let title = |q: &Question| matches!(q, Question::Title { opened: o, .. } if *o == opened);
        self.open.iter().any(title)
    }
}

impl ApiState {
    /// The light model, once zendo checked it.
    fn checked(&self) -> Option<&Api> {
        match self {
            ApiState::Ready(api) => api.as_ref(),
            ApiState::Pending => None,
        }
    }

    /// zendo checks the login of the light model.
    fn pending(&self) -> bool {
        matches!(self, ApiState::Pending)
    }
}
