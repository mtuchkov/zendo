//! The messages of the editing group and what it tells the docs group: the message of one child
//! (COMP-5), and what the child told, as plain data of base (COMP-3).
use super::plain::Plain;
use super::{editor, large, tabs, work};
use crate::core::shared::Ticket;
use crate::core::shared::state::LastDoc;
use crate::core::shared::{editor_io, large_read, tabs_io, work_io};

/// A message of the editing group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    /// A message of the editor of the note pane or of the float.
    Editor(editor::Msg),
    /// A message of the read view of the editor.
    Reader(editor::read::Msg),
    /// A message of the delta and of the visit that counts.
    Work(work::Msg),
    /// A message of the tabs of the agent sessions.
    Tabs(tabs::Msg),
    /// A message of the large documents (A6b draft).
    Large(large::Msg),
    /// The step of a test with no key, in plain data (decision D3 of #188).
    Plain(Plain),
}

/// What the editing group tells the docs group: what one child told (COMP-3).
#[derive(Debug)]
pub enum Out {
    /// What the editor and its read view tell.
    Editor(editor_io::Out),
    /// What the delta and the visit tell.
    Work(work_io::Out),
    /// What the tabs of agent session `session` tell.
    Tabs { session: usize, out: tabs_io::Out },
    /// What the large documents tell.
    Large(large_read::Out),
    /// The tab that holds the document that opens became active: the note pane goes to its place
    /// (TABS-4, TABS-16).
    TabAt(LastDoc),
    /// The question of the colors of the tabs of agent session `session` with the ticket `ticket`
    /// goes with the tabs that the saved state replaces (TICKET-7).
    TabsGone { session: usize, ticket: Ticket },
}
