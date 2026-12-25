//! The message board in the zendo process as a component (COMP-1, COMP-4; BOARD, ADR 0021): the
//! model folds the lines of the journal that the runtime reads, decides what to deliver to which
//! session, keeps the threads and the leases, and gives each session the posts it did not see.
//! The parent tells it the sessions as they are (COMP-7). The model holds no file and no place in
//! the journal: each ask is a command with a ticket at once, and the journal worker of the runtime
//! keeps the place, reads and appends, and sends the lines in their order (ADR 0028).
mod msg;
use crate::core::shared::SESSIONS;
use crate::core::shared::board;
pub use crate::core::shared::board::{BoardAsk, Cmd};
use crate::core::shared::board::{Event, FUSE, How, SessionInfo, State};
pub use msg::{Msg, Out, Session};
use std::collections::{HashMap, HashSet};
use std::mem;
use std::path::PathBuf;

/// The request ids of the questions of the board in a chat: above those of the agent.
pub const BOARD_REQUEST: u64 = 1 << 62;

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
    state: State,
    /// The source told that the journal changed, and the model has not read it since.
    stirred: bool,
    /// The posts whose process runs, as the source told last.
    alive: Vec<String>,
    /// The ticket of the last ask (TICKET-1).
    ticket: u64,
    /// The tickets of the asks whose answer the model waits for. While one waits, the state is
    /// not the newest, and the model decides no delivery on it.
    waiting: HashSet<u64>,
    /// The turns in a row that the board started without a question of the user (BOARD-37).
    turns: usize,
    pub(in crate::core::agent::board_link) held_shown: bool,
    /// The sessions whose deliveries the fuse holds now (BOARD-37).
    held: Vec<usize>,
    /// The tasks without a target whose question is in a chat, by request id (BOARD-10).
    pub(in crate::core::agent::board_link) choices: HashMap<u64, String>,
    pub(in crate::core::agent::board_link) asked: HashSet<String>,
    /// The watched messages that the chat shows already (BOARD-21).
    pub(in crate::core::agent::board_link) shown: HashSet<String>,
    /// The agent session of the thread of each session, to see a new thread (BOARD-7, BOARD-15).
    threads: Vec<Option<String>>,
    /// For each session, the posts that it saw, and whether it saw them expired (BOARD-17).
    pub(in crate::core::agent::board_link) seen: HashMap<usize, HashMap<String, bool>>,
}

impl BoardLink {
    /// The folder of the board, while zendo has one.
    pub fn dir(&self) -> Option<PathBuf> {
        self.dir.clone()
    }

    /// The repository on the board.
    pub fn repo(&self) -> String {
        self.repo.clone()
    }

    /// The live posts, each with whether its lease expired (BOARD-17).
    pub fn posts(&self) -> Vec<bool> {
        self.state.live_posts().map(|p| p.expired()).collect()
    }

    /// The number of the posts of the recent history (BOARD-17).
    pub fn history(&self) -> usize {
        self.state.history().count()
    }

    /// The board holds the message `id`.
    pub fn has(&self, id: &str) -> bool {
        self.state.msg(id).is_some()
    }

    /// The ids of the messages of this repository that zendo session `r` took.
    pub fn taken(&self, r: usize) -> Vec<String> {
        self.state.taken(&self.repo, r)
    }

    /// zendo has a board: the start told its folder (ADR 0021).
    pub fn opened(&self) -> bool {
        self.dir.is_some()
    }

    /// What the source watches while zendo has a board, with the zendo sessions `sessions`: the
    /// journal, the processes of the live posts of this repository, and the heartbeat with the
    /// sessions (ADR 0021, BOARD-22). None without a board.
    pub fn watch(&self, sessions: Vec<SessionInfo>) -> Option<BoardWatch> {
        let dir = self.dir.clone()?;
        let posts = self
            .state
            .live_posts()
            .filter(|p| p.post.repo == self.repo)
            .filter_map(|p| Some((p.post.id.clone(), p.post.pid?, p.post.start)))
            .collect();
        Some(BoardWatch {
            dir,
            repo: self.repo.clone(),
            posts,
            sessions,
        })
    }

    /// The fuse holds deliveries to session `n` (BOARD-37).
    pub fn holds(&self, n: usize) -> bool {
        self.held.contains(&n)
    }

    /// The board in the folder `dir`, for the repository with the name `repo` on the board
    /// (`board::repo_of`).
    pub fn open(dir: impl Into<PathBuf>, repo: String) -> BoardLink {
        BoardLink {
            dir: Some(dir.into()),
            repo,
            threads: vec![None; SESSIONS],
            ..Default::default()
        }
    }

    /// The command of one ask of the journal, at once, with a ticket of its own. None without a
    /// board.
    fn ask(&mut self, ask: BoardAsk) -> Option<Out> {
        let dir = self.dir.clone()?;
        self.ticket += 1;
        self.waiting.insert(self.ticket);
        Some(Out::Command(Cmd {
            dir,
            ticket: self.ticket,
            ask,
        }))
    }

    fn append(&mut self, events: Vec<Event>) -> Option<Out> {
        self.ask(BoardAsk::Append(events))
    }

    /// The answer of the ask `ticket`: the messages that this zendo won go to their sessions.
    fn done(&mut self, ticket: u64, won: Vec<(usize, Vec<String>)>) -> Vec<Out> {
        if !self.waiting.remove(&ticket) {
            return Vec::new();
        }
        let won = won.into_iter().map(|(session, ids)| {
            (
                session,
                ids.iter()
                    .filter_map(|id| self.state.msg(id).cloned())
                    .collect::<Vec<_>>(),
            )
        });
        let won: Vec<Out> = won
            .filter(|(_, msgs)| !msgs.is_empty())
            .map(|(session, msgs)| Out::Won { session, msgs })
            .collect();
        self.turns += won.len();
        won
    }
}

impl BoardLink {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            // The tickets go on over a new board: an answer for the board before is old.
            Msg::Open { dir, repo } => {
                *self = BoardLink {
                    ticket: self.ticket,
                    ..BoardLink::open(dir, repo)
                }
            }
            Msg::Stirred(alive) => (self.stirred, self.alive) = (true, alive),
            // The lines of the journal fold in their order; after a compaction, the state folds
            // the new file from its start (ADR 0021).
            Msg::Events(lines) => lines.into_iter().for_each(|line| self.state.apply(line)),
            Msg::Restart(lines) => self.state = State::fold(lines),
            Msg::Done { ticket, won } => return self.done(ticket, won),
            Msg::Tick { .. } if self.dir.is_none() || !self.waiting.is_empty() => {}
            Msg::Tick { .. } if mem::take(&mut self.stirred) => {
                return self.ask(BoardAsk::Poll).into_iter().collect();
            }
            Msg::Tick { sessions, offline } => return self.tick(sessions, offline),
            Msg::Reply { request, to } => match self.choices.remove(&request) {
                Some(msg) => {
                    return self
                        .append(vec![Event::Choice { msg, to }])
                        .into_iter()
                        .chain([Out::Replied])
                        .collect();
                }
                None if request >= BOARD_REQUEST => return vec![Out::Replied],
                None => {}
            },
            Msg::TurnEnded(n) => {
                let ids = self.state.taken(&self.repo, n);
                if !ids.is_empty() {
                    return self
                        .ask(BoardAsk::Land { session: n, ids })
                        .into_iter()
                        .collect();
                }
            }
            Msg::UserAsked => {
                (self.turns, self.held_shown) = (0, false);
                self.held.clear();
            }
            Msg::Quit => return self.ask(BoardAsk::Unbeat).into_iter().collect(),
            Msg::Context { n, now } => return vec![Out::Context(self.posts_context(n, now))],
        }
        Vec::new()
    }

    /// A tick on the newest state: the deliveries, the watched messages, the questions of the
    /// tasks without a target, the ends of the threads and the leases of the posts.
    fn tick(&mut self, sessions: Vec<Session>, offline: bool) -> Vec<Out> {
        self.held.clear();
        let mut out = if offline {
            Vec::new()
        } else {
            self.deliver(&sessions)
        };
        out.extend(self.watched(&sessions));
        out.extend(self.choose());
        out.extend(
            self.new_threads(
                sessions
                    .into_iter()
                    .filter(|s| s.id < SESSIONS)
                    .map(|s| s.thread)
                    .collect(),
            ),
        );
        out.extend(self.leases());
        out
    }

    /// Each session that waits for nothing claims its waiting messages; the ones that this zendo
    /// wins come back with the answer of the journal. Offline, no agent runs: the messages wait
    /// for a zendo that can deliver them (BOARD-1 to BOARD-3, BOARD-37).
    fn deliver(&mut self, sessions: &[Session]) -> Vec<Out> {
        let running = |n: usize| sessions.iter().any(|s| s.id == n && s.running);
        let mut claims = Vec::new();
        let mut out = Vec::new();
        for r in sessions.iter().filter(|s| s.ready).map(|s| s.id) {
            let ids: Vec<String> = self
                .state
                .pending(&self.repo, r, &running)
                .iter()
                .map(|m| m.id.clone())
                .collect();
            if ids.is_empty() {
                continue;
            }
            // The fuse holds the messages after FUSE turns in a row that the board started.
            if self.turns >= FUSE {
                self.held.push(r);
                if !mem::replace(&mut self.held_shown, true) {
                    out.push(Out::Held(r));
                }
                continue;
            }
            claims.push((r, ids));
        }
        if !claims.is_empty() {
            out.extend(self.ask(BoardAsk::Claim(claims)));
        }
        out
    }

    /// The messages that a watch printed, once each (BOARD-21).
    fn watched(&mut self, sessions: &[Session]) -> Vec<Out> {
        let mut out = Vec::new();
        for r in sessions.iter().map(|s| s.id) {
            for m in self.state.taken_as(&self.repo, r, How::Watched) {
                if self.shown.insert(m.id.clone()) {
                    out.push(Out::Watched {
                        session: r,
                        msg: m.clone(),
                    });
                }
            }
        }
        out
    }

    /// A task without a target from a session of this repository: a question of its chat, with a
    /// request id above those of the agent (BOARD-10).
    fn choose(&mut self) -> Vec<Out> {
        let open: Vec<board::Msg> = self
            .state
            .msgs
            .iter()
            .map(|(_, m)| m)
            .filter(|m| {
                m.repo == self.repo
                    && m.to.is_none()
                    && self.state.choice(&m.id).is_none()
                    && !self.asked.contains(&m.id)
            })
            .cloned()
            .collect();
        open.into_iter()
            .map(|msg| {
                self.asked.insert(msg.id.clone());
                let request = BOARD_REQUEST + self.asked.len() as u64;
                self.choices.insert(request, msg.id.clone());
                Out::Ask { request, msg }
            })
            .collect()
    }

    /// A new thread in a session ends its channels and its posts (BOARD-7, BOARD-15).
    fn new_threads(&mut self, threads: Vec<Option<String>>) -> Vec<Out> {
        let mut out = Vec::new();
        for (n, now) in threads.into_iter().enumerate().take(self.threads.len()) {
            let before = self.threads[n].clone();
            if before.is_some() && now.is_some() && now != before {
                let repo = self.repo.clone();
                out.extend(self.append(vec![Event::ThreadEnd { repo, session: n }]));
            }
            if now.is_some() {
                self.threads[n] = now;
            }
        }
        out
    }
}

mod posts;

#[cfg(test)]
#[path = "board_link_tests.rs"]
mod tests;
