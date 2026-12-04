//! The side chats of the app: open one, fork its thread at its first question, show and close it
//! (ASIDE-1 to ASIDE-22, ADR 0032).
use super::sides::{BOUNDARY, is_side};
use super::*;

impl App {
    /// Why the chat has no agent: an error of `env` or `agent`, in red (PROFILE-14), else `--offline`.
    pub(crate) fn say_offline(&mut self) {
        match self.agents_off() {
            Some(why) => self.flash_red([why]),
            None => self.flash(format!("offline: start zendo without --offline to use {}", self.names().agent)),
        }
    }

    /// Why no agent starts in this run: the error of `env`, `agent` or `[profile_dirs]` (PROFILE-14).
    pub(crate) fn agents_off(&self) -> Option<String> {
        self.cfg.agent_env.agents_error().map(|(_, m)| m.clone())
    }

    /// The agent session whose side chats and inputs the app shows.
    fn side_session(&self) -> usize {
        self.state.session.min(SESSIONS - 1)
    }

    /// The input of the thread `key`: of its side chat, or of its agent session (ASIDE-12, CLAUDE-47).
    pub(crate) fn composer_of(&mut self, key: &str) -> &mut Composer {
        let n = (0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(self.state.session);
        match self.sides.get_mut(key) {
            Some(side) => &mut side.composer,
            None => self.chat.composer_mut(n),
        }
    }

    /// Open a side chat of the active agent session for `q`, `/side <question>` as the user sent it,
    /// or nothing; the question goes to the side chat (ASIDE-6, ASIDE-7, ASIDE-8, ASIDE-22).
    pub(crate) fn open_side(&mut self, q: Question, scope: String) {
        self.ensure_agent();
        let typed = q.shown.as_str();
        let thread = session_key(self.side_session());
        if self.link.can_fork() == Some(false) {
            self.keep_typed(typed);
            return self.thread(&thread).push(Item::Error("this agent cannot copy a session, so it has no side chats".into()));
        }
        // The files and images of the question go with it into the side chat.
        let attach = self.composer_mut().take_attach();
        if self.sides.open(self.side_session()).is_none() {
            self.composer_mut().give_attach(attach);
            self.keep_typed(typed);
            return self.flash(format!("this agent session has {} side chats: close one first", super::sides::MOST));
        }
        self.composer_mut().give_attach(attach);
        self.threads.show();
        self.focus = Focus::Claude;
        let strip = |s: &str| super::sides::strip_side(s).unwrap_or_default().to_string();
        let (shown, text) = (strip(&q.shown), strip(&q.text));
        if !text.is_empty() {
            self.ask_question(Question { shown, text, doc: q.doc }, scope);
        }
    }

    /// A side chat that does not open leaves what the user sent in the input that shows.
    pub(crate) fn keep_typed(&mut self, typed: &str) {
        if !typed.is_empty() {
            self.composer_mut().put_back(typed);
        }
    }

    /// Close the side chat that shows; the thread shows again (ASIDE-4, ASIDE-19).
    pub(crate) fn close_side(&mut self) {
        let Some(key) = self.sides.shown(self.side_session()).map(str::to_string) else { return };
        self.close_tab(&key);
    }

    /// Close the tab `key`: a fork as a fork (FORK-8), a side chat as a side chat (ASIDE-4).
    pub(crate) fn close_tab(&mut self, key: &str) {
        if super::sides::fork_id(key).is_some() { self.close_fork(key) } else { self.close_side_key(key) }
    }

    /// Close the side chat `key` and end its fork.
    pub(crate) fn close_side_key(&mut self, key: &str) {
        self.link.send(Cmd::Forget { key: key.to_string() });
        self.threads.remove(key);
        self.sides.close(key);
    }

    /// The first question of a side chat or a fork: the fork of its thread first (ASIDE-1, FORK-1).
    /// A thread without a session has nothing to fork, and the question goes back into the input. A
    /// fork waits for the end of the turn of the thread (FORK-13).
    pub(crate) fn fork_side(&mut self, key: String, out: Outgoing) {
        let Some(s) = self.sides.session_of(&key) else { return };
        let parent = session_key(s);
        if self.threads.get(&parent).is_none_or(|t| t.session.is_none()) && self.state.session(&self.cfg.threads_key(), &parent).is_none() {
            self.composer_of(&key).put_back(&out.question);
            return self.thread(&key).push(Item::Error("the thread has no messages yet, so there is nothing to fork".into()));
        }
        let t = self.thread(&key);
        t.push(Item::User(out.question.clone()));
        t.busy = Some(Instant::now());
        t.turn = Some(out.n);
        t.news = t.busy;
        let waits = super::sides::fork_id(&key).is_some() && self.threads.get(&parent).is_some_and(|t| t.busy.is_some());
        if waits {
            self.thread(&key).push(Item::Info("the fork waits for the end of the turn of the thread".into()));
        }
        if let Some(side) = self.sides.get_mut(&key) {
            side.name_by(&out.question);
            side.pending = Some(out);
            side.waits = waits;
        }
        if !waits {
            self.send_fork(&key);
        }
    }

    /// Fork the session of the thread of the tab `key`: a side chat read-only with the MCP servers
    /// of its thread, a fork with its own (ADR 0032, ADR 0033).
    pub(crate) fn send_fork(&mut self, key: &str) {
        let Some(parent) = self.sides.session_of(key).map(session_key) else { return };
        let refork = self.sides.get_mut(key).and_then(|s| s.refork.take());
        let from = refork.or_else(|| self.threads.get(&parent).and_then(|t| t.session.clone())).or_else(|| self.state.session(&self.cfg.threads_key(), &parent));
        let Some(from) = from else { return };
        let fork = super::sides::fork_id(key).is_some();
        let servers_of = if fork { key.to_string() } else { parent };
        self.link.send(Cmd::Fork { key: key.to_string(), from, servers_of, read_only: !fork });
    }

    /// The fork of a side chat or a fork is there: its first question goes with the boundary, and
    /// the parent of a fork hears of it (ASIDE-3, FORK-2, FORK-11).
    pub(crate) fn side_forked(&mut self, key: &str) {
        let Some(out) = self.sides.get_mut(key).and_then(|s| s.pending.take()) else { return };
        if let Some(id) = super::sides::fork_id(key) {
            self.tell_parent(id, &format!("started with the question: {}", out.question));
        }
        let t = self.thread(key);
        t.files.push(out.sent);
        t.primed |= !out.command;
        let text = self.bounded(key, out.text);
        self.link.send(Cmd::Prompt { key: key.to_string(), known: None, text, attach: out.attach });
    }

    /// The text of a question to the thread `key`: with the boundary when it is the first one that
    /// the fork of a side chat or a fork gets (ASIDE-3, FORK-11), and with the tells of the forks
    /// for the thread of an agent session (FORK-2).
    pub(crate) fn bounded(&mut self, key: &str, text: String) -> String {
        let text = self.with_tells(key, text);
        match self.sides.get_mut(key).filter(|s| !s.bounded) {
            Some(side) => {
                side.bounded = true;
                let boundary = side.fork.map_or_else(|| BOUNDARY.to_string(), super::sides::fork_boundary);
                format!("{boundary}\n\n{text}")
            }
            None => text,
        }
    }

    /// The first question of a side chat leaves the thread of the side chat: it waits no more. Its
    /// text, then the questions that waited behind it, in the order of the user; none when the fork
    /// was not being made.
    fn unsend_side(&mut self, key: &str) -> Option<String> {
        let out = self.sides.get_mut(key).and_then(|s| s.pending.take())?;
        let t = self.thread(key);
        t.busy = None;
        t.turn = None;
        t.items.retain(|i| !matches!(i, Item::User(q) if *q == out.question));
        let rest: Vec<String> = t.queue.drain(..).map(|o| o.question).collect();
        Some(std::iter::once(out.question).chain(rest).collect::<Vec<_>>().join("\n"))
    }

    /// The fork of a side chat failed: its questions go back into its input (ASIDE-18).
    pub(crate) fn side_failed(&mut self, key: &str) {
        if let Some(text) = self.unsend_side(key) {
            self.composer_of(key).put_back(&text);
        }
    }

    /// The agent cannot fork at all: the side chat closes, its questions go back into the input of
    /// the thread, and the thread says why (ASIDE-6).
    pub(crate) fn side_refused(&mut self, key: &str, text: String) {
        let Some(thread) = self.sides.session_of(key).map(session_key) else { return };
        self.save_side_input(key, &thread);
        self.close_side_key(key);
        self.thread(&thread).push(Item::Error(text));
    }

    /// The agent stopped, and the forks with it. Each side chat stays (ASIDE-24); its next question
    /// goes to a new read-only fork of its own session, so that it keeps its history and can never
    /// edit (ASIDE-2). A first question that waited for its fork goes back into its input.
    pub(crate) fn reopen_sides(&mut self) {
        let keys: Vec<String> = (0..SESSIONS).flat_map(|s| self.sides.of(s).iter().map(|x| x.key.clone()).collect::<Vec<_>>()).collect();
        for key in keys {
            // A first question that waited for its fork, of a side chat or a fork, goes back.
            if let Some(text) = self.unsend_side(&key) {
                self.composer_of(&key).put_back(&text);
            }
            if let Some(side) = self.sides.get_mut(&key).filter(|s| s.fork.is_some()) {
                side.waits = false;
                continue;
            }
            let old = self.threads.get_mut(&key).and_then(|t| t.session.take());
            if let (Some(side), Some(old)) = (self.sides.get_mut(&key), old) {
                side.refork = Some(old);
            }
        }
    }

    /// `/new` and `/clear` start a new thread: not in a side chat or a fork, and only after a second
    /// press while the checkout has changes; the side chats of the old thread close (HISTORY-2,
    /// HISTORY-8, HISTORY-12, ASIDE-24). False when the question does not go; `shown` goes back.
    pub(crate) fn may_start_thread(&mut self, question: &str, is_new: bool, shown: &str) -> bool {
        let clear = question.split_whitespace().next() == Some("/clear");
        if !is_new && !clear {
            return true;
        }
        let s = self.side_session();
        if self.side_refuses("new_thread") || !self.confirm_dirty("new thread", &self.checkout_of(s)) {
            self.keep_typed(shown);
            return false;
        }
        if clear {
            self.close_sides_of(s);
        }
        true
    }

    /// The thread of agent session `s` ends: its side chats close with it (ASIDE-24).
    pub(crate) fn close_sides_of(&mut self, s: usize) {
        let keys: Vec<String> = self.sides.of(s).iter().filter(|x| x.fork.is_none()).map(|x| x.key.clone()).collect();
        keys.iter().for_each(|k| self.close_side_key(k));
    }

    /// What the user wrote in the side chat `key` goes into the input of the thread `thread`: its
    /// first question while the fork is made, the questions that wait, and its draft.
    fn save_side_input(&mut self, key: &str, thread: &str) {
        let sent = self.unsend_side(key);
        let waiting: Vec<String> = self.threads.get_mut(key).map(|t| t.queue.drain(..).map(|o| o.question).collect()).unwrap_or_default();
        // The draft keeps its chips: their contexts and files go with their labels.
        let draft = self.sides.get_mut(key).map(|s| s.composer.take_message()).map(|(q, chips)| super::chips::inline(&q, &chips, super::composer::shown_chip)).unwrap_or_default();
        let text: Vec<String> = sent.into_iter().chain(waiting).chain(std::iter::once(draft)).filter(|t| !t.trim().is_empty()).collect();
        if !text.is_empty() {
            self.composer_of(thread).put_back(&text.join("\n"));
        }
    }

    /// A click on a tab of the second row: show its chat, or close the side chat with `×` (ASIDE-4,
    /// ASIDE-11).
    pub(crate) fn click_side_tab(&mut self, key: Option<String>, close: bool) {
        match (key, close) {
            (Some(key), true) => self.close_tab(&key),
            (key, _) => self.sides.show(self.side_session(), key),
        }
        self.open_fork_session();
        self.focus = Focus::Claude;
    }

    /// A side chat shows: an action of the thread that it does not have says so (ASIDE-15).
    pub(crate) fn side_refuses(&mut self, action: &str) -> bool {
        let Some(shown) = self.sides.shown(self.side_session()) else { return false };
        // A fork goes on in a terminal of its own (FORK-20).
        if !is_side(shown) && action == "handoff" {
            return false;
        }
        let what = match (is_side(shown), action) {
            (true, "handoff") => "a side chat stays in zendo: it has no terminal",
            (true, _) => "a side chat has no new thread: close it",
            (false, _) => "a fork has no new thread: close it and make a new fork",
        };
        self.flash(what);
        true
    }
}
