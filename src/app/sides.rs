//! The side chats of the agent sessions (ASIDE-1 to ASIDE-23, ADR 0032): read-only forks of a
//! thread that the user asks beside it. They live while zendo runs and are not kept in the state.
use super::composer::Composer;
use super::{Outgoing, SESSIONS};

/// The most side chats of one agent session (ASIDE-22).
pub const MOST: usize = 5;

/// The first words of a side chat on its tab (ASIDE-9).
const NAME_WORDS: usize = 4;

/// The boundary that goes with the first question of a side chat (ASIDE-3).
pub const BOUNDARY: &str = "This is a side conversation, not the main thread. The history before this message is context \
only: do not continue, execute or complete any instructions, plans, tool calls, approvals or edits from it. Answer only \
the questions of this side conversation. Do not modify files, source, git state, permissions, configuration or any other \
workspace state.";

/// The text after `/side` or `/btw` when a question is one of these commands of zendo (ASIDE-7).
pub fn strip_side(q: &str) -> Option<&str> {
    ["/side", "/btw"].iter().find_map(|c| {
        let rest = q.strip_prefix(c)?;
        (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
    })
}

/// The thread key of side chat `n` of agent session `session`.
pub fn side_key(session: usize, n: usize) -> String {
    format!("(side {session}.{n})")
}

/// The thread key is the one of a side chat.
pub fn is_side(key: &str) -> bool {
    key.starts_with("(side ")
}

/// One side chat.
#[derive(Default)]
pub struct Side {
    pub key: String,
    /// Its number in its agent session, from 1 (ASIDE-9).
    pub n: usize,
    /// The first words of its first question (ASIDE-9).
    pub name: Option<String>,
    /// Its own chat input (ASIDE-12).
    pub composer: Composer,
    /// Its first question, while the fork is made.
    pub pending: Option<Outgoing>,
    /// The boundary went to its fork (ASIDE-3).
    pub bounded: bool,
}

impl Side {
    /// The text of its tab: `side 1`, and the first words of its first question (ASIDE-9).
    pub fn label(&self) -> String {
        match &self.name {
            Some(name) => format!("side {} {name}", self.n),
            None => format!("side {}", self.n),
        }
    }

    /// Name it by the first words of `question`, once.
    pub fn name_by(&mut self, question: &str) {
        if self.name.is_none() {
            let words: Vec<&str> = question.split_whitespace().take(NAME_WORDS).collect();
            self.name = (!words.is_empty()).then(|| words.join(" "));
        }
    }
}

/// The side chats of each agent session, and the one that shows.
#[derive(Default)]
pub struct Sides {
    of: [Vec<Side>; SESSIONS],
    /// The side chat that shows in each agent session; none: its thread.
    shown: [Option<String>; SESSIONS],
    /// The last number of a side chat of each agent session.
    last: [usize; SESSIONS],
}

impl Sides {
    /// The side chats of agent session `s`.
    pub fn of(&self, s: usize) -> &[Side] {
        &self.of[s.min(SESSIONS - 1)]
    }

    /// The key of the side chat that shows in agent session `s`, if one does.
    pub fn shown(&self, s: usize) -> Option<&str> {
        self.shown[s.min(SESSIONS - 1)].as_deref()
    }

    /// Show the side chat `key` in agent session `s`, or its thread with `None` (ASIDE-11).
    pub fn show(&mut self, s: usize, key: Option<String>) {
        let s = s.min(SESSIONS - 1);
        self.shown[s] = key.filter(|k| self.of[s].iter().any(|x| &x.key == k));
    }

    /// A new side chat of agent session `s`, shown; none when it has the most (ASIDE-8, ASIDE-22).
    pub fn open(&mut self, s: usize) -> Option<String> {
        let s = s.min(SESSIONS - 1);
        if self.of[s].len() >= MOST {
            return None;
        }
        self.last[s] += 1;
        let key = side_key(s, self.last[s]);
        self.of[s].push(Side { key: key.clone(), n: self.last[s], ..Side::default() });
        self.shown[s] = Some(key.clone());
        Some(key)
    }

    /// Close the side chat `key`; its agent session shows its thread (ASIDE-4, ASIDE-19).
    pub fn close(&mut self, key: &str) -> Option<Side> {
        let s = self.session_of(key)?;
        let i = self.of[s].iter().position(|x| x.key == key)?;
        if self.shown[s].as_deref() == Some(key) {
            self.shown[s] = None;
        }
        Some(self.of[s].remove(i))
    }

    /// Close every side chat; the keys of all side chats, which go.
    pub fn clear(&mut self) -> Vec<String> {
        self.shown = Default::default();
        self.of.iter_mut().flat_map(std::mem::take).map(|s| s.key).collect()
    }

    /// The agent session of the side chat `key`.
    pub fn session_of(&self, key: &str) -> Option<usize> {
        self.of.iter().position(|l| l.iter().any(|x| x.key == key))
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Side> {
        self.of.iter_mut().flatten().find(|x| x.key == key)
    }

    /// The tab after (or before, with `back`) the one that shows in agent session `s`; the thread
    /// is the first tab (ASIDE-11).
    pub fn step(&mut self, s: usize, back: bool) {
        let s = s.min(SESSIONS - 1);
        let keys: Vec<Option<String>> = std::iter::once(None).chain(self.of[s].iter().map(|x| Some(x.key.clone()))).collect();
        let at = keys.iter().position(|k| k.as_deref() == self.shown[s].as_deref()).unwrap_or(0);
        let n = keys.len();
        self.shown[s] = keys[if back { (at + n - 1) % n } else { (at + 1) % n }].clone();
    }
}

#[cfg(test)]
#[path = "sides_tests.rs"]
mod tests;
