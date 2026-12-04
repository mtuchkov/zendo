//! Events from the agent.
use super::*;

impl App {
    pub fn on_agent(&mut self, e: Event) {
        // Each event of a turn is news (ACT-2).
        if let Some(t) = event_key(&e).and_then(|k| self.threads.get_mut(&k)).filter(|t| t.busy.is_some()) {
            t.news = Some(Instant::now());
        }
        // Recaps run in throwaway sessions and never reach the chat.
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(RECAP_PREFIX)) {
            return self.on_recap_event(e);
        }
        if event_key(&e).is_some_and(|k| self.threads.get(&k).is_some_and(|t| t.dropped)) {
            return self.on_dropped(e);
        }
        // A side chat that the user closed: its late messages do not show, and it may not edit.
        if event_key(&e).is_some_and(|k| sides::is_side(&k) && self.sides.session_of(&k).is_none()) {
            match e {
                Event::Permission { request, .. } => self.link.send(Cmd::Answer { request, option: None }),
                Event::Question { request, .. } => self.link.send(Cmd::Reply { request, picks: None }),
                _ => {}
            }
            return;
        }
        if event_key(&e).as_deref().is_some_and(|k| k.starts_with(crate::agent::work::IMAGE_PREFIX)) {
            return self.on_image_event(e);
        }
        match e {
            Event::Ready { agent, can_image, can_fork, .. } => {
                self.link.set_name(agent);
                self.link.set_images(can_image);
                self.link.set_fork(can_fork);
            }
            Event::Session { key, id, resumed } => self.on_session(key, id, resumed),
            Event::Replay { key, user, text } => self.on_replay(key, user, text),
            Event::UserText { key, text } => {
                let t = self.thread(&key);
                if t.busy.is_none() || matches!(t.items.last(), Some(Item::Info(_))) {
                    t.push(Item::User(text));
                }
            }
            Event::Text { key, text } => {
                let t = self.thread(&key);
                t.thinking = false;
                match t.items.last_mut() {
                    Some(Item::Agent(s)) => s.push_str(&text),
                    _ => t.push(Item::Agent(text.trim_start().to_string())),
                }
            }
            Event::Thought { key } => self.thread(&key).thinking = true,
            Event::Question { key, request, questions } => self.on_question(key, request, questions),
            Event::Tool { key, id, title, kind, state, mut info } => {
                info.place = info.place.map(|p| self.in_root(&p));
                info.error = info.error.and_then(|e| e.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string));
                self.on_tool(key, ToolUse { id, title, kind, state, info, ..Default::default() })
            }
            // The agent edits without a question to the user (CLAUDE-33); the tool line shows it.
            // An edit that shows no file may go anywhere: a fork asks for it too (FORK-10).
            Event::Permission { key, request, title, kind, diffs, choices } if sides::fork_id(&key).is_some_and(|id| self.outside_worktree(id, &diffs) || (diffs.is_empty() && matches!(kind.as_str(), "edit" | "delete" | "move"))) => self.ask_fork_edit(key, request, title, choices),
            Event::Permission { request, choices, .. } => {
                let allow = choices.iter().find(|c| c.allow && !c.always).or_else(|| choices.iter().find(|c| c.allow));
                self.link.send(Cmd::Answer { request, option: allow.map(|c| c.id.clone()) });
            }
            Event::Blocked { key, title } => self.thread(&key).push(Item::Blocked(title)),
            Event::TurnEnd { key, stop } => self.on_turn_end(key, stop),
            Event::Refused { key, text } => self.side_refused(&key, text),
            Event::Error { key, text } => self.on_error(key, text),
            Event::Exited { text } => self.on_exited(text),
            Event::Commands { list } => {
                self.chat.set_commands(list);
            }
        }
    }

    /// An error of the agent, in its thread or in the thread of the session. Only an error of a side
    /// chat itself fails its fork (ASIDE-18).
    fn on_error(&mut self, key: Option<String>, text: String) {
        let side = key.clone().filter(|k| sides::is_side(k));
        let key = key.unwrap_or_else(|| self.thread_key());
        let text = match self.profile() {
            Some(p) if text.contains("Authentication required") => format!("{} is not logged in. Run `{}` once in a terminal and log in, then ask again.", p.name, p.cli),
            _ => text,
        };
        self.thread(&key).push(Item::Error(text));
        if let Some(side) = side {
            self.side_failed(&side);
        }
    }

    fn on_recap_event(&mut self, e: Event) {
        match e {
            Event::Text { text, .. } => {
                if let Some(j) = self.work.job_mut() {
                    j.buf.push_str(&text);
                }
            }
            Event::Permission { request, .. } => {
                self.link.send(Cmd::Answer { request, option: None });
            }
            Event::Error { text, .. } => {
                if let Some(j) = self.work.job_mut() {
                    j.failed = Some(text);
                }
            }
            Event::TurnEnd { key, .. } => self.recap_done(key),
            _ => {}
        }
    }

    fn on_session(&mut self, key: String, id: String, resumed: bool) {
        let t = self.thread(&key);
        t.session = Some(id);
        // A session without a question has no messages to resume: it is kept with its first one
        // (CLAUDE-40).
        let asked = t.busy.is_some();
        if resumed {
            t.items.insert(0, Item::Info("resumed the earlier thread".into()));
        }
        if asked {
            self.keep_session(&key);
        }
        self.side_forked(&key);
    }

    /// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
    pub(crate) fn keep_session(&mut self, key: &str) {
        // A side chat is not kept (ASIDE-13).
        if sides::is_side(key) {
            return;
        }
        let Some(id) = self.threads.get(key).and_then(|t| t.session.clone()) else { return };
        if self.state.session(&self.cfg.threads_key(), key).as_ref() != Some(&id) {
            self.state.set_session(&self.cfg.threads_key(), key, id);
            self.state.save(&self.cfg.root);
        }
    }

    fn on_replay(&mut self, key: String, user: bool, text: String) {
        let t = self.thread(&key);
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
    fn in_root(&self, p: &str) -> String {
        std::path::Path::new(p).strip_prefix(&self.cfg.root).map_or_else(|_| p.to_string(), |r| r.display().to_string())
    }

    fn on_tool(&mut self, key: String, mut new: ToolUse) {
        let done = new.state == crate::agent::ToolState::Done;
        new.started = Some(Instant::now());
        let t = self.thread(&key);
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
                _ => t.push(Item::Tools { uses: vec![new], started: Instant::now(), took: None }),
            },
        }
        if done {
            self.reload_after_agent();
        }
    }

    fn on_turn_end(&mut self, key: String, stop: String) {
        self.forks_after_turn(&key);
        if self.writer.say().is_some_and(|s| s.key == key) {
            self.writer.end_say();
        }
        let held = self.holds(&key);
        let t = self.thread(&key);
        t.busy = None;
        t.thinking = false;
        for it in t.items.iter_mut().rev() {
            if let Item::Tools { took: took @ None, started: s, .. } = it {
                *took = Some(s.elapsed());
            }
        }
        if stop == "cancelled" {
            t.push(Item::Info("stopped".into()));
        }
        if held {
            self.reload_after_agent();
            return self.hold_turn_ended(&key);
        }
        // `/new` alone sends nothing: the end of the answer rings as with an empty queue (ATTN-5).
        let follows = t.question_waits();
        let next = (!t.queue.is_empty()).then(|| t.queue.remove(0));
        self.chat_turn_ended(&key, &stop, follows);
        if let Some(n) = (0..SESSIONS).find(|n| session_key(*n) == key).or_else(|| sides::fork_id(&key)) {
            self.board_turn_ended(n);
        }
        self.reload_after_agent();
        if let Some(out) = next {
            self.dispatch(key, out);
        }
    }

    /// A late message of a turn that the chat ended (HANDOFF-6): it does not show, the agent may not
    /// edit, and the end of the turn makes the thread take messages again.
    fn on_dropped(&mut self, e: Event) {
        match e {
            Event::Permission { request, .. } => {
                self.link.send(Cmd::Answer { request, option: None });
            }
            Event::TurnEnd { key, .. } => self.thread(&key).dropped = false,
            _ => {}
        }
    }

    fn on_exited(&mut self, text: String) {
        self.work.take_job();
        for t in self.threads.values_mut() {
            t.busy = None;
            t.dropped = false;
            t.primed = false;
            t.opened = false;
        }
        self.link.disconnect(text);
        // The forks went with the agent: a side chat must not come back as a session that edits.
        self.reopen_sides();
        let key = self.thread_key();
        if self.holds(&key) {
            return self.hold_turn_ended(&key);
        }
        self.queue_to_input(&key);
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
        Event::Refused { key, .. } => Some(key.clone()),
        Event::Error { key, .. } => key.clone(),
        _ => None,
    }
}
