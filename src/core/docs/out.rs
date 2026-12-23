//! What the docs group tells the root, and the outs of its children that become its own.
use super::Cmd;
use crate::core::docs::{editor, find, library, tabs, tree, work, writes};
use crate::core::shared::own_text::OwnText;
use crate::core::{app, shared as core_shared};
use crate::text::field::Typed;
use std::path::PathBuf;

/// What the docs group tells the root.
#[derive(Debug)]
pub enum Out {
    /// What the library tells: a flash, a file op, a file that went or moved, the open that
    /// shows (COMP-3).
    Library(library::Out),
    /// What the editor and its read view tell (COMP-3).
    Editor(editor::Out),
    /// What the find panel tells (COMP-3).
    Find(find::Out),
    /// What the file tree tells (COMP-3).
    Tree(tree::Out),
    Work(work::Out),
    Writes(writes::Out),
    Tabs(tabs::Out),
    /// The undo history changed: the history file is written again, with this text.
    Logs(OwnText),
    /// What a key did in a field.
    Typed(Typed),
    /// A write of a document that the writes ask for: the root sends it with its own commands, in
    /// their order (WRITE-2, WRITE-13).
    Write(Cmd),
    /// A command that the library asks for: a load of the documents, a hash, a move. It goes to the
    /// runtime after the commands of the root.
    Cmd(app::Cmd),
    /// Words of the large documents for the status line (COMP-3).
    Flash(String),
    /// The view of a large document went to the line `0` of a place of an open that a later scan
    /// counted: the words that the file has no such line go (A6W-120).
    Reached(usize),
    /// Edits of a large document are in no file, or its save did not write, so zendo may not leave
    /// with them: a quit that waits stays open once (WRITE-7, WRITE-34).
    Stays,
    /// A command of a child, which goes to the runtime after the commands of the root; the root
    /// may send one with its own commands, as `colors::whose_said` sends the question of the tabs
    /// right after the cancel of the old one.
    Do(Cmd),
    /// Cancel the question `ticket` of the tabs of agent session `session`, which a newer one
    /// makes old (TICKET-6).
    TabsCancel {
        session: usize,
        ticket: core_shared::Ticket,
    },
    /// Cancel the request `ticket` of the library, the task `task` of the root, which a newer one
    /// makes old or the library ended (TICKET-6, TICKET-7): the root wraps it in its own safe
    /// command, after its own commands (COMP-5, ADR 0042).
    Cancel {
        task: app::Task,
        ticket: core_shared::Ticket,
    },
    /// A command of the backup of `path` failed: a quit that waits for its text keeps its words
    /// (WRITE-7, S74-26).
    BackupFailed(PathBuf),
}

impl Out {
    /// The cancel of the request `ticket` of `part` of the large document `doc`: the root wraps it
    /// in its own safe command, as the task of the command names it (`Cmd::task`, TICKET-7).
    pub(super) fn large_cancel(
        doc: u64,
        part: core_shared::large_doc::Part,
        ticket: core_shared::Ticket,
    ) -> Out {
        Out::Cancel {
            task: app::Task::Large(doc, part),
            ticket,
        }
    }
}

/// What the tabs of agent session `session` tell: a question goes on as a command of the group,
/// after the cancel of the question that it makes old (TABS-21, TICKET-6).
pub(super) fn tabs_said(session: usize, out: tabs::Out) -> Vec<Out> {
    match out {
        tabs::Out::Ask { ask, replaced } => replaced
            .map(|ticket| Out::TabsCancel { session, ticket })
            .into_iter()
            .chain([Out::Do(Cmd::Tabs { session, ask })])
            .collect(),
        out => vec![Out::Tabs(out)],
    }
}

/// What the editor or its read view tells: a command goes on as a command of the group.
pub(super) fn editor_said(out: editor::Out) -> Out {
    match out {
        editor::Out::Do(ask) => Out::Do(Cmd::Editor(ask)),
        out => Out::Editor(out),
    }
}

/// What the find panel tells: a command goes on as a command of the group, and what a key did in
/// its query as the words of a field.
pub(super) fn find_said(out: find::Out) -> Out {
    match out {
        find::Out::Do(ask) => Out::Do(Cmd::Find(ask)),
        find::Out::Typed(typed) => Out::Typed(typed),
        out => Out::Find(out),
    }
}
