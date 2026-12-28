//! The command of the docs group: the command of one of its children, which the root gives to the
//! runtime (COMP-5, COMP-6), and the lane and the part of the step where it goes.
use super::loads;
use crate::core::shared as core_shared;
use crate::core::shared::Task;
use crate::core::shared::Visible;
use crate::core::shared::large_doc::Part;
use crate::core::shared::{backup_io, editor_io as editor, large_read as large, writes_io};
use crate::core::shared::{
    base_git as base_pick, find_io as find, library_io as library, link_io as link_open,
    tree_io as tree,
};
use crate::core::shared::{tabs_io as tabs, work_io as work};
use std::path::Path;

/// A command of a child of the docs group, which the root gives to the runtime (COMP-6).
#[derive(Clone, Debug)]
pub enum Cmd {
    /// A command of the backups that wait (WRITE-23).
    Conflicts(backup_io::Cmd),
    /// A command of the tabs of agent session `session` (TABS-21, TABS-22).
    Tabs { session: usize, ask: tabs::Cmd },
    /// A write of a document (WRITE-13).
    Writes(writes_io::Cmd),
    /// A command of the work: a diff of the delta pane, the text of its changes, the text of its
    /// base (WORK-8, WORK-14).
    Work(work::Cmd),
    /// A command of the editor: the room of a first save, the message of an annotation (BUDGET-1,
    /// DOC-23).
    Editor(editor::Cmd),
    /// A command of the find panel: for its worker, the titles of files, the file of its preview
    /// (ADR 0017, FIND-3).
    Find(find::Cmd),
    /// A command of the file tree: a scan, the read of `project-structure.toml` (ADR 0009).
    Tree(tree::Cmd),
    /// A command of the library: a load, an open, a look, a hash, the folders of a question, the
    /// changes of a worktree (ADR 0008).
    Library(library::Cmd),
    /// A scan, a read or a save of a large document, off the loop (A6b draft, DOC-28, DOC-31).
    Large(large::Cmd),
    /// A command of the base window for git (FILES-92 to FILES-94).
    Base(base_pick::Cmd),
    /// A command of the search of a link: the search of a target, the comments of a line, the
    /// open of a web address (LINK-3 to LINK-5).
    Link(link_open::Cmd),
}

impl Cmd {
    /// The read of `project-structure.toml`, which goes with the commands of the root and keeps its
    /// order among them, as before the docs group; a scan of the tree does not (ADR 0009).
    pub fn structure_read(&self) -> bool {
        matches!(self, Cmd::Tree(tree::Cmd::LoadStructure { .. }))
    }

    /// The command goes with the commands of the root, in the order of the step, as the root sent
    /// it before the docs group: the read of `project-structure.toml`, the commands of the library
    /// that the root sent, the question to the light model of a backup, and the commands of the
    /// base window and of the search of a link; the other ones go after them.
    pub fn with_root(&self) -> bool {
        match self {
            Cmd::Library(cmd) => library_with_root(cmd),
            Cmd::Conflicts(backup_io::Cmd::Explain { .. }) | Cmd::Base(_) | Cmd::Link(_) => true,
            cmd => cmd.structure_read(),
        }
    }

    /// The order of a command of the backups among the commands of its kind counts: a command of a
    /// backup goes into the queue of its file (WRITE-1); the question to the light model about the
    /// lost changes has no file (WRITE-20).
    pub fn backup_in_order(&self) -> bool {
        matches!(self, Cmd::Conflicts(cmd) if cmd.path().is_some())
    }

    /// The order of a command of the large documents among the commands of its kind counts: the
    /// save of the edits goes in order with the writes of the documents (WRITE-1).
    pub fn large_in_order(&self) -> bool {
        // A copy of the base and its removal go in the order of the saves (DOC-37).
        matches!(
            self,
            Cmd::Large(
                large::Cmd::Save { .. } | large::Cmd::Keep { .. } | large::Cmd::Forget { .. }
            )
        )
    }

    /// The order of a search of a link among the commands of its kind counts: the target of a link
    /// is looked for after the write of its document (JUMP-3).
    pub fn link_in_order(&self) -> bool {
        matches!(self, Cmd::Link(link_open::Cmd::Find { .. }))
    }

    /// The order of a command of the library among the commands of its kind counts: a load of
    /// the documents (ADR 0009).
    pub fn library_in_order(&self) -> bool {
        matches!(self, Cmd::Library(cmd) if library_in_order(cmd))
    }

    /// The task and the ticket of a command of a child that a cancel names (TICKET-6, TICKET-7):
    /// the documents of a load and the marks of the tree, the file of the preview of find, the text
    /// of the base of the delta, whose files the tabs of a session show, the scan, a read or the
    /// save of a large document, and a search of a link.
    pub fn task(&self) -> Option<(Task, core_shared::Ticket)> {
        match self {
            Cmd::Library(cmd) => cmd
                .ticket()
                .map(|(asked, ticket)| (loads::task_of(asked), ticket)),
            Cmd::Large(large::Cmd::Index { doc, ticket, .. }) => {
                Some((Task::Large(*doc, Part::Index), *ticket))
            }
            Cmd::Large(large::Cmd::Read {
                doc, part, ticket, ..
            }) => Some((Task::Large(*doc, *part), *ticket)),
            Cmd::Large(large::Cmd::Save { doc, ticket, .. }) => {
                Some((Task::Large(*doc, Part::Save), *ticket))
            }
            Cmd::Find(find::Cmd::Preview { ticket, .. }) => Some((Task::Preview, *ticket)),
            Cmd::Work(work::Cmd::Read { ticket, .. }) => Some((Task::Head, *ticket)),
            Cmd::Tabs {
                session,
                ask: tabs::Cmd::Whose { ticket, .. },
            } => Some((Task::TabsWhose(*session), *ticket)),
            Cmd::Link(
                link_open::Cmd::Find { ticket, .. } | link_open::Cmd::Comments { ticket, .. },
            ) => Some((Task::Link, *ticket)),
            Cmd::Large(large::Cmd::Keep { .. } | large::Cmd::Forget { .. })
            | Cmd::Find(_)
            | Cmd::Base(_)
            | Cmd::Link(link_open::Cmd::Open(_))
            | Cmd::Work(_)
            | Cmd::Conflicts(_)
            | Cmd::Writes(_)
            | Cmd::Editor(_)
            | Cmd::Tree(_) => None,
        }
    }

    /// The open of `opening` shows the part `visible` of the screen (DOC-9). The root decides it,
    /// as it owns the screen: coordination of the root (ADR 0048, rule 2).
    pub(in crate::core) fn see_from(&mut self, opening: &Path, visible: Visible) {
        if let Cmd::Library(cmd) = self {
            see_from(cmd, opening, visible);
        }
    }
}

/// The command of the library goes with the commands of the root, in the order of the step, as the
/// root sent it before the docs group; the other ones go after them.
fn library_with_root(cmd: &library::Cmd) -> bool {
    matches!(
        cmd,
        library::Cmd::ListFolders { .. }
            | library::Cmd::LookAtDisk(_)
            | library::Cmd::HashFiles { .. }
            | library::Cmd::WorktreeDiff { .. }
    )
}

/// The order of the command of the library among the commands of its kind counts: a load reads
/// after the writes that were asked for before it; a walk of git or of a large repository must not
/// hold a write (ADR 0009).
fn library_in_order(cmd: &library::Cmd) -> bool {
    matches!(cmd, library::Cmd::LoadNotes { .. })
}

/// The open of `path` shows the part `visible` of the screen: the place of the open came after its
/// command (DOC-9).
pub(in crate::core::docs) fn see_from(cmd: &mut library::Cmd, opening: &Path, now: Visible) {
    if let library::Cmd::OpenDocument { path, visible, .. } = cmd
        && path == opening
    {
        *visible = now;
    }
}

#[cfg(test)]
#[path = "cmd_tests.rs"]
mod tests;
