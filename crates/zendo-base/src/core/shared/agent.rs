//! What the core and the runtime pass about the agent: the commands that zendo sends to it and the
//! events that it sends back (ADR 0028). The process of the agent, its pipes and its protocol are
//! in `crate::agent`; this module names none of them.

mod after;
pub mod api;
mod attach;
mod chat_files;
mod forks;
mod held;
mod keys;
mod name_prompt;
mod names_out;
mod questions;
mod review;
mod side_out;
mod steer;
mod tab;
mod tool;
mod work_out;

pub use after::AfterFacts;
pub use attach::{Attachment, image_mime};
pub use chat_files::{ChatAsk, ChatRead};
pub use forks::{FORK_ASK, ForkCmd, ForkEdit, ForkPermission, ForkTold};
pub use held::Held;
pub use keys::{
    CHAT_KEY, NEW_KEY, fork_id, fork_key, is_side, is_tab, key_of_id, session_key, session_of,
    side_key, strip_fork, strip_side,
};
pub use name_prompt::name_prompt;
pub use names_out::{NameMsg, NameOut, NamesOut};
pub use questions::{Pick, Question};
pub use review::{JobsView, Review, ReviewsView};
pub use side_out::SideOut;
pub use steer::{Priority, SteerOutcome, SteerText, Steering, Way, ZendoMeta, wire_id};
pub use tab::{MOST_TABS, SidesView, TAB_CONFIRM, Tab};
pub use tool::{ToolInfo, ToolState};
pub use work_out::{JobsOut, ProcessesOut, TitlesOut};

use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Cmd {
    /// Send a prompt in the thread of `key` (a note path).
    /// `known` is a session id saved from an earlier run.
    /// `attach`: files and images that go with the prompt. `reads`: the notes that the question
    /// reads, attached or named in its text: it goes when their writes end (COMMAND-7, S72-9).
    Prompt {
        key: String,
        known: Option<String>,
        text: String,
        attach: Vec<Attachment>,
        reads: Vec<PathBuf>,
    },
    /// Open the session of `key` before the first prompt: an earlier session replays its
    /// messages, and the agent sends its commands.
    Open {
        key: String,
        known: Option<String>,
    },
    /// Answer a permission request. `None` cancels it.
    Answer {
        request: u64,
        option: Option<String>,
    },
    /// Answer a question of the agent with the picks of the user. `None` cancels it (ACT-4).
    Reply {
        request: u64,
        picks: Option<Vec<Pick>>,
    },
    Cancel {
        key: String,
    },
    /// Forget the thread of `key`; the next prompt starts a new session.
    Forget {
        key: String,
    },
    /// Fork the session `from` into a new thread `key`, with the MCP servers of the thread
    /// `servers_of`; a `read_only` fork answers no to each permission (ADR 0032, ASIDE-1, ASIDE-2).
    /// The answer, `Event::Forked`, names `ticket` and `from` (TICKET-1, FORK-25).
    Fork {
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
        ticket: u64,
    },
    /// Start a new session for `key` with the model of the agent that `model` names, if the agent
    /// has one; else with its default model (NAMES-12, NAMES-13).
    Model {
        key: String,
        model: String,
    },
    /// A message for the turn that runs in the thread of `key`, in the wire form that the core
    /// decided: its priority, the part for the adapter of zendo, and the text; the answer comes
    /// back with `ticket` (INTER-1, INTER-7, COMP-6).
    Steer {
        key: String,
        ticket: String,
        priority: Priority,
        zendo: Option<ZendoMeta>,
        prompt: Vec<SteerText>,
    },
}

/// What the agent told of the parent of a copy (`_meta.zendo.fork` of the adapter of zendo): the
/// session that it copied, and the start of the last user message of the copy, if it read one
/// (FORK-25).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkParent {
    pub parent: String,
    pub last_user: Option<String>,
}

/// The texts that a thread sent last, one of which a copy of its session ends with; `replayed`:
/// its user messages as the agent replayed them after a restart, where joined messages may hold
/// it anywhere (FORK-25).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SentTexts {
    pub texts: Vec<String>,
    pub replayed: bool,
}

#[derive(Clone, Debug)]
pub struct DiffView {
    pub path: PathBuf,
    pub old: Option<String>,
    pub new: String,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub allow: bool,
    pub always: bool,
}

#[derive(Clone, Debug)]
pub enum Event {
    Ready {
        agent: String,
        can_load: bool,
        can_image: bool,
        can_fork: bool,
    },
    Session {
        key: String,
        id: String,
        resumed: bool,
    },
    /// The answer to `Cmd::Fork` with `ticket`: the thread `key` got the copy `id` of the session
    /// `from`, and what the agent told of its parent, where it told it (ASIDE-1, TICKET-1,
    /// FORK-25).
    Forked {
        key: String,
        id: String,
        ticket: u64,
        from: String,
        told: Option<ForkParent>,
    },
    UserText {
        key: String,
        text: String,
    },
    /// History replayed while an earlier thread loads.
    Replay {
        key: String,
        user: bool,
        text: String,
    },
    Text {
        key: String,
        text: String,
    },
    Thought {
        key: String,
    },
    /// A tool call or its update. An update leaves out what did not change.
    Tool {
        key: String,
        id: String,
        title: String,
        kind: String,
        state: ToolState,
        info: ToolInfo,
    },
    Permission {
        key: String,
        request: u64,
        title: String,
        kind: String,
        diffs: Vec<DiffView>,
        choices: Vec<Choice>,
    },
    /// The agent asks the user questions with choices; `Cmd::Reply` answers them (ACT-4).
    Question {
        key: String,
        request: u64,
        questions: Vec<Question>,
    },
    /// A shell command was blocked by policy.
    Blocked {
        key: String,
        title: String,
    },
    TurnEnd {
        key: String,
        stop: String,
    },
    Error {
        key: Option<String>,
        text: String,
    },
    /// The agent cannot make the fork of `key` at all: it does not fork, or it has no read-only mode
    /// for a read-only fork (ASIDE-6).
    Refused {
        key: String,
        text: String,
    },
    Exited {
        text: String,
    },
    /// The slash commands of the agent: name, description, and the hint of its input.
    Commands {
        list: Vec<Command>,
    },
    /// What the agent announced about the messages during a turn: the version of the hold of the
    /// adapter of zendo, if any, and whether it takes a steering request at all (CLAUDE-78).
    Steering {
        zendo: Option<u32>,
        steers: bool,
    },
    /// The answer of the agent to the steering request `ticket` (COMP-6).
    Steered {
        key: String,
        ticket: String,
        outcome: SteerOutcome,
    },
    /// The adapter of zendo handed the messages `ids` to the agent, in order (INTER-6).
    HandedOver {
        key: String,
        ids: Vec<String>,
    },
    /// The turn that ends next dropped the held messages `ids`, in order: they were not read
    /// (CLAUDE-75).
    Dropped {
        key: String,
        ids: Vec<String>,
    },
}

/// A slash command of the agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    pub description: String,
    /// What to type after the name, when the command takes input.
    pub hint: Option<String>,
}

/// The start of the process of the agent `command` in `root`, with the variables `env` and its log
/// in the file `log` (ZENDO-2, TRUST-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub command: String,
    pub env: BTreeMap<String, String>,
    pub root: PathBuf,
    pub log: PathBuf,
}
