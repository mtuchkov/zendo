//! The keys that the router gives the mechanisms of the platform, so that the platform matches no
//! command of a pillar (PILLAR-18): what the user loses when a command of the lane is not done at
//! the exit (WRITE-7).
use crate::core::app::{Cmd, Own, SafeCmd};
use crate::core::screen::rekey;
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::{agent, docs};
use zendo_core::core::shared::agent::ChatAsk as ChatCmd;

/// What the user loses when `command` is not done: its name for a message. None: the command
/// only gives an answer, and at the exit nobody reads the answer.
pub(in crate::runtime) fn change_of(command: &Cmd) -> Option<&'static str> {
    Some(match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
        | Cmd::LoadState { .. }
        | Cmd::Docs(docs::Cmd::Tree(tree_io::Cmd::LoadStructure { .. }))
        | Cmd::ReadClipboard { .. }
        | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::DroppedFiles { .. })) => {
            return None;
        }
        Cmd::Write {
            file: Own::State, ..
        } => "the write of the state of zendo",
        Cmd::Write {
            file: Own::Logs, ..
        } => "the write of the undo history",
        Cmd::Docs(docs::Cmd::Writes(_)) | Cmd::Safe(SafeCmd::NoteFollowed { .. }) => {
            "the write of a document"
        }
        Cmd::Docs(docs::Cmd::Conflicts(_)) => "the choice of a version of a document",
        Cmd::File(_) => "a file operation",
        Cmd::SetConfig { .. }
        | Cmd::Rekey {
            ask: rekey::Cmd::Write { .. },
            ..
        } => "the write of the config",
        Cmd::Agent(agent::Cmd::Stop { .. } | agent::Cmd::Log(_)) => "the signals of the quit",
        _ => "a command",
    })
}

#[cfg(test)]
#[path = "perform_keys_tests.rs"]
mod tests;
