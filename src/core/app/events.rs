//! Events from the agent.
use super::*;
use crate::core::transcript::{Msg as TMsg, Out as TOut};

impl App {
    pub(crate) fn on_agent(&mut self, e: Event) {
        let now = self.now.instant;
        // Each event of a turn is news (ACT-2).
        if let Some(key) = event_key(&e) {
            self.transcript_msg(TMsg::News { key, now });
        }
        // Recaps run in throwaway sessions and never reach the chat.
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(RECAP_PREFIX)) {
            return on_recap_event(self, e);
        }
        if event_key(&e).is_some_and(|k| self.agent.threads.get(&k).is_some_and(|t| t.dropped)) {
            return on_dropped(self, e);
        }
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(crate::core::images::IMAGE_PREFIX)) {
            return crate::agent::work::on_image_event(self, e);
        }
        let msg = match e {
            Event::Ready { agent, can_image, .. } => {
                return self.link_msg(crate::app::LinkMsg::Ready { name: agent, images: can_image });
            }
            Event::Session { key, id, resumed } => TMsg::Session { key, id, resumed },
            Event::Replay { key, user, text } => TMsg::Replay { key, user, text },
            Event::UserText { key, text } => TMsg::User { key, text, now },
            Event::Text { key, text } => TMsg::Text { key, text, now },
            Event::Thought { key } => TMsg::Thought { key },
            Event::Question { key, request, questions } => return self.on_question(key, request, questions),
            Event::Tool { key, id, title, kind, state, mut info } => {
                info.place = info.place.map(|p| in_root(self, &p));
                info.error = info.error.and_then(|e| e.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string));
                TMsg::Tool { key, tool: ToolUse { id, title, kind, state, info, ..Default::default() }, now }
            }
            // The agent edits without a question to the user (CLAUDE-33); the tool line shows it.
            Event::Permission { request, choices, .. } => {
                let allow = choices.iter().find(|c| c.allow && !c.always).or_else(|| choices.iter().find(|c| c.allow));
                return self.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Answer { request, option: allow.map(|c| c.id.clone()) }));
            }
            Event::Blocked { key, title } => TMsg::Item { key, item: Item::Blocked(title), now },
            Event::TurnEnd { key, stop } => {
                if self.writer.say().is_some_and(|s| s.key == key) {
                    self.writer.end_say();
                }
                TMsg::TurnEnd { held: self.holds(&key), key, stop, now: self.now }
            }
            Event::Error { key, text } => TMsg::Item { key: key.unwrap_or_else(|| self.key()), item: Item::Error(error_text(text)), now },
            Event::Exited { text } => return on_exited(self, text),
            Event::Commands { list } => return self.agent.chat.set_commands(list),
        };
        self.transcript_msg(msg);
    }

    /// A message of the transcript: the parent keeps the session, reloads the files that the
    /// agent changed, and ends the turn (COMP-3).
    pub fn transcript_msg(&mut self, msg: TMsg) {
        for out in crate::core::transcript::update(&mut self.agent.threads, msg) {
            match out {
                TOut::KeepSession(key) => keep_session(self, &key),
                TOut::Dispatch { key, out } => self.dispatch(key, out),
                TOut::Queued { key, parts } => {
                    // The input of the session of the thread, also while another one is active (CLAUDE-47).
                    let n = (0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(self.state.session);
                    self.agent.chat.composer_mut(n).put_back(&parts.join("\n"));
                }
                TOut::Open(key) => {
                    let known = self.state.session(&self.cfg.threads_key(), &key);
                    self.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Open { key, known }));
                }
                TOut::Reply { request, picks } => {
                    if !self.board_reply(request, picks.as_deref()) {
                        self.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Reply { request, picks }));
                    }
                }
                TOut::CliAnswered(key) => self.board_msg(crate::core::board_link::Msg::TurnEnded(session_of(&key))),
                TOut::Prompt { key, known, text, attach } => {
                    self.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Prompt { key, known, text, attach }));
                }
                TOut::Reload => self.reload(),
                TOut::Held(key) => {
                    self.reload();
                    self.hold_msg(crate::core::hold::Msg::TurnEnded(session_of(&key)));
                }
                TOut::Ended { key, stop, follows, next } => {
                    self.chat_turn_ended(&key, &stop, follows);
                    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
                        self.board_msg(crate::core::board_link::Msg::TurnEnded(n));
                    }
                    self.reload();
                    if let Some(out) = next {
                        self.dispatch(key, out);
                    }
                }
            }
        }
    }
}

/// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
pub(crate) fn keep_session(app: &mut App, key: &str) {
    let Some(id) = app.agent.threads.get(key).and_then(|t| t.session.clone()) else { return };
    if app.state.session(&app.cfg.threads_key(), key).as_ref() != Some(&id) {
        app.state.set_session(&app.cfg.threads_key(), key, id);
        app.save_state();
    }
}

/// The number of the agent session of the thread `key`; `SESSIONS` for another thread.
fn session_of(key: &str) -> usize {
    (0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(SESSIONS)
}

/// The error of the agent, with what the user can do about a missing login.
fn error_text(text: String) -> String {
    if text.contains("Authentication required") {
        return "Claude is not logged in. Run `claude` once in a terminal and log in, then ask again.".to_string();
    }
    text
}

/// The thread an event belongs to.
fn event_key(e: &Event) -> Option<String> {
    match e {
        Event::Session { key, .. }
        | Event::UserText { key, .. }
        | Event::Replay { key, .. }
        | Event::Text { key, .. }
        | Event::Thought { key }
        | Event::Tool { key, .. }
        | Event::Permission { key, .. }
        | Event::Question { key, .. }
        | Event::Blocked { key, .. }
        | Event::TurnEnd { key, .. } => Some(key.clone()),
        Event::Error { key, .. } => key.clone(),
        _ => None,
    }
}

fn on_recap_event(app: &mut App, e: Event) {
    match e {
        Event::Text { text, .. } => {
            if let Some(j) = app.work.job_mut() {
                j.buf.push_str(&text);
            }
        }
        Event::Permission { request, .. } => {
            app.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Answer { request, option: None }));
        }
        Event::Error { text, .. } => {
            if let Some(j) = app.work.job_mut() {
                j.failed = Some(text);
            }
        }
        Event::TurnEnd { key, .. } => crate::agent::work::recap_done(app, key),
        _ => {}
    }
}

/// A path of the agent from the root of the repository, when it is inside it.
fn in_root(app: &App, p: &str) -> String {
    std::path::Path::new(p).strip_prefix(&app.cfg.root).map_or_else(|_| p.to_string(), |r| r.display().to_string())
}

/// A late message of a turn that the chat ended (HANDOFF-6): it does not show, the agent may not
/// edit, and the end of the turn makes the thread take messages again.
fn on_dropped(app: &mut App, e: Event) {
    match e {
        Event::Permission { request, .. } => {
            app.link_msg(crate::app::LinkMsg::Send(agent::Cmd::Answer { request, option: None }));
        }
        Event::TurnEnd { key, .. } => app.transcript_msg(TMsg::Undrop(key)),
        _ => {}
    }
}

fn on_exited(app: &mut App, text: String) {
    app.work.take_job();
    app.transcript_msg(TMsg::Exited);
    app.link_msg(crate::app::LinkMsg::Down(text));
    let key = app.key();
    if app.holds(&key) {
        return app.hold_msg(crate::core::hold::Msg::TurnEnded(session_of(&key)));
    }
    app.queue_to_input(&key);
}
