//! The message board in the zendo process as a component (COMP-1, COMP-4; BOARD, ADR 0021): the
//! model folds the lines of the journal that the runtime reads, decides what to deliver to which
//! session, keeps the threads and the leases, and gives each session the posts it did not see.
//! The parent tells it the sessions as they are (COMP-7). The model holds no file:
//! each command names the folder of the journal and the place that the model read to (ADR 0028).
mod cmd;
pub use cmd::{Again, BoardAsk, Cmd};
use crate::core::shared::SESSIONS;
use crate::board::{Event, Line, SessionInfo, State};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The request ids of the questions of the board in a chat: above those of the agent.
pub const BOARD_REQUEST: u64 = 1 << 62;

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
    /// The command failed: what it asked and the board takes twice (`BoardAsk::again`).
    pub again: Vec<Again>,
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
    dir: Option<PathBuf>,
    repo: String,
    offset: u64,
    /// The id of the journal file that `offset` is in: a compaction makes a new one.
    file: u64,
    state: State,
    /// The source told that the journal changed, and the model has not read it since.
    stirred: bool,
    /// The posts whose process runs, as the source told last.
    alive: Vec<String>,
    /// A command of the board runs: the next one goes when its answer came.
    busy: bool,
    /// The asks of the last command went again after its failure: they go again one time.
    again: bool,
    /// What the next command asks.
    asks: Vec<BoardAsk>,
    /// The turns in a row that the board started without a question of the user (BOARD-37).
    pub turns: usize,
    pub(in crate::core::board_link) held_shown: bool,
    /// The tasks without a target whose question is in a chat, by request id (BOARD-10).
    pub(in crate::core::board_link) choices: HashMap<u64, String>,
    pub(in crate::core::board_link) asked: HashSet<String>,
    /// The watched messages that the chat shows already (BOARD-21).
    pub(in crate::core::board_link) shown: HashSet<String>,
    /// The agent session of the thread of each session, to see a new thread (BOARD-7, BOARD-15).
    threads: Vec<Option<String>>,
    /// For each session, the posts that it saw, and whether it saw them expired (BOARD-17).
    pub(in crate::core::board_link) seen: HashMap<usize, HashMap<String, bool>>,
}

impl BoardLink {
    pub fn dir(&self) -> &Option<PathBuf> {
        &self.dir
    }

    pub fn repo(&self) -> &String {
        &self.repo
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// The board in the folder `dir`, for the repository with the name `repo` on the board
    /// (`board::repo_of`).
    pub fn open(dir: impl Into<PathBuf>, repo: String) -> BoardLink {
        BoardLink { dir: Some(dir.into()), repo, threads: vec![None; SESSIONS], ..Default::default() }
    }

    /// Ask the journal for one more thing with the next command.
    fn ask(&mut self, ask: BoardAsk) {
        if self.dir.is_some() {
            self.asks.push(ask);
        }
    }

    fn append(&mut self, events: Vec<Event>) {
        self.ask(BoardAsk::Append(events));
    }

    /// The command with what waits, when no command runs.
    fn take_command(&mut self) -> Option<Cmd> {
        let dir = self.dir.clone().filter(|_| !self.busy && !self.asks.is_empty())?;
        self.busy = true;
        Some(Cmd { dir, repo: self.repo.clone(), at: (self.offset, self.file), asks: std::mem::take(&mut self.asks) })
    }

    /// Fold the lines that the runtime read. After a compaction, the state folds the new file
    /// from its start (ADR 0021).
    fn fold(&mut self, news: &mut BoardNews) {
        self.busy = false;
        let again = std::mem::take(&mut news.again);
        if !std::mem::replace(&mut self.again, !again.is_empty()) {
            again.into_iter().for_each(|again| self.ask(again.ask()));
        }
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
    /// After a message: each session as it is now.
    Tick { sessions: Vec<Session>, offline: bool },
    /// The answer to a question of the board: the session that takes the task, or none (BOARD-10,
    /// BOARD-12).
    Reply { request: u64, to: Option<usize> },
    /// The turn of session `n` ended: the initiations that it took land (BOARD-9).
    TurnEnded(usize),
    /// The user asked a question: the fuse starts again (BOARD-37).
    UserAsked,
    /// zendo quits: no heartbeat stays behind (BOARD-22).
    Quit,
    /// After a message: the command with what waits goes, when no command runs.
    Send,
    /// The posts that session `n` did not see yet, at the time `now` in ms (BOARD-17).
    Context { n: usize, now: u64 },
}

/// A session as the parent knows it (COMP-7).
#[derive(Clone, Debug, Default)]
pub struct Session {
    /// The agent session of its thread.
    pub thread: Option<String>,
    /// It waits for nothing: no answer runs and no question waits, or Claude Code runs.
    pub ready: bool,
    /// An agent runs in it: a thread with an agent session, or Claude Code (BOARD-3).
    pub running: bool,
}

/// What the board tells its parent.
#[derive(Debug)]
pub enum Out {
    /// This zendo won these messages for session `session`.
    Won { session: usize, msgs: Vec<crate::board::Msg> },
    /// The fuse holds the messages of session `session`: tell the user once (BOARD-37).
    Held(usize),
    /// A message that a watch printed, for the chat of session `session`, once (BOARD-21).
    Watched { session: usize, msg: crate::board::Msg },
    /// A task without a target: the chat of its session asks which session takes it (BOARD-10).
    Ask { request: u64, msg: crate::board::Msg },
    /// The reply was for a question of the board.
    Replied,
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
            Msg::Tick { .. } if self.dir.is_none() || self.busy => {}
            Msg::Tick { .. } if std::mem::take(&mut self.stirred) => self.ask(BoardAsk::Poll),
            Msg::Tick { sessions, offline } => {
                let mut out = if offline { Vec::new() } else { self.deliver(&sessions) };
                out.extend(self.watched());
                out.extend(self.choose());
                self.new_threads(sessions.into_iter().map(|s| s.thread).collect());
                self.leases();
                return out;
            }
            Msg::Reply { request, to } => match self.choices.remove(&request) {
                Some(msg) => {
                    self.append(vec![Event::Choice { msg, to }]);
                    return vec![Out::Replied];
                }
                None if request >= BOARD_REQUEST => return vec![Out::Replied],
                None => {}
            },
            Msg::TurnEnded(n) => {
                let ids = self.state.taken(&self.repo, n);
                if !ids.is_empty() {
                    self.ask(BoardAsk::Land { session: n, ids });
                }
            }
            Msg::UserAsked => (self.turns, self.held_shown) = (0, false),
            Msg::Quit => return self.dir.clone().map(|dir| Out::Command(Cmd { dir, repo: self.repo.clone(), at: (self.offset, self.file), asks: vec![BoardAsk::Unbeat] })).into_iter().collect(),
            Msg::Context { n, now } => return vec![Out::Context(self.posts_context(n, now))],
            Msg::Send => return self.take_command().map(Out::Command).into_iter().collect(),
        }
        Vec::new()
    }

    /// Each session that waits for nothing claims its waiting messages; the ones that this zendo
    /// wins come back with the answer of the journal. Offline, no agent runs: the messages wait
    /// for a zendo that can deliver them (BOARD-1 to BOARD-3, BOARD-37).
    fn deliver(&mut self, sessions: &[Session]) -> Vec<Out> {
        let running = |n: usize| sessions.get(n).is_some_and(|s| s.running);
        let mut claims = Vec::new();
        let mut out = Vec::new();
        for (r, _) in sessions.iter().enumerate().filter(|(_, s)| s.ready) {
            let ids: Vec<String> = self.state.pending(&self.repo, r, &running).iter().map(|m| m.id.clone()).collect();
            if ids.is_empty() {
                continue;
            }
            // The fuse holds the messages after FUSE turns in a row that the board started.
            if self.turns >= crate::board::FUSE {
                if !std::mem::replace(&mut self.held_shown, true) {
                    out.push(Out::Held(r));
                }
                continue;
            }
            claims.push((r, ids));
        }
        if !claims.is_empty() {
            self.ask(BoardAsk::Claim(claims));
        }
        out
    }

    /// The messages that a watch printed, once each (BOARD-21).
    fn watched(&mut self) -> Vec<Out> {
        let mut out = Vec::new();
        for r in 0..SESSIONS {
            for m in self.state.taken_as(&self.repo, r, crate::board::How::Watched) {
                if self.shown.insert(m.id.clone()) {
                    out.push(Out::Watched { session: r, msg: m.clone() });
                }
            }
        }
        out
    }

    /// A task without a target from a session of this repository: a question of its chat, with a
    /// request id above those of the agent (BOARD-10).
    fn choose(&mut self) -> Vec<Out> {
        let open: Vec<crate::board::Msg> = self.state.msgs.iter().map(|(_, m)| m).filter(|m| m.repo == self.repo && m.to.is_none() && self.state.choice(&m.id).is_none() && !self.asked.contains(&m.id)).cloned().collect();
        open.into_iter().map(|msg| {
            self.asked.insert(msg.id.clone());
            let request = BOARD_REQUEST + self.asked.len() as u64;
            self.choices.insert(request, msg.id.clone());
            Out::Ask { request, msg }
        }).collect()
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

}

#[path = "board_posts.rs"]
mod posts;

#[cfg(test)]
#[path = "board_link_tests.rs"]
mod tests;
