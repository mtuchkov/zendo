//! The commands of the chat inputs for the runtime and what the runtime reads for them, as plain
//! data (COMP-6, ADR 0043): the files of the `@` suggestions, the file of a chip, and the files that
//! a paste names. The agent pillar sends the command and takes the answer.
use crate::core::shared::Ticket;
use crate::core::shared::disk::Opened;
use std::path::PathBuf;

/// A command of the chat inputs. The agent group lifts it, the root wraps it, and the runtime
/// answers with the `News` of the same input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatAsk {
    /// List the files of the repository for the `@` suggestions of the chat input of slot
    /// `session`.
    ListFiles { session: usize },
    /// Open the file of a chip of the input of slot `session`: its text for the chip window, or
    /// the program of the system for an image and for a file that is not text (CLAUDE-49,
    /// CLAUDE-52).
    OpenChip {
        session: usize,
        ticket: Ticket,
        label: String,
        path: PathBuf,
        image: bool,
    },
    /// Tell whether `text`, pasted into the chat, is nothing but paths of files that are there
    /// (CLAUDE-16).
    DroppedFiles { text: String },
}

/// What the runtime tells the chat inputs.
#[derive(Debug)]
pub enum ChatRead {
    /// The files of the repository, for the `@` suggestions of the input of slot `session`.
    FilesListed { session: usize, files: Vec<PathBuf> },
    /// What the file of a chip of the input of slot `session` gave (CLAUDE-49, CLAUDE-52,
    /// CLAUDE-53).
    ChipOpened {
        session: usize,
        ticket: Ticket,
        label: String,
        opened: Opened,
    },
    /// The files that a text pasted into the chat names, when it is nothing but paths of files
    /// that are there: what a terminal pastes when files are dropped on it (CLAUDE-16).
    Dropped {
        text: String,
        files: Option<Vec<PathBuf>>,
    },
}
