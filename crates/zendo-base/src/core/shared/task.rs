//! The requests whose task the runtime can cancel (chapter 12 of the zendo book; TICKET-6,
//! TICKET-7, TICKET-8): each field of the type `Latest` that a command fills gives the ticket of
//! its request, and the ticket of the request that a new one replaces or that ends with no answer.
//! The kind of the field and the ticket name the task: the tickets of two fields can be equal. The
//! root and each component name a task the same way, so the type lives below them (COMP-2).
use crate::core::shared::large_doc::Part;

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
    Large(u64, Part),
    /// Whose files the tabs of an agent session show: each session has its own tickets.
    TabsWhose(usize),
    /// Which file each tab of an agent session holds (TABS-29): each session has its own tickets.
    TabsFiles(usize),
}
