//! The side chats and the forks of the agent sessions, the tabs of the second row of the chat pane,
//! as a component (ASIDE, FORK, ADR 0032, ADR 0033). A side chat is a read-only fork of a thread
//! that lives while zendo runs; a fork is a child zendo session that works in its own worktree and
//! stays. The parent asks the agent for the forks, and keeps the threads and the chat inputs: a tab
//! names the slot of its own chat input (ASIDE-12).
use crate::core::shared::{Outgoing, SESSIONS};
use std::time::{Duration, Instant};

/// The most side chats, and the most forks, of one agent session (ASIDE-22).
pub const MOST: usize = 5;

/// The first words of a side chat on its tab (ASIDE-9).
const NAME_WORDS: usize = 4;

/// The time in which the second press of an action confirms it while a checkout has changes that
/// are not committed (FORK-19, HISTORY-12).
pub const CONFIRM: Duration = Duration::from_secs(5);

/// The requests of the questions that ask the user for an edit of a fork outside its worktree: the
/// request of the permission of the agent, from here up (FORK-10).
pub const FORK_ASK: u64 = 1 << 61;

mod names;
pub use names::*;

/// One tab of the second row: a side chat or a fork.
#[derive(Clone, Debug, Default)]
pub struct Side {
    key: String,
    /// Its number in its agent session, from 1 for a side chat (ASIDE-9).
    n: usize,
    /// The first words of its first question (ASIDE-9).
    name: Option<String>,
    /// The slot of its own chat input (ASIDE-12).
    input: usize,
    /// Its first question, while the fork is made.
    pending: Option<Outgoing>,
    /// The boundary went to its fork (ASIDE-3, FORK-11).
    bounded: bool,
    /// The zendo session id of a fork; none: a side chat (FORK-1).
    fork: Option<usize>,
    /// Its first question waits for the end of the turn of the thread (FORK-13).
    waits: bool,
    /// The session of a side chat whose agent stopped: its next question forks it again (ASIDE-24).
    refork: Option<String>,
}

impl Side {
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The slot of its chat input.
    pub fn input(&self) -> usize {
        self.input
    }

    /// The zendo session id of a fork; none: a side chat.
    pub fn fork(&self) -> Option<usize> {
        self.fork
    }

    /// The first words of its first question.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Its first question waits for the end of the turn of its thread (FORK-13).
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// The text of its tab: `side 1` or the id of the fork, and the first words of its first
    /// question (ASIDE-9).
    pub fn label(&self) -> String {
        let head = match self.fork {
            Some(id) => crate::board::ids::show(id),
            None => format!("side {}", self.n),
        };
        match &self.name {
            Some(name) => format!("{head} {name}"),
            None => head,
        }
    }

    /// Name it by the first words of `question`, once.
    fn name_by(&mut self, question: &str) {
        if self.name.is_none() {
            let words: Vec<&str> = question.split_whitespace().take(NAME_WORDS).collect();
            self.name = (!words.is_empty()).then(|| words.join(" "));
        }
    }
}

/// The side chats and the forks of each agent session, and the tab that shows.
#[derive(Debug, Default)]
pub struct SideChats {
    of: [Vec<Side>; SESSIONS],
    /// The tab that shows in each agent session; none: its thread.
    shown: [Option<String>; SESSIONS],
    /// The last number of a side chat of each agent session.
    last: [usize; SESSIONS],
    /// The notices of the forks for the thread of each agent session (FORK-2, FORK-16).
    tells: [Vec<String>; SESSIONS],
    /// The chat inputs that the tabs got: the next one is `SESSIONS + inputs`.
    inputs: usize,
    /// An action that waits for its second press, and when the first came (FORK-19, HISTORY-12).
    confirm: Option<(String, Instant)>,
}

/// A message of the side chats.
#[derive(Debug)]
pub enum Msg {
    /// A new side chat of agent session `session`, shown (ASIDE-8, ASIDE-22).
    Open { session: usize },
    /// The fork `id` of agent session `session` as a tab; `show`: it shows (FORK-1, FORK-5).
    OpenFork { session: usize, id: usize, show: bool },
    /// Show the tab `key` in agent session `session`, or its thread with none (ASIDE-11).
    Show { session: usize, key: Option<String> },
    /// The tab after the one that shows in agent session `session`, or before it with `back`.
    Step { session: usize, back: bool },
    /// Close the tab `key`; its agent session shows its thread (ASIDE-4, ASIDE-19, FORK-8).
    Close(String),
    /// A notice of a fork for the thread of agent session `session` (FORK-2, FORK-16).
    Tell { session: usize, text: String },
    /// The notices that wait for the thread of agent session `session` go.
    TakeTells(usize),
    /// The first question of the tab `key` waits for its fork; `waits`: for the end of the turn of
    /// the thread too (FORK-13).
    Forking { key: String, out: Box<Outgoing>, waits: bool },
    /// The first question of the tab `key` leaves it.
    TakePending(String),
    /// The first question of the tab `key` waits for the end of the turn of the thread, or no more.
    Waits { key: String, waits: bool },
    /// A question goes to the fork of the tab `key`: the first one takes the boundary.
    Bound(String),
    /// The agent of the side chat `key` stopped: its next question forks the session `from`.
    Refork { key: String, from: String },
    /// The session that the next fork of the side chat `key` copies, which goes.
    TakeRefork(String),
    /// The action `what` at `at`: a second press within `CONFIRM` of the one that waits.
    Press { what: String, at: Instant },
    /// The action `what` waits for its second press since `at`.
    Pressed { what: String, at: Instant },
}

/// What the side chats tell their parent.
#[derive(Debug)]
pub enum Out {
    /// A new tab with its chat input.
    Opened { key: String, input: usize },
    /// The agent session has the most tabs of that kind (ASIDE-22).
    Full,
    /// The tab went, and the slot of its chat input with it (ASIDE-12).
    Closed { key: String, input: usize },
    Tells(Vec<String>),
    Pending(Box<Outgoing>),
    /// The boundary of the first question of a fork (ASIDE-3, FORK-11).
    Boundary(String),
    Refork(String),
    /// The press confirms the action that waited.
    Again,
}

impl SideChats {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Open { session } => self.open(session),
            Msg::OpenFork { session, id, show } => self.open_fork(session, id, show),
            Msg::Show { session, key } => self.show(session, key),
            Msg::Step { session, back } => self.step(session, back),
            Msg::Close(key) => self.close(&key).map(|side| Out::Closed { key: side.key, input: side.input }),
            Msg::TakeTells(session) => Some(Out::Tells(std::mem::take(&mut self.tells[session.min(SESSIONS - 1)]))),
            Msg::TakePending(key) => self.get_mut(&key).and_then(|side| side.pending.take()).map(|out| Out::Pending(Box::new(out))),
            Msg::Bound(key) => self.get_mut(&key).and_then(|side| (!std::mem::replace(&mut side.bounded, true)).then(|| Out::Boundary(side.fork.map_or_else(|| BOUNDARY.to_string(), fork_boundary)))),
            Msg::TakeRefork(key) => self.get_mut(&key).and_then(|side| side.refork.take()).map(Out::Refork),
            Msg::Press { what, at } => self.confirm.take().filter(|(w, first)| *w == what && at.saturating_duration_since(*first) < CONFIRM).map(|_| Out::Again),
            msg => {
                self.change(msg);
                None
            }
        };
        out.into_iter().collect()
    }

    /// The messages that tell nothing back.
    fn change(&mut self, msg: Msg) {
        match msg {
            Msg::Tell { session, text } => self.tells[session.min(SESSIONS - 1)].push(text),
            Msg::Forking { key, out, waits } => {
                if let Some(side) = self.get_mut(&key) {
                    side.name_by(&out.question);
                    (side.pending, side.waits) = (Some(*out), waits);
                }
            }
            Msg::Waits { key, waits } => self.get_mut(&key).into_iter().for_each(|side| side.waits = waits),
            Msg::Refork { key, from } => {
                if let Some(side) = self.get_mut(&key) {
                    side.refork = Some(from);
                }
            }
            Msg::Pressed { what, at } => self.confirm = Some((what, at)),
            _ => {}
        }
    }

    /// The tabs of agent session `s`.
    pub fn of(&self, s: usize) -> &[Side] {
        &self.of[s.min(SESSIONS - 1)]
    }

    /// The key of the tab that shows in agent session `s`, if one does.
    pub fn shown(&self, s: usize) -> Option<&str> {
        self.shown[s.min(SESSIONS - 1)].as_deref()
    }

    /// The tab `key`.
    pub fn get(&self, key: &str) -> Option<&Side> {
        self.of.iter().flatten().find(|x| x.key == key)
    }

    /// The agent session of the tab `key`.
    pub fn session_of(&self, key: &str) -> Option<usize> {
        self.of.iter().position(|l| l.iter().any(|x| x.key == key))
    }

    /// The open forks of every agent session: the session and the fork.
    pub fn forks(&self) -> impl Iterator<Item = (usize, &Side)> {
        self.of.iter().enumerate().flat_map(|(s, l)| l.iter().filter(|x| x.fork.is_some()).map(move |x| (s, x)))
    }

    /// The tab `key` waits for its fork: its first question did not go yet.
    pub fn forking(&self, key: &str) -> bool {
        self.get(key).is_some_and(|x| x.pending.is_some())
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut Side> {
        self.of.iter_mut().flatten().find(|x| x.key == key)
    }

    /// A new tab of agent session `s`; none when the session has `MOST` of its kind.
    fn add(&mut self, s: usize, side: Side, show: bool) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        if self.of[s].iter().filter(|x| x.fork.is_some() == side.fork.is_some()).count() >= MOST {
            return Some(Out::Full);
        }
        self.inputs += 1;
        let (key, input) = (side.key.clone(), SESSIONS + self.inputs);
        self.of[s].push(Side { input, ..side });
        if show {
            self.shown[s] = Some(key.clone());
        }
        Some(Out::Opened { key, input })
    }

    fn open(&mut self, s: usize) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        let n = self.last[s] + 1;
        let out = self.add(s, Side { key: side_key(s, n), n, ..Side::default() }, true);
        if matches!(out, Some(Out::Opened { .. })) {
            self.last[s] = n;
        }
        out
    }

    fn open_fork(&mut self, s: usize, id: usize, show: bool) -> Option<Out> {
        let n = crate::board::ids::fork_of(id).map_or(0, |(_, n)| n);
        self.add(s, Side { key: fork_key(id), n, fork: Some(id), ..Side::default() }, show)
    }

    fn show(&mut self, s: usize, key: Option<String>) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        self.shown[s] = key.filter(|k| self.of[s].iter().any(|x| &x.key == k));
        None
    }

    /// The thread is the first tab (ASIDE-11).
    fn step(&mut self, s: usize, back: bool) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        let keys: Vec<Option<String>> = std::iter::once(None).chain(self.of[s].iter().map(|x| Some(x.key.clone()))).collect();
        let at = keys.iter().position(|k| k.as_deref() == self.shown[s].as_deref()).unwrap_or(0);
        let n = keys.len();
        self.shown[s] = keys[if back { (at + n - 1) % n } else { (at + 1) % n }].clone();
        None
    }

    fn close(&mut self, key: &str) -> Option<Side> {
        let s = self.session_of(key)?;
        let i = self.of[s].iter().position(|x| x.key == key)?;
        if self.shown[s].as_deref() == Some(key) {
            self.shown[s] = None;
        }
        Some(self.of[s].remove(i))
    }
}

#[cfg(test)]
#[path = "side_chats_tests.rs"]
mod tests;
