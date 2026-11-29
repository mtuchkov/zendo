//! The message board in the zendo process (BOARD, ADR 0021): the model folds the lines of the
//! journal that the runtime reads, decides what to deliver, to land, to beat and which leases
//! end, and asks the runtime to write it. The model holds no file: each command names the
//! folder of the journal and the place that the model read to (ADR 0028).
use super::*;
use crate::board::{Event, Line, SessionInfo, State};
use std::collections::{HashMap, HashSet};

/// The request ids of the questions of the board in a chat: above those of the agent.
pub(crate) const BOARD_REQUEST: u64 = 1 << 62;

/// One thing that the model asks of the journal. The runtime does the asks of a command in
/// their order, under the lock of the journal where it counts (BOARD-28).
#[derive(Clone, Debug)]
pub enum BoardAsk {
    /// Tell which of the posts run: the ID of the post, its process, and the start of the
    /// process.
    Poll { posts: Vec<(String, u32, Option<u64>)> },
    /// Claim each message for its session; only one zendo wins a message.
    Claim(Vec<(usize, Vec<String>)>),
    Append(Vec<Event>),
    /// The messages that the session took land: its turn ended (BOARD-9).
    Land { session: usize, ids: Vec<String> },
    /// The heartbeat of this zendo with the state of each session (BOARD-22).
    Beat(Vec<SessionInfo>),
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
    /// The time of the answer on the clock of the wall, in milliseconds.
    pub now: u64,
    /// The newest heartbeat of a zendo of this repository.
    pub beat: Option<u64>,
    /// For a poll: the posts whose process runs.
    pub alive: Option<Vec<String>>,
    /// The messages that this zendo won for each session.
    pub won: Vec<(usize, Vec<String>)>,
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
    polled: Option<Instant>,
    beat: Option<Instant>,
    /// The time of the last answer of the journal, and the newest heartbeat that it told.
    told: (u64, Option<u64>),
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
    fn fold(&mut self, news: &mut BoardNews) {
        self.busy = false;
        if news.reset {
            self.state = State::default();
        }
        (self.file, self.offset, self.told) = (news.file, news.offset, (news.now, news.beat));
        std::mem::take(&mut news.lines).into_iter().for_each(|line| self.state.apply(line));
    }
}

impl App {
    /// The agent of session `n` runs: a thread with an agent session, or Claude Code (BOARD-3).
    pub(crate) fn board_running(&self, n: usize) -> bool {
        self.cli.running(n) || self.threads.get(&session_key(n)).is_some_and(|t| t.session.is_some())
    }

    /// The time of the next poll of the journal.
    pub(crate) fn board_at(&self) -> Option<Instant> {
        let open = self.board.dir.is_some() && !self.board.busy;
        open.then(|| self.board.polled.map_or(self.now.instant, |at| at + Duration::from_millis(250)))
    }

    /// Each tick: ask the journal for its new lines, and which posts run. What follows from
    /// them is in `board_news`.
    pub fn board_tick(&mut self) {
        if self.board.dir.is_none() || self.board.busy || self.board.polled.is_some_and(|t| self.now.since(t) < Duration::from_millis(250)) {
            return;
        }
        self.board.polled = Some(self.now.instant);
        let repo = &self.board.repo;
        let posts = self.board.state.live_posts().filter(|p| p.post.repo == *repo).filter_map(|p| Some((p.post.id.clone(), p.post.pid?, p.post.start))).collect();
        self.board.ask(BoardAsk::Poll { posts });
    }

    /// The journal answered. After a poll: deliver, show the watched messages, ask the user to
    /// choose; each second: beat, see new threads, keep the leases. The messages that this zendo
    /// won go to their sessions.
    pub(crate) fn board_news(&mut self, mut news: BoardNews) {
        self.board.fold(&mut news);
        for (session, ids) in std::mem::take(&mut news.won) {
            let won: Vec<crate::board::Msg> = ids.iter().filter_map(|id| self.board.state.msg(id).cloned()).collect();
            if !won.is_empty() {
                self.board.turns += 1;
                self.board_send(session, &won);
            }
        }
        let Some(alive) = news.alive else { return };
        self.board_deliver();
        self.board_watched();
        self.board_choose();
        if self.board.beat.is_some_and(|t| self.now.since(t) < Duration::from_secs(1)) {
            return;
        }
        self.board.beat = Some(self.now.instant);
        self.board_beat();
        self.board_threads();
        self.board_leases(&alive);
    }

    /// The heartbeat with the state of each session (BOARD-10, BOARD-22).
    fn board_beat(&mut self) {
        let sessions = (0..SESSIONS).map(|n| SessionInfo { id: n, name: self.session_name(n).unwrap_or_default(), state: self.board_state(n).into() }).collect();
        self.board.ask(BoardAsk::Beat(sessions));
    }

    pub(crate) fn board_state_name(&self, n: usize) -> &'static str {
        self.board_state(n)
    }

    fn board_state(&self, n: usize) -> &'static str {
        let t = self.threads.get(&session_key(n));
        match () {
            _ if self.cli.running(n) => "claude code",
            _ if t.is_some_and(|t| t.busy.is_some()) => "works",
            _ if t.is_some_and(|t| t.asking().is_some()) => "waits",
            _ if t.is_some_and(|t| t.session.is_some()) => "idle",
            _ => "no thread",
        }
    }

    /// zendo quits: no heartbeat stays behind, so the watches end (BOARD-22). The command goes
    /// at once, also while another one runs: the runtime does them in their order.
    pub fn board_quit(&mut self) {
        if let Some(dir) = self.board.dir.clone() {
            self.out.push(Cmd::Board { dir, repo: self.board.repo.clone(), at: (self.board.offset, self.board.file), asks: vec![BoardAsk::Unbeat] });
        }
    }

    /// A new thread in a session ends its channels and its posts (BOARD-7, BOARD-15).
    fn board_threads(&mut self) {
        for n in 0..SESSIONS {
            let now = self.threads.get(&session_key(n)).and_then(|t| t.session.clone());
            let before = self.board.threads.get(n).cloned().flatten();
            if before.is_some() && now.is_some() && now != before {
                let repo = self.board.repo.clone();
                self.board.append(vec![Event::ThreadEnd { repo, session: n }]);
            }
            if now.is_some() && n < self.board.threads.len() {
                self.board.threads[n] = now;
            }
        }
    }

    /// The lease of a post ends with its process, and goes on when the process runs again after a
    /// restart (BOARD-30, BOARD-31). `alive` are the posts whose process runs, as the runtime
    /// told.
    fn board_leases(&mut self, alive: &[String]) {
        let repo = self.board.repo.clone();
        let ev: Vec<Event> = self
            .board
            .state
            .live_posts()
            .filter(|p| p.post.repo == repo)
            .filter_map(|p| {
                p.post.pid?;
                let id = p.post.id.clone();
                match (alive.contains(&id), p.expired()) {
                    (false, false) => Some(Event::Expired { post: id }),
                    (true, true) => Some(Event::Renewed { post: id }),
                    _ => None,
                }
            })
            .collect();
        if !ev.is_empty() {
            self.board.append(ev);
        }
    }

    /// The turn of session `n` ended: the initiations that it took land (BOARD-9).
    pub(crate) fn board_turn_ended(&mut self, n: usize) {
        let ids = self.board.state.taken(&self.board.repo, n);
        if !ids.is_empty() {
            self.board.ask(BoardAsk::Land { session: n, ids });
        }
    }

    /// The user asked a question: the fuse starts again (BOARD-37).
    pub(crate) fn board_user_asked(&mut self) {
        self.board.turns = 0;
        self.board.held_shown = false;
    }

    /// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
    /// them, as context of its next question (BOARD-17).
    pub fn board_posts_context(&mut self, n: usize) -> String {
        // The time and the newest heartbeat of the repository, as the last answer of the
        // journal told them; before the first answer, the time of this step.
        let step = self.now.local.timestamp_millis().max(0) as u64;
        let now = self.board.told.0.max(step);
        let beat = self.board.told.1.or(Some(now));
        let seen = self.board.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self.board.state.live_posts() {
            let lease = p.lease(now, if p.post.repo == self.board.repo { beat } else { Some(now) });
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
        lines.extend(self.board_tombstones(n));
        if lines.is_empty() { String::new() } else { format!("Board posts about shared resources of the machine:\n{}\n", lines.join("\n")) }
    }

    /// The posts of session `n` that another session tombstoned, once (BOARD-35).
    fn board_tombstones(&mut self, n: usize) -> Vec<String> {
        let seen = self.board.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self.board.state.history().filter(|p| p.post.repo == self.board.repo && p.post.session == n) {
            let Some(crate::board::End::Tombstone { repo, session }) = &p.end else { continue };
            if seen.insert(format!("tombstone {}", p.post.id), true).is_none() {
                lines.push(format!("- your post {} about {} was tombstoned by session {session} of {repo}: post again if you still use it", p.post.id, p.post.resource));
            }
        }
        lines
    }
}
