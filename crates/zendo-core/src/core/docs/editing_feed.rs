//! What the docs group gives the editing group and takes from it (COMP-3, COMP-7): its messages,
//! with the document that the navigation group has open, and what it tells: the editor asks the
//! storage group for a stored history, a save of a large document that meets a backup goes to the
//! backups of the storage group, and the rest goes to the root as the outs of the group.
use super::{Cmd, Docs, Out, backups, editing, editor_said, navigation, storage, work_said};
use crate::core::shared::At;
use crate::core::shared::editor_io::Out as EditorOut;
use crate::core::shared::tabs_io::Out as TabsOut;
use crate::core::shared::work_io::Out as WorkOut;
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
            // FILES-147: the tree makes the base `main` that the delta needs.
            editing::Out::Work(WorkOut::NeedMain(dir)) => {
                self.navigation_update(navigation::Msg::tree_need_main(dir), at)
            }
            editing::Out::Work(out) => work_said(out, |p| self.body_of(p).map(str::to_string))
                .into_iter()
                .collect(),
            editing::Out::Tabs { session, out } => tabs_said(session, out),
            editing::Out::Large(out) => backups::large_said(self, out, at),
            editing::Out::TabAt(doc) => vec![Out::TabAt(doc)],
            editing::Out::TabsGone { session, ticket } => vec![Out::TabsCancel { session, ticket }],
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
        TabsOut::Ask { ask, replaced } => replaced
            .map(|ticket| Out::TabsCancel { session, ticket })
            .into_iter()
            .chain([Out::Do(Cmd::Tabs { session, ask })])
            .collect(),
        TabsOut::Same => Vec::new(),
        TabsOut::Changed => vec![Out::TabsChanged],
        TabsOut::Went(went) => vec![Out::Went {
            to: went.to,
            gone: went.gone,
        }],
    }
}
