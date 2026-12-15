//! Which commands keep their order among the commands of their kind.
use super::Cmd;
use crate::core::docs::large::LargeCmd;
use crate::core::{agent, chat_input, docs, fonts, link_open, rekey};

impl Cmd {
    /// Whether the order of this command among the commands of its kind counts: two writes of
    /// one file end in the order in which the core asked for them.
    pub fn in_order(&self) -> bool {
        match self {
            // A read comes after the writes that were asked for before it.
            // The target of a link is looked for after the write of its document (JUMP-3).
            Cmd::LinkOpen(link_open::Cmd::Find { .. }) => true,
            // A command of a backup keeps its order in the queue of its file; the question to the
            // light model about its lost changes has no file (WRITE-20).
            Cmd::Docs(cmd @ docs::Cmd::Conflicts(_)) => cmd.backup_in_order(),
            Cmd::Write { .. }
            | Cmd::Docs(docs::Cmd::Writes(_))
            | Cmd::NoteFollowed { .. }
            | Cmd::File(_)
            | Cmd::SetConfig { .. }
            | Cmd::Rekey {
                ask: rekey::Cmd::Write { .. },
                ..
            }
            | Cmd::Large(LargeCmd::Save { .. }) => true,
            // A walk of a large repository or git must not hold a write (ADR 0009).
            Cmd::Docs(docs::Cmd::Editor(_))
            | Cmd::Read { .. }
            | Cmd::AgentGroup(agent::Cmd::Jobs(_))
            | Cmd::AgentGroup(agent::Cmd::ChatInput(chat_input::Cmd::OpenChip { .. }))
            | Cmd::Large(_)
            | Cmd::Docs(docs::Cmd::Tabs { .. }) => false,
            Cmd::Docs(docs::Cmd::Find(_))
            | Cmd::Highlight(_)
            | Cmd::Docs(docs::Cmd::Work(_))
            | Cmd::AgentGroup(agent::Cmd::ChatInput(chat_input::Cmd::ListFiles { .. }))
            | Cmd::Syntax { .. }
            | Cmd::AgentGroup(agent::Cmd::Forks(_))
            | Cmd::Base(_) => false,
            // The journal worker of the board does its asks in their order (ADR 0021).
            Cmd::Lsp(_)
            | Cmd::AgentGroup(agent::Cmd::Term(_))
            | Cmd::Attention(_)
            | Cmd::Tips { .. }
            | Cmd::Record(_)
            | Cmd::Music(_)
            | Cmd::AgentGroup(agent::Cmd::Board(_))
            | Cmd::Pointer(_) => false,
            Cmd::Fonts(fonts::Cmd::Set { .. }) | Cmd::LoadState { .. } => true,
            // The look at the fonts reads, and the loop writes an escape sequence itself.
            Cmd::Fonts(_) => false,
            // The answers of the user and the Codex config change in the order of the asks (CMD-33).
            Cmd::Codex(_) => true,
            // The last copy is the one that the clipboard keeps.
            Cmd::Copy(_) => true,
            // The signals of a quit go out before the program ends.
            Cmd::Background(_) | Cmd::Log(_) => true,
            // A web address goes to the program of the system beside the writes.
            Cmd::LinkOpen(link_open::Cmd::Open(_)) => false,
            // The comments of a line come from the cache of the highlight: no write changes them.
            Cmd::LinkOpen(link_open::Cmd::Comments { .. }) => false,
            // The link: the start of the agent, the commands for it, which the gate of the agent
            // holds in their order (COMMAND-7), and the questions of the light model.
            Cmd::Cancel(..)
            | Cmd::AgentGroup(agent::Cmd::Link(_))
            | Cmd::Rekey {
                ask: rekey::Cmd::Ask { .. },
                ..
            } => false,
            // The text of a paste comes before the keys after it are done with.
            Cmd::ReadClipboard { .. }
            | Cmd::AgentGroup(agent::Cmd::ChatInput(chat_input::Cmd::DroppedFiles { .. })) => true,
            // The read of `project-structure.toml` comes in its order; a walk of a large repository or
            // git must not hold a write (ADR 0009).
            Cmd::Docs(cmd @ docs::Cmd::Tree(_)) => cmd.structure_read(),
            // A load of the documents comes after the writes that were asked for before it; a look,
            // a hash, an open, the folders of a question and the changes of a worktree must not hold
            // a write (ADR 0009).
            Cmd::Docs(cmd @ docs::Cmd::Library(_)) => cmd.library_in_order(),
        }
    }
}

#[cfg(test)]
#[path = "cmd_order_tests.rs"]
mod tests;
