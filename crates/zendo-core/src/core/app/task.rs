//! The task of a command that answers a request with a ticket, and the command that cancels it
//! (chapter 12 of the zendo book; TICKET-6, TICKET-7, TICKET-8). The task itself is a shared type
//! (`core::shared::Task`): the docs group names it too.
use super::{Cmd, SafeCmd, Ticket, Why};
use crate::core::agent;
use crate::core::shared::Task;
use crate::core::shared::agent::ChatAsk as ChatCmd;

impl Cmd {
    /// The task of a command that answers a request with a ticket, which a cancel names.
    pub fn task(&self) -> Option<(Task, Ticket)> {
        match self {
            // The docs group names the task of the command of each of its children.
            Cmd::Docs(cmd) => cmd.task(),
            Cmd::Read {
                why: Why::Peek(_, ticket),
                ..
            } => Some((Task::Peek, *ticket)),
            Cmd::Read {
                why: Why::Step { ticket, .. },
                ..
            } => Some((Task::Step, *ticket)),
            Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::OpenChip {
                session, ticket, ..
            })) => Some((Task::Chip(*session), *ticket)),
            _ => None,
        }
    }

    /// The command that cancels the task of the request `ticket` of `task`, when there is one: a
    /// field gives it with a new request or with the end of the one that waits.
    pub fn cancel(task: Task, ticket: Option<Ticket>) -> Option<Cmd> {
        ticket.map(|ticket| Cmd::Safe(SafeCmd::Cancel(task, ticket)))
    }
}

#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;
