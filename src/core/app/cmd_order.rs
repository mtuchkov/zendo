//! Which commands keep their order among the commands of their kind.
use super::Cmd;

impl Cmd {
    /// Whether the order of this command among the commands of its kind counts: two writes of
    /// one file end in the order in which the core asked for them.
    pub fn in_order(&self) -> bool {
        match self {
            // A read comes after the writes that were asked for before it.
            // The target of a link is looked for after the write of its document (JUMP-3).
            Cmd::LinkOpen(crate::core::link_open::Cmd::Find { .. }) => true,
            Cmd::Write { .. }
            | Cmd::Docs(crate::core::docs::Cmd::Writes(_) | crate::core::docs::Cmd::Conflicts(_))
            | Cmd::NoteFollowed { .. }
            | Cmd::File(_)
            | Cmd::SetConfig { .. }
            | Cmd::Rekey {
                ask: crate::core::rekey::Cmd::Write { .. },
                ..
            }
            | Cmd::Large(crate::core::docs::large::LargeCmd::Save { .. }) => true,
            // A walk of a large repository or git must not hold a write (ADR 0009).
            Cmd::Docs(crate::core::docs::Cmd::Editor(_))
            | Cmd::Read { .. }
            | Cmd::RecapInput { .. }
            | Cmd::OpenChip { .. }
            | Cmd::Large(_)
            | Cmd::Docs(crate::core::docs::Cmd::Tabs { .. }) => false,
            Cmd::Docs(crate::core::docs::Cmd::Find(_))
            | Cmd::Highlight(_)
            | Cmd::Docs(crate::core::docs::Cmd::Work(_))
            | Cmd::ListFiles { .. }
            | Cmd::Syntax { .. }
            | Cmd::AgentGroup(crate::core::agent::Cmd::Forks(_))
            | Cmd::Base(_) => false,
            // The journal worker of the board does its asks in their order (ADR 0021).
            Cmd::FindApi { .. }
            | Cmd::Lsp(_)
            | Cmd::Term(_)
            | Cmd::Attention(_)
            | Cmd::Tips { .. }
            | Cmd::Record(_)
            | Cmd::Music(_)
            | Cmd::AgentGroup(crate::core::agent::Cmd::Board(_))
            | Cmd::Pointer(_) => false,
            Cmd::Fonts(crate::core::fonts::Cmd::Set { .. }) | Cmd::LoadState { .. } => true,
            // The look at the fonts reads, and the loop writes an escape sequence itself.
            Cmd::Fonts(_) => false,
            // The answers of the user and the Codex config change in the order of the asks (CMD-33).
            Cmd::Codex(_) => true,
            // The last copy is the one that the clipboard keeps.
            Cmd::Copy(_) => true,
            // The signals of a quit go out before the program ends.
            Cmd::Background(_) | Cmd::Log(_) => true,
            // A web address goes to the program of the system beside the writes.
            Cmd::LinkOpen(crate::core::link_open::Cmd::Open(_)) => false,
            // The comments of a line come from the cache of the highlight: no write changes them.
            Cmd::LinkOpen(crate::core::link_open::Cmd::Comments { .. }) => false,
            Cmd::Cancel(..)
            | Cmd::StartAgent { .. }
            | Cmd::Agent(_)
            | Cmd::CheckApi(_)
            | Cmd::AskApi { .. }
            | Cmd::Rekey {
                ask: crate::core::rekey::Cmd::Ask { .. },
                ..
            } => false,
            // The text of a paste comes before the keys after it are done with.
            Cmd::ReadClipboard { .. } | Cmd::DroppedFiles { .. } => true,
            // The read of `project-structure.toml` comes in its order; a walk of a large repository or
            // git must not hold a write (ADR 0009).
            Cmd::Docs(cmd @ crate::core::docs::Cmd::Tree(_)) => cmd.structure_read(),
            // A load of the documents comes after the writes that were asked for before it; a look,
            // a hash, an open, the folders of a question and the changes of a worktree must not hold
            // a write (ADR 0009).
            Cmd::Docs(cmd @ crate::core::docs::Cmd::Library(_)) => cmd.library_in_order(),
        }
    }
}

#[cfg(test)]
#[path = "cmd_order_tests.rs"]
mod tests;
