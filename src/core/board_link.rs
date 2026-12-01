//! The message board in the zendo process as a component (COMP-1, COMP-4; BOARD, ADR 0021): the
//! model folds the lines of the journal that the runtime reads, keeps the threads and the leases
//! as they were, and gives each session the posts it did not see. What to deliver to which
//! session the parent decides, with the sessions it knows (COMP-7). The model holds no file:
//! each command names the folder of the journal and the place that the model read to (ADR 0028).
use crate::app::{Cmd, SESSIONS};
use crate::board::{Event, Line, SessionInfo, State};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The request ids of the questions of the board in a chat: above those of the agent.
pub const BOARD_REQUEST: u64 = 1 << 62;

/// One thing that the model asks of the journal. The runtime does the asks of a command in
/// their order, under the lock of the journal where it counts (BOARD-28).
#[derive(Clone, Debug)]
pub enum BoardAsk {
    /// Read the new lines of the journal: its source told that it changed.
    Poll,
    /// Claim each message for its session; only one zendo wins a message.
    Claim(Vec<(usize, Vec<String>)>),
    Append(Vec<Event>),
    /// The messages that the session took land: its turn ended (BOARD-9).
    Land { session: usize, ids: Vec<String> },
    /// zendo quits: no heartbeat stays behind.
    Unbeat,
}

/// The answer to a command of the board: the journal from the place that the model read to.
#[derive(Clone, Debug, Default)]
pub struct BoardNews {
    /// The id of the journal file, and the place in it after `lines`.
    pub file: u64,
    pub offset: u64,
    /// The journal is a new file, or shorter: `lines` are all its lines (ADR 0021).
    pub reset: bool,
    pub lines: Vec<Line>,
    /// The messages that this zendo won for each session.
    pub won: Vec<(usize, Vec<String>)>,
}

/// What the source of the board watches: the journal in `dir`, and the processes of the posts
/// of this repository. The source writes the heartbeat of this zendo each second, with the
/// state of each session (BOARD-10, BOARD-22).
#[derive(Clone, Debug, PartialEq)]
pub struct BoardWatch {
    pub dir: PathBuf,
    pub repo: String,
    /// The ID of each live post of this repository, its process, and the start of the process.
    pub posts: Vec<(String, u32, Option<u64>)>,
    pub sessions: Vec<SessionInfo>,
}

#[derive(Default)]
pub struct BoardLink {
    /// The folder of the journal; none: zendo has no board.
    pub dir: Option<PathBuf>,
    pub repo: String,
    offset: u64,
    /// The id of the journal file that `offset` is in: a compaction makes a new one.
    file: u64,
    pub state: State,
    /// The source told that the journal changed, and the model has not read it since.
    stirred: bool,
    /// The posts whose process runs, as the source told last.
    alive: Vec<String>,
    /// A command of the board runs: the next one goes when its answer came.
    busy: bool,
    /// What the next command asks.
    asks: Vec<BoardAsk>,
    /// The turns in a row that the board started without a question of the user (BOARD-37).
    pub turns: usize,
    pub(crate) held_shown: bool,
    /// The tasks without a target whose question is in a chat, by request id (BOARD-10).
    pub(crate) choices: HashMap<u64, String>,
    pub(crate) asked: HashSet<String>,
    /// The watched messages that the chat shows already (BOARD-21).
    pub(crate) shown: HashSet<String>,
    /// The agent session of the thread of each session, to see a new thread (BOARD-7, BOARD-15).
    threads: Vec<Option<String>>,
    /// For each session, the posts that it saw, and whether it saw them expired (BOARD-17).
    pub(crate) seen: HashMap<usize, HashMap<String, bool>>,
}

impl BoardLink {
    /// The board in the folder `dir`, for the repository with the name `repo` on the board
    /// (`board::repo_of`).
    pub fn open(dir: impl Into<PathBuf>, repo: String) -> BoardLink {
        BoardLink { dir: Some(dir.into()), repo, threads: vec![None; SESSIONS], ..Default::default() }
    }

    /// Ask the journal for one more thing with the next command.
    pub(crate) fn ask(&mut self, ask: BoardAsk) {
        if self.dir.is_some() {
            self.asks.push(ask);
        }
    }

    pub(crate) fn append(&mut self, events: Vec<Event>) {
        self.ask(BoardAsk::Append(events));
    }

    /// The command with what waits, when no command runs.
    pub(crate) fn take_command(&mut self) -> Option<Cmd> {
        let dir = self.dir.clone().filter(|_| !self.busy && !self.asks.is_empty())?;
        self.busy = true;
        Some(Cmd::Board { dir, repo: self.repo.clone(), at: (self.offset, self.file), asks: std::mem::take(&mut self.asks) })
    }

    /// Fold the lines that the runtime read. After a compaction, the state folds the new file
    /// from its start (ADR 0021).
    pub(crate) fn fold(&mut self, news: &mut BoardNews) {
        self.busy = false;
        if news.reset {
            self.state = State::default();
        }
        (self.file, self.offset) = (news.file, news.offset);
        std::mem::take(&mut news.lines).into_iter().for_each(|line| self.state.apply(line));
    }
}

/// A message of the board.
#[derive(Debug)]
pub enum Msg {
    /// The source told that the journal changed, or that a process of a post came or went:
    /// `alive` are the posts whose process runs.
    Stirred(Vec<String>),
    /// The journal answered: its new lines, and the messages that this zendo won.
    News(BoardNews),
    /// After a message: the agent session of the thread of each session, as it is now.
    Tick(Vec<Option<String>>),
    /// The turn of session `n` ended: the initiations that it took land (BOARD-9).
    TurnEnded(usize),
    /// The user asked a question: the fuse starts again (BOARD-37).
    UserAsked,
    /// zendo quits: no heartbeat stays behind (BOARD-22).
    Quit,
    /// The posts that session `n` did not see yet, at the time `now` in ms (BOARD-17).
    Context { n: usize, now: u64 },
}

/// What the board tells its parent.
#[derive(Debug)]
pub enum Out {
    /// This zendo won these messages for session `session`.
    Won { session: usize, msgs: Vec<crate::board::Msg> },
    /// No command runs and the state is the newest: the parent decides the deliveries.
    Decide,
    /// A command that goes at once, also while another one runs.
    Command(Cmd),
    /// The posts for the next question of a session.
    Context(String),
}

impl BoardLink {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Stirred(alive) => (self.stirred, self.alive) = (true, alive),
            Msg::News(mut news) => {
                self.fold(&mut news);
                let won = std::mem::take(&mut news.won).into_iter().map(|(session, ids)| (session, ids.iter().filter_map(|id| self.state.msg(id).cloned()).collect::<Vec<_>>()));
                let won: Vec<Out> = won.filter(|(_, msgs)| !msgs.is_empty()).map(|(session, msgs)| Out::Won { session, msgs }).collect();
                self.turns += won.len();
                return won;
            }
            Msg::Tick(_) if self.dir.is_none() || self.busy => {}
            Msg::Tick(_) if std::mem::take(&mut self.stirred) => self.ask(BoardAsk::Poll),
            Msg::Tick(threads) => {
                self.new_threads(threads);
                self.leases();
                return vec![Out::Decide];
            }
            Msg::TurnEnded(n) => {
                let ids = self.state.taken(&self.repo, n);
                if !ids.is_empty() {
                    self.ask(BoardAsk::Land { session: n, ids });
                }
            }
            Msg::UserAsked => (self.turns, self.held_shown) = (0, false),
            Msg::Quit => return self.dir.clone().map(|dir| Out::Command(Cmd::Board { dir, repo: self.repo.clone(), at: (self.offset, self.file), asks: vec![BoardAsk::Unbeat] })).into_iter().collect(),
            Msg::Context { n, now } => return vec![Out::Context(self.posts_context(n, now))],
        }
        Vec::new()
    }

    /// A new thread in a session ends its channels and its posts (BOARD-7, BOARD-15).
    fn new_threads(&mut self, threads: Vec<Option<String>>) {
        for (n, now) in threads.into_iter().enumerate().take(self.threads.len()) {
            let before = self.threads[n].clone();
            if before.is_some() && now.is_some() && now != before {
                let repo = self.repo.clone();
                self.append(vec![Event::ThreadEnd { repo, session: n }]);
            }
            if now.is_some() {
                self.threads[n] = now;
            }
        }
    }

    /// The lease of a post ends with its process, and goes on when the process runs again after a
    /// restart (BOARD-30, BOARD-31): the source told which posts have a running process.
    fn leases(&mut self) {
        let (alive, repo) = (&self.alive, &self.repo);
        let ev: Vec<Event> = self.state.live_posts().filter(|p| p.post.repo == *repo && p.post.pid.is_some()).filter_map(|p| {
            let id = p.post.id.clone();
            match (alive.contains(&id), p.expired()) {
                (false, false) => Some(Event::Expired { post: id }),
                (true, true) => Some(Event::Renewed { post: id }),
                _ => None,
            }
        }).collect();
        if !ev.is_empty() {
            self.append(ev);
        }
    }

    /// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
    /// them, as context of its next question (BOARD-17). The source of the board beats each
    /// second for this repository: its newest heartbeat is of `now`.
    fn posts_context(&mut self, n: usize, now: u64) -> String {
        let beat = Some(now);
        let seen = self.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self.state.live_posts() {
            let lease = p.lease(now, if p.post.repo == self.repo { beat } else { Some(now) });
            let new = match seen.get(&p.post.id) {
                None => true,
                Some(expired) => !*expired && !lease.live,
            };
            if new {
                seen.insert(p.post.id.clone(), !lease.live);
                let state = if lease.live { "lease live".to_string() } else { format!("lease expired {} s ago", now.saturating_sub(lease.since) / 1000) };
                lines.push(format!("- {} · post {} · session {} of {}: {} ({state})", p.post.resource, p.post.id, p.post.session, p.post.repo, p.post.text));
            }
        }
        lines.extend(self.tombstones(n));
        if lines.is_empty() { String::new() } else { format!("Board posts about shared resources of the machine:\n{}\n", lines.join("\n")) }
    }

    /// The posts of session `n` that another session tombstoned, once (BOARD-35).
    fn tombstones(&mut self, n: usize) -> Vec<String> {
        let seen = self.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self.state.history().filter(|p| p.post.repo == self.repo && p.post.session == n) {
            let Some(crate::board::End::Tombstone { repo, session }) = &p.end else { continue };
            if seen.insert(format!("tombstone {}", p.post.id), true).is_none() {
                lines.push(format!("- your post {} about {} was tombstoned by session {session} of {repo}: post again if you still use it", p.post.id, p.post.resource));
            }
        }
        lines
    }
}

#[cfg(test)]
#[path = "board_link_tests.rs"]
mod tests;
