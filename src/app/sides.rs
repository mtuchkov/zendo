//! The side chats and the forks of the agent sessions, in the second row of tabs (ASIDE, FORK,
//! ADR 0032, ADR 0033). A side chat is a read-only fork of a thread that lives while zendo runs; a
//! fork is a child zendo session that works in its own worktree and stays.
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

/// The text after `/fork` when a question is this command of zendo (FORK-6).
pub fn strip_fork(q: &str) -> Option<&str> {
    let rest = q.strip_prefix("/fork")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

/// The thread key of the fork with the zendo session id `id` (FORK-1).
pub fn fork_key(id: usize) -> String {
    format!("(fork {})", crate::board::ids::show(id))
}

/// The zendo session id of the fork of the thread key `key`.
pub fn fork_id(key: &str) -> Option<usize> {
    crate::board::ids::parse(key.strip_prefix("(fork ")?.strip_suffix(')')?).filter(|id| crate::board::ids::fork_of(*id).is_some())
}

/// The thread key is the one of a side chat or of a fork: a tab of the second row.
pub fn is_tab(key: &str) -> bool {
    is_side(key) || fork_id(key).is_some()
}

/// The boundary that goes with the first question of the fork `id` (FORK-11).
pub fn fork_boundary(id: usize) -> String {
    let id = crate::board::ids::show(id);
    format!("You are now zendo session {id}, a fork of this thread. Your worktree is `.worktrees/{id}`: the rules of a worktree in the history before this message no longer hold, and the instructions of your MCP server `zendo` say what holds now.")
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
    /// The boundary went to its fork (ASIDE-3, FORK-11).
    pub bounded: bool,
    /// The zendo session id of a fork; none: a side chat (FORK-1).
    pub fork: Option<usize>,
    /// Its first question waits for the end of the turn of the thread (FORK-13).
    pub waits: bool,
    /// The session of a side chat whose agent stopped: its next question forks it again (ASIDE-24).
    pub refork: Option<String>,
}

impl Side {
    /// The text of its tab: `side 1`, and the first words of its first question (ASIDE-9).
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
    /// The tells of the forks for the thread of each agent session (FORK-2, FORK-16).
    tells: [Vec<String>; SESSIONS],
    /// An action that waits for its second press, and when the first came (FORK-19, HISTORY-12).
    pub confirm: Option<(String, std::time::Instant)>,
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
        if self.of[s].iter().filter(|x| x.fork.is_none()).count() >= MOST {
            return None;
        }
        self.last[s] += 1;
        let key = side_key(s, self.last[s]);
        self.of[s].push(Side { key: key.clone(), n: self.last[s], ..Side::default() });
        self.shown[s] = Some(key.clone());
        Some(key)
    }

    /// The fork `id` of agent session `s` as a tab; `show`: it shows. None when the session has the
    /// most forks (FORK-1, ASIDE-22).
    pub fn open_fork(&mut self, s: usize, id: usize, show: bool) -> Option<String> {
        let s = s.min(SESSIONS - 1);
        if self.of[s].iter().filter(|x| x.fork.is_some()).count() >= MOST {
            return None;
        }
        let key = fork_key(id);
        let n = crate::board::ids::fork_of(id).map_or(0, |(_, n)| n);
        self.of[s].push(Side { key: key.clone(), n, fork: Some(id), ..Side::default() });
        if show {
            self.shown[s] = Some(key.clone());
        }
        Some(key)
    }

    /// A tell for the thread of agent session `s`.
    pub fn tell(&mut self, s: usize, text: String) {
        self.tells[s.min(SESSIONS - 1)].push(text);
    }

    /// The tells that wait for the thread of agent session `s`, which go.
    pub fn take_tells(&mut self, s: usize) -> Vec<String> {
        std::mem::take(&mut self.tells[s.min(SESSIONS - 1)])
    }

    /// The open forks of every agent session: the session and the fork.
    pub fn forks(&self) -> impl Iterator<Item = (usize, &Side)> {
        self.of.iter().enumerate().flat_map(|(s, l)| l.iter().filter(|x| x.fork.is_some()).map(move |x| (s, x)))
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

    /// Close every side chat; the keys of all side chats, which go. The forks stay (FORK-5).
    pub fn clear(&mut self) -> Vec<String> {
        let sides: Vec<String> = self.of.iter().flatten().filter(|x| x.fork.is_none()).map(|x| x.key.clone()).collect();
        sides.iter().for_each(|k| drop(self.close(k)));
        sides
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
