//! The messages of the board link (BOARD, ADR 0021).
use super::*;

/// A message of the board.
#[derive(Debug)]
pub enum Msg {
    /// The board is in the folder `dir`, for the repository with the name `repo` on the board:
    /// the start tells it (ADR 0021).
    Open { dir: std::path::PathBuf, repo: String },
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
    /// Its id: an agent session, or a fork of one (FORK-18).
    pub id: usize,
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
