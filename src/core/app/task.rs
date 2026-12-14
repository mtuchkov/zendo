//! The requests whose task the runtime can cancel (chapter 12 of the zendo book; TICKET-6,
//! TICKET-7, TICKET-8): each field of the type `Latest` that a command fills gives the ticket of
//! its request, and the ticket of the request that a new one replaces or that ends with no answer.
//! The kind of the field and the ticket name the task: the tickets of two fields can be equal.
use super::{Cmd, Ticket, Why};

/// The field whose request a task answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Task {
    /// The documents of the library (`Files.notes`).
    Notes,
    /// The marks of the tree (`Files.marks`).
    Marks,
    /// The file of the preview of find.
    Preview,
    /// The other version that a held key shows.
    Peek,
    /// The text of the document in git HEAD for the delta pane.
    Head,
    /// The search of a link.
    Link,
    /// The file of a chip of the agent session: each session has its own tickets.
    Chip(usize),
    /// The file of a step that a click opens (INTER-9).
    Step,
    /// The scan or a read of a window of the large document `0` (A6b draft).
    Large(u64, crate::core::docs::large::Part),
    /// Whose files the tabs of an agent session show: each session has its own tickets.
    TabsWhose(usize),
}

impl Cmd {
    /// The task of a command that answers a request with a ticket, which a cancel names.
    pub fn task(&self) -> Option<(Task, Ticket)> {
        match self {
            Cmd::LoadNotes { ticket, .. } => Some((Task::Notes, *ticket)),
            Cmd::HashFiles { ticket, .. } => Some((Task::Marks, *ticket)),
            Cmd::Docs(crate::core::docs::Cmd::Find(crate::core::find::Cmd::Preview {
                ticket,
                ..
            })) => Some((Task::Preview, *ticket)),
            Cmd::Read {
                why: Why::Peek(_, ticket),
                ..
            } => Some((Task::Peek, *ticket)),
            Cmd::Docs(crate::core::docs::Cmd::Work(crate::core::work::Cmd::Read {
                ticket,
                ..
            })) => Some((Task::Head, *ticket)),
            Cmd::Read {
                why: Why::Step { ticket, .. },
                ..
            } => Some((Task::Step, *ticket)),
            Cmd::LinkOpen(
                crate::core::link_open::Cmd::Find { ticket, .. }
                | crate::core::link_open::Cmd::Comments { ticket, .. },
            ) => Some((Task::Link, *ticket)),
            Cmd::OpenChip {
                session, ticket, ..
            } => Some((Task::Chip(*session), *ticket)),
            Cmd::Large(command) => {
                let (doc, part, ticket) = command.cancel_key();
                Some((Task::Large(doc, part), ticket))
            }
            Cmd::Docs(crate::core::docs::Cmd::Tabs {
                session,
                ask: crate::core::tabs::Cmd::Whose { ticket, .. },
            }) => Some((Task::TabsWhose(*session), *ticket)),
            _ => None,
        }
    }

    /// The command that cancels the task of the request `ticket` of `task`, when there is one: a
    /// field gives it with a new request or with the end of the one that waits.
    pub fn cancel(task: Task, ticket: Option<Ticket>) -> Option<Cmd> {
        ticket.map(|ticket| Cmd::Cancel(task, ticket))
    }
}

#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;
