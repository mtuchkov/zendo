//! What the conversation tells the agent group (COMP-3).
use super::chat_input;
use crate::core::shared::Ticket;
use crate::core::shared::agent;
use crate::core::shared::input_out::InputOut;
use crate::core::shared::state::InputDraft;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the conversation tells the agent group: what a sibling does with it, and what goes on to
/// the root as the agent group tells it (COMP-3, COMP-7).
#[derive(Debug)]
pub enum Out {
    /// A command for the agent: the throwaway session of an image goes (CLAUDE-38).
    Send(agent::Cmd),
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
    /// A command of the chat inputs for the runtime (COMP-6).
    ChatAsk(chat_input::Cmd),
    /// A line for the status bar.
    Flash(String),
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
}
