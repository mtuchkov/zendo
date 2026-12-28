//! The start instructions of the sessions, for the tests of CLAUDE-9 and CLAUDE-84: the mock agent
//! takes start instructions (`sessionCapabilities.systemPrompt`) unless `ZENDO_MOCK_NO_SYSTEM_PROMPT`
//! is set. The tests read what zendo sent in the log of the agent.
use agent_client_protocol::v1::schema::{SessionCapabilities, SessionSystemPromptCapabilities};
use std::env;

/// The capabilities of the sessions with the start instructions, unless the tests turn them off.
pub(crate) fn capable(sessions: SessionCapabilities) -> SessionCapabilities {
    match env::var_os("ZENDO_MOCK_NO_SYSTEM_PROMPT") {
        Some(_) => sessions,
        None => sessions.system_prompt(SessionSystemPromptCapabilities::new()),
    }
}
