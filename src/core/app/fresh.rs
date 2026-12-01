//! `/new <text>`, a command of zendo: a new thread in the zendo session, then the text as a
//! question with the context of the chat input (HISTORY-8 to HISTORY-10, ADR 0027). `ctrl-n` starts
//! the same new thread.
use super::*;

/// The text after `/new` when a question is the command `/new`.
pub fn strip_new(q: &str) -> Option<&str> {
    let rest = q.strip_prefix("/new")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim_start())
}

impl App {
    /// The thread of `key` ends: the next question starts a new Claude session, and the name of
    /// the old one goes (HISTORY-2, NAMES-4).
    pub(crate) fn fresh_thread(&mut self, key: &str) {
        forget_thread(self, key);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Fresh { key: key.to_string(), keep_queue: false }));
    }

    /// `/new`: a new thread, then its text, if it has some. The questions that wait for the end of
    /// the turn wait in the new thread (HISTORY-8, HISTORY-9, HISTORY-10).
    pub(crate) fn dispatch_fresh(&mut self, key: String, out: Outgoing) {
        forget_thread(self, &key);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Fresh { key: key.clone(), keep_queue: true }));
        if !out.text.is_empty() {
            let question = strip_new(&out.question).unwrap_or(&out.question).to_string();
            return self.dispatch(key, Outgoing { fresh: false, question, ..out });
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Next(key)));
    }
}

/// The agent and the state forget the Claude session of the thread `key`, and its name.
fn forget_thread(app: &mut App, key: &str) {
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(agent::Cmd::Forget { key: key.to_string() })));
    if let Some(id) = app.state.take_session(&app.cfg.threads_key(), key) {
        app.state.names.remove(&id);
    }
    crate::app::cmd::save_state(app);
}

#[cfg(test)]
#[path = "fresh_tests.rs"]
mod tests;
