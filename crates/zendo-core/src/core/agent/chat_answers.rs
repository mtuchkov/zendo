//! The answers of the runtime to the reads of the chat inputs, one type for each kind of effect
//! (ADR 0043): the files of the repository for the `@` suggestions, the file of a chip, and the
//! files that a paste names. Each one becomes a message of the conversation.
use super::{Msg, conversation};
use crate::core::shared::Ticket;
use crate::core::shared::agent::ChatRead;
use crate::core::shared::disk::Opened;
use std::path::PathBuf;

/// The answer of the list of the files of the repository for the `@` suggestions (CLAUDE-49).
#[derive(Debug)]
pub struct FilesListed(ChatRead);

/// The answer of the open of the file of a chip (CLAUDE-52).
#[derive(Debug)]
pub struct ChipOpened(ChatRead);

/// The answer of the read of the files that a paste names (CLAUDE-16).
#[derive(Debug)]
pub struct FilesDropped(ChatRead);

impl FilesListed {
    /// The files `files` of the repository for the input of agent session `session`.
    pub fn listed(session: usize, files: Vec<PathBuf>) -> FilesListed {
        FilesListed(ChatRead::FilesListed { session, files })
    }
}

impl ChipOpened {
    /// The file of the chip `label` of agent session `session`, asked with `ticket`, as opened.
    pub fn opened(session: usize, ticket: Ticket, label: String, opened: Opened) -> ChipOpened {
        ChipOpened(ChatRead::ChipOpened {
            session,
            ticket,
            label,
            opened,
        })
    }
}

impl FilesDropped {
    /// The files `files` that the pasted text `text` names; none: it names no file.
    pub fn dropped(text: String, files: Option<Vec<PathBuf>>) -> FilesDropped {
        FilesDropped(ChatRead::Dropped { text, files })
    }
}

/// The message of the conversation that an answer is.
fn read(news: ChatRead) -> Msg {
    Msg::Conversation(conversation::Msg::chat_news(news))
}

impl FilesListed {
    /// The message of the conversation that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        read(self.0)
    }
}

impl ChipOpened {
    /// The message of the conversation that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        read(self.0)
    }
}

impl FilesDropped {
    /// The message of the conversation that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        read(self.0)
    }
}

impl From<FilesListed> for Msg {
    fn from(answer: FilesListed) -> Self {
        Msg::FilesListed(answer)
    }
}

impl From<ChipOpened> for Msg {
    fn from(answer: ChipOpened) -> Self {
        Msg::ChipOpened(answer)
    }
}

impl From<FilesDropped> for Msg {
    fn from(answer: FilesDropped) -> Self {
        Msg::FilesDropped(answer)
    }
}
