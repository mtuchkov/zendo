//! Which commands keep their order among the commands of their kind.
use super::{Cmd, SafeCmd};
use crate::core::docs::link_open;
use crate::core::screen::{look, rekey};
use crate::core::shared::agent::ChatAsk as ChatCmd;
use crate::core::{agent, docs};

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
            | Cmd::File(_)
            | Cmd::SetConfig { .. }
            | Cmd::Rekey {
                ask: rekey::Cmd::Write { .. },
                ..
            } => true,
            Cmd::Docs(cmd @ docs::Cmd::Large(_)) => cmd.large_in_order(),
            // A walk of a large repository or git must not hold a write (ADR 0009).
            Cmd::Docs(docs::Cmd::Editor(_))
            | Cmd::Read { .. }
            | Cmd::Agent(agent::Cmd::ReadRecap { .. })
            | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::OpenChip { .. }))
            | Cmd::Docs(docs::Cmd::Tabs { .. }) => false,
            Cmd::Docs(docs::Cmd::Find(_))
            | Cmd::Highlight(_)
            | Cmd::Docs(docs::Cmd::Work(_))
            | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::ListFiles { .. }))
            | Cmd::Syntax { .. }
            | Cmd::Agent(agent::Cmd::Forks(_))
            | Cmd::Base(_) => false,
            // The journal worker of the board does its asks in their order (ADR 0021).
            Cmd::Code(_)
            | Cmd::Agent(agent::Cmd::Term(_))
            | Cmd::Tips { .. }
            | Cmd::Sound(_)
            | Cmd::Agent(agent::Cmd::Board(_))
            | Cmd::Pointer(_) => false,
            Cmd::Look(look::Cmd::Set(_)) | Cmd::LoadState { .. } => true,
            // The look at the fonts reads.
            Cmd::Look(look::Cmd::Look(_)) => false,
            Cmd::Safe(safe) => safe.in_order(),
            // The answers of the user and the Codex config change in the order of the asks (CMD-33).
            Cmd::Codex(_) => true,
            // The copies go to the worker of the copies, in their order (PANES-69): no write
            // waits behind a tool of the clipboard, and its failure comes back (COMMAND-8).
            Cmd::Copies(_) => false,
            // The signals of a quit and the lines of the start go out in their order, before the
            // program ends: both write into the log of the agent.
            Cmd::Agent(agent::Cmd::Stop { .. } | agent::Cmd::Log(_)) => true,
            // A web address goes to the program of the system beside the writes.
            Cmd::LinkOpen(link_open::Cmd::Open(_)) => false,
            // The comments of a line come from the cache of the highlight: no write changes them.
            Cmd::LinkOpen(link_open::Cmd::Comments { .. }) => false,
            // The link: the start of the agent, the commands for it, which the gate of the agent
            // holds in their order (COMMAND-7), and the questions of the light model.
            Cmd::Agent(agent::Cmd::Launch(_) | agent::Cmd::Send(_) | agent::Cmd::Light(_))
            | Cmd::Rekey {
                ask: rekey::Cmd::Ask { .. },
                ..
            } => false,
            // The text of a paste comes before the keys after it are done with.
            Cmd::ReadClipboard { .. }
            | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::DroppedFiles { .. })) => true,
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

impl SafeCmd {
    /// Whether the order of this safe command among the commands of its kind counts: the core
    /// follows the file of a new note after the writes that it asked for before (NOTE-35,
    /// FILES-13). A cancel goes at once, the event of the telemetry goes to its writer, and the
    /// loop writes the bell and an escape sequence itself.
    pub fn in_order(&self) -> bool {
        match self {
            SafeCmd::NoteFollowed { .. } => true,
            SafeCmd::Cancel(..) | SafeCmd::Record(_) | SafeCmd::Sound(_) | SafeCmd::Look(_) => {
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "cmd_order_tests.rs"]
mod tests;
