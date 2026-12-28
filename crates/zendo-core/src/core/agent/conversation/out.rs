//! What the conversation tells: the out-messages of the group to the agent group, and the outs of
//! the chat input to the caller of its message (COMP-3).
use super::chat_input;
use crate::core::shared::agent::{self, NameOut, Pick};
use crate::core::shared::input_out::InputOut;
use crate::core::shared::state::InputDraft;
use crate::core::shared::{Outgoing, StepOutput, Ticket};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the conversation tells the agent group: what a sibling group does with it, and what goes
/// on to the root as the agent group tells it (COMP-3, COMP-7).
#[derive(Debug)]
pub enum Out {
    /// A command for the agent: the prompt of a thread, or the session of an image that goes.
    Send(agent::Cmd),
    /// The answer of the user to the question `request` of the agent: to the permission of a fork,
    /// the board or the agent.
    Reply {
        request: u64,
        picks: Option<Vec<Pick>>,
    },
    /// The turn of the thread `key` ended while a session view waited for it (HANDOFF-1).
    Held(String),
    /// The session view that waits cancels the turn in slot `0`, the turn in slot `0` did not stop
    /// in time, or Claude Code starts in slot `n` (HANDOFF-1, HANDOFF-6, HANDOFF-11).
    HoldCancel(usize),
    HoldLate(usize),
    HoldStart {
        n: usize,
        stopped: bool,
    },
    /// Ask the light model for the name of the pasted image at `path`, or the throwaway session
    /// `key` for it, with the words `prompt` (CLAUDE-37, CLAUDE-38).
    ImageAskApi {
        path: PathBuf,
        prompt: String,
    },
    ImageAsk {
        key: String,
        path: PathBuf,
        prompt: String,
    },
    /// The news of a thread whose late turn the chat ended (HANDOFF-6).
    Late,
    /// A command of the chat inputs for the runtime (COMP-6).
    ChatAsk(chat_input::Cmd),
    /// A line for the status bar.
    Flash(String),
    /// What the transcript and the view tell that the root does (`agent::Out`).
    KeepSession(String),
    Reload,
    Dispatch {
        key: String,
        out: Outgoing,
    },
    Numbered {
        key: String,
        n: usize,
    },
    Answered {
        key: String,
        n: Option<usize>,
    },
    Withdrawn {
        key: String,
        ns: Vec<usize>,
    },
    Queued {
        key: String,
        parts: Vec<String>,
    },
    Unsent {
        key: String,
        parts: Vec<String>,
    },
    /// The question with the notes of its thread before its text (BG-15).
    Noted(Outgoing),
    OpenSession(String),
    CliAnswered(String),
    OpenStepFile {
        place: String,
        line: Option<u32>,
        output: Option<StepOutput>,
    },
    TurnEnded {
        key: String,
        stop: String,
        follows: bool,
        next: Option<Outgoing>,
    },
    OpenPanel,
    KeyUnused,
    /// What the chat inputs tell the root (`agent::Out`).
    Chat(InputOut),
    ChipFlash(String),
    ChipCancel {
        session: usize,
        ticket: Ticket,
    },
    FilesListed {
        session: usize,
        files: Vec<PathBuf>,
    },
    Dropped {
        text: String,
        files: Option<Vec<PathBuf>>,
    },
    DraftsDue,
    Drafts(BTreeMap<usize, InputDraft>),
    /// What the threads tell about the names of the agent sessions: the question for a name, or
    /// the sessions that are due for one (NAMES-1, NAMES-2).
    Names(NameOut),
}
