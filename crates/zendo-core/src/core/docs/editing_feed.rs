//! What the docs group gives the editing group and takes from it (COMP-3, COMP-7): its messages,
//! with the document that the navigation group has open, and what it tells: the editor asks the
//! storage group for a stored history, a save of a large document that meets a backup goes to the
//! backups of the storage group, and the rest goes to the root as the outs of the group.
use super::{Cmd, Docs, Out, backups, editing, editor_said, storage, work_said};
use crate::core::shared::At;
use crate::core::shared::editor_io::Out as EditorOut;
use crate::core::shared::tabs_io::Out as TabsOut;
use std::path::Path;

impl Docs {
    /// The message goes to the editing group with the open document; what it tells goes on.
    pub(super) fn editing_update(&mut self, msg: editing::Msg, at: At) -> Vec<Out> {
        let outs = self.give_editing(msg, at);
        outs.into_iter()
            .flat_map(|out| self.editing_said(out, at))
            .collect()
    }

    /// The message goes to the editing group with the open document; the sender reads what it
    /// tells.
    pub(super) fn give_editing(&mut self, msg: editing::Msg, at: At) -> Vec<editing::Out> {
        let open = self.open().map(Path::to_path_buf);
        self.editing.update(msg, open.as_deref(), at)
    }

    /// What the editing group tells, as the outs of the docs group.
    pub(super) fn editing_said(&mut self, out: editing::Out, at: At) -> Vec<Out> {
        match out {
            editing::Out::Editor(out) => self.editor_told(out, at),
            editing::Out::Work(out) => {
                vec![work_said(out, |p| self.body_of(p).map(str::to_string))]
            }
            editing::Out::Tabs { session, out } => tabs_said(session, out),
            editing::Out::Large(out) => backups::large_said(self, out, at),
            editing::Out::TabsGone { task, ticket } => vec![Out::TabsCancel { task, ticket }],
        }
    }

    /// What the editor tells: it asks for the stored history of its document, which the store gives
    /// back to the editor (UNDO-4, UNDO-6); the rest goes on as the editor said it.
    pub(super) fn editor_told(&mut self, out: EditorOut, at: At) -> Vec<Out> {
        match out {
            EditorOut::ResumeLog { rel } => self.storage_update(storage::Msg::log_resume(rel), at),
            out => vec![editor_said(out)],
        }
    }
}

/// What the tabs of agent session `session` tell: a question goes on as a command of the group,
/// after the cancel of the question that it makes old (TABS-21, TICKET-6).
fn tabs_said(session: usize, out: TabsOut) -> Vec<Out> {
    match out {
        TabsOut::Ask { ask, replaced } => {
            let ask = Cmd::Tabs { session, ask };
            let cancel = ask.task().zip(replaced);
            let cancel = cancel.map(|((task, _), ticket)| Out::TabsCancel { task, ticket });
            cancel.into_iter().chain([Out::Do(ask)]).collect()
        }
        TabsOut::Same => Vec::new(),
        TabsOut::Changed => vec![Out::TabsChanged],
        TabsOut::Shown(doc) => vec![Out::TabsChanged, Out::TabAt(doc)],
        TabsOut::Went(went) => vec![Out::Went {
            to: went.to,
            gone: went.gone,
        }],
    }
}
