//! Events from the agent.
use super::*;

impl App {
    pub(crate) fn on_agent(&mut self, e: Event) {
        // Each event of a turn is news (ACT-2).
        if let Some(t) = event_key(&e).and_then(|k| self.threads.get_mut(&k)).filter(|t| t.busy.is_some()) {
            t.news = Some(self.now.instant);
        }
        // Recaps run in throwaway sessions and never reach the chat.
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(RECAP_PREFIX)) {
            return on_recap_event(self, e);
        }
        if event_key(&e).is_some_and(|k| self.threads.get(&k).is_some_and(|t| t.dropped)) {
            return on_dropped(self, e);
        }
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(crate::core::images::IMAGE_PREFIX)) {
            return crate::agent::work::on_image_event(self, e);
        }
        match e {
            Event::Ready { agent, can_image, .. } => {
                self.link.set_name(agent);
                self.link.set_images(can_image);
            }
            Event::Session { key, id, resumed } => on_session(self, key, id, resumed),
            Event::Replay { key, user, text } => on_replay(self, key, user, text),
            Event::UserText { key, text } => {
                let now = self.now.instant;
                let t = self.thread(&key);
                if t.busy.is_none() || matches!(t.items.last(), Some(Item::Info(_))) {
                    t.push(Item::User(text), now);
                }
            }
            Event::Text { key, text } => {
                let now = self.now.instant;
                let t = self.thread(&key);
                t.thinking = false;
                match t.items.last_mut() {
                    Some(Item::Agent(s)) => s.push_str(&text),
                    _ => t.push(Item::Agent(text.trim_start().to_string()), now),
                }
            }
            Event::Thought { key } => self.thread(&key).thinking = true,
            Event::Question { key, request, questions } => self.on_question(key, request, questions),
            Event::Tool { key, id, title, kind, state, mut info } => {
                info.place = info.place.map(|p| in_root(self, &p));
                info.error = info.error.and_then(|e| e.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string));
                on_tool(self, key, ToolUse { id, title, kind, state, info, ..Default::default() })
            }
            // The agent edits without a question to the user (CLAUDE-33); the tool line shows it.
            Event::Permission { request, choices, .. } => {
                let allow = choices.iter().find(|c| c.allow && !c.always).or_else(|| choices.iter().find(|c| c.allow));
                self.link.send(agent::Cmd::Answer { request, option: allow.map(|c| c.id.clone()) });
            }
            Event::Blocked { key, title } => self.add_item(&key, Item::Blocked(title)),
            Event::TurnEnd { key, stop } => on_turn_end(self, key, stop),
            Event::Error { key, text } => {
                let key = key.unwrap_or_else(|| self.key());
                let text = if text.contains("Authentication required") {
                    "Claude is not logged in. Run `claude` once in a terminal and log in, then ask again.".to_string()
                } else {
                    text
                };
                self.add_item(&key, Item::Error(text));
            }
            Event::Exited { text } => on_exited(self, text),
            Event::Commands { list } => {
                self.chat.set_commands(list);
            }
        }
    }

    /// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
    pub(crate) fn keep_session(&mut self, key: &str) {
        let Some(id) = self.threads.get(key).and_then(|t| t.session.clone()) else { return };
        if self.state.session(&self.cfg.threads_key(), key).as_ref() != Some(&id) {
            self.state.set_session(&self.cfg.threads_key(), key, id);
            self.save_state();
        }
    }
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
            app.link.send(agent::Cmd::Answer { request, option: None });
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

fn on_session(app: &mut App, key: String, id: String, resumed: bool) {
    let t = app.thread(&key);
    t.session = Some(id);
    // A session without a question has no messages to resume: it is kept with its first one
    // (CLAUDE-40).
    let asked = t.busy.is_some();
    if resumed {
        t.items.insert(0, Item::Info("resumed the earlier thread".into()));
    }
    if asked {
        app.keep_session(&key);
    }
}

fn on_replay(app: &mut App, key: String, user: bool, text: String) {
    let t = app.thread(&key);
    // Earlier messages go before the question that is waiting now, if there is one.
    let waiting = t.busy.and_then(|_| t.items.iter().rposition(|i| matches!(i, Item::User(_))));
    let at = waiting.unwrap_or(t.items.len());
    let prev = at.checked_sub(1).and_then(|i| t.items.get_mut(i));
    match (prev, user) {
        (Some(Item::Agent(s)), false) => s.push_str(&text),
        (Some(Item::User(s)), true) if at > 0 => s.push_str(&text),
        _ => t.items.insert(at, if user { Item::User(text) } else { Item::Agent(text) }),
    }
}

/// A path of the agent from the root of the repository, when it is inside it.
fn in_root(app: &App, p: &str) -> String {
    std::path::Path::new(p).strip_prefix(&app.cfg.root).map_or_else(|_| p.to_string(), |r| r.display().to_string())
}

fn on_tool(app: &mut App, key: String, mut new: ToolUse) {
    let done = new.state == crate::agent::ToolState::Done;
    let now = app.now.instant;
    new.started = Some(now);
    let t = app.thread(&key);
    let known = t.items.iter_mut().rev().find_map(|it| match it {
        Item::Tools { uses, .. } => uses.iter_mut().find(|u| u.id == new.id),
        _ => None,
    });
    match known {
        Some(u) => {
            if !new.title.is_empty() {
                u.title = new.title;
            }
            if !new.kind.is_empty() {
                u.kind = new.kind;
            }
            // A call only goes forward: an update without a status keeps the state.
            if new.state != crate::agent::ToolState::Pending {
                u.state = new.state;
            }
            u.info.merge(new.info);
        }
        // An update for a call we never saw (e.g. the edit behind a proposal).
        None if new.title.is_empty() => {}
        None => match t.items.last_mut() {
            Some(Item::Tools { uses, .. }) => uses.push(new),
            _ => t.push(Item::Tools { uses: vec![new], started: now, took: None }, now),
        },
    }
    if done {
        app.reload_after_agent();
    }
}

fn on_turn_end(app: &mut App, key: String, stop: String) {
    if app.writer.say().is_some_and(|s| s.key == key) {
        app.writer.end_say();
    }
    let held = app.holds(&key);
    let now = app.now;
    let t = app.thread(&key);
    t.busy = None;
    t.thinking = false;
    for it in t.items.iter_mut().rev() {
        if let Item::Tools { took: took @ None, started: s, .. } = it {
            *took = Some(now.since(*s));
        }
    }
    if stop == "cancelled" {
        t.push(Item::Info("stopped".into()), now.instant);
    }
    if held {
        app.reload_after_agent();
        return app.hold_msg(crate::core::hold::Msg::TurnEnded((0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(SESSIONS)));
    }
    // `/new` alone sends nothing: the end of the answer rings as with an empty queue (ATTN-5).
    let follows = t.question_waits();
    let next = (!t.queue.is_empty()).then(|| t.queue.remove(0));
    app.chat_turn_ended(&key, &stop, follows);
    if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        app.board_msg(crate::core::board_link::Msg::TurnEnded(n));
    }
    app.reload_after_agent();
    if let Some(out) = next {
        app.dispatch(key, out);
    }
}

/// A late message of a turn that the chat ended (HANDOFF-6): it does not show, the agent may not
/// edit, and the end of the turn makes the thread take messages again.
fn on_dropped(app: &mut App, e: Event) {
    match e {
        Event::Permission { request, .. } => {
            app.link.send(agent::Cmd::Answer { request, option: None });
        }
        Event::TurnEnd { key, .. } => app.thread(&key).dropped = false,
        _ => {}
    }
}

fn on_exited(app: &mut App, text: String) {
    app.work.take_job();
    for t in app.threads.values_mut() {
        t.busy = None;
        t.dropped = false;
        t.primed = false;
        t.opened = false;
    }
    app.link.disconnect(text);
    let key = app.key();
    if app.holds(&key) {
        return app.hold_msg(crate::core::hold::Msg::TurnEnded((0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(SESSIONS)));
    }
    app.queue_to_input(&key);
}
