//! What a session of the agent starts with: its folder and the start instructions of the
//! repository, which go as the system prompt of the session in the mode `append` where the agent
//! takes one (CLAUDE-9, CLAUDE-84).
use super::{Event, Shared};
use agent_client_protocol::v1::schema::{ContentBlock, SystemPrompt, SystemPromptMode};
use std::path::Path;

/// The folder of a session, the start instructions that zendo gives it, and whether the agent
/// takes start instructions (`sessionCapabilities.systemPrompt`).
#[derive(Clone, Copy)]
pub(super) struct Start<'a> {
    pub cwd: &'a Path,
    pub text: Option<&'a str>,
    pub takes: bool,
}

impl Start<'_> {
    /// The system prompt of the request that starts the session: the text in the mode `append`;
    /// none without text, and none for an agent that takes none, which may not get the field
    /// (CLAUDE-9, CLAUDE-84).
    pub(super) fn system_prompt(&self) -> Option<SystemPrompt> {
        let text = self.text.filter(|_| self.takes)?;
        Some(SystemPrompt::new(vec![ContentBlock::from(text)]).mode(SystemPromptMode::Append))
    }

    /// The session of `key` started: the thread hears when it started without the text that zendo
    /// gave, as the agent takes none (CLAUDE-84).
    pub(super) fn started(&self, shared: &Shared, key: &str) {
        if self.text.is_some() && !self.takes {
            shared.emit(Event::NoInstructions { key: key.into() });
        }
    }
}

#[cfg(test)]
#[path = "start_tests.rs"]
mod tests;
