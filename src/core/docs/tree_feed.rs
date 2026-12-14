//! What the docs group gives the file tree and takes from it (COMP-7, COMP-9): the open document
//! and the notes of the library before each message of the tree, the keys of its name filter, and
//! what it tells, which goes to the root, but the structure, which the library keeps too, and its
//! commands.
use super::{Cmd, Docs, FieldMsg, Out};
use std::time::Instant;

/// A key or a paste in the name filter of the tree, as its message.
pub(super) fn field_of_tree(msg: FieldMsg) -> crate::core::tree::Msg {
    match msg {
        FieldMsg::Key { act, key } => crate::core::tree::Msg::FilterKey { act, key },
        FieldMsg::Paste(text) => crate::core::tree::Msg::FilterPaste(text),
    }
}

/// A message of the file tree at the time `at` of the message of the root, with what it tells: the
/// tree takes the instant (MSG-3).
pub(super) fn tree_update(
    docs: &mut Docs,
    msg: crate::core::tree::Msg,
    at: crate::core::shared::At,
) -> Vec<Out> {
    docs.tree_update(msg, at)
}

impl Docs {
    /// What the screen draws of the file tree (VIEW-1): the view of the tree.
    pub fn tree_view(&self) -> crate::core::tree::View<'_> {
        self.tree.view()
    }

    /// The open document, as the tree takes it: its path, its path from the root of the
    /// repository, and its place in the repository when it is a file of a worktree.
    fn open(&self) -> Option<crate::core::tree::Open> {
        let path = self.library.current()?.clone();
        Some(crate::core::tree::Open {
            path,
            rel: self.library.current_rel()?,
            place: self.library.open_in_repo(),
        })
    }

    /// A message of the file tree at the time `now`, after the open document and the notes of the
    /// library; what it tells goes to the root, but the structure, which the library keeps too,
    /// and its commands (COMP-7).
    fn tree_update(
        &mut self,
        msg: crate::core::tree::Msg,
        at: crate::core::shared::At,
    ) -> Vec<Out> {
        self.give_tree(at.instant);
        let outs = self.tree.update(msg, at.instant);
        outs.into_iter()
            .flat_map(|out| self.tree_said(out, at))
            .collect()
    }

    /// What the tree tells: a command goes on as a command of the group, what a key did in its
    /// filter as the words of a field, the structure to the library, and the rest to the root.
    fn tree_said(&mut self, out: crate::core::tree::Out, at: crate::core::shared::At) -> Vec<Out> {
        use crate::core::tree::Out as TreeOut;
        match out {
            TreeOut::Do(ask) => vec![Out::Do(Cmd::Tree(ask))],
            TreeOut::Typed(typed) => vec![Out::Typed(typed)],
            TreeOut::Structure(read) => {
                super::library_feed::update(self, crate::core::library::Msg::Structure(read), at)
            }
            out @ (TreeOut::Changed
            | TreeOut::BaseSet { .. }
            | TreeOut::View(_)
            | TreeOut::Open(_)
            | TreeOut::Deleted
            | TreeOut::Unused
            | TreeOut::FilterOpen(_)
            | TreeOut::File { .. }) => vec![Out::Tree(out)],
            out @ (TreeOut::Attach(_)
            | TreeOut::NewNote
            | TreeOut::Recap { .. }
            | TreeOut::BaseOf(_)
            | TreeOut::Moves(_)
            | TreeOut::Stale
            | TreeOut::Structured) => vec![Out::Tree(out)],
        }
    }

    /// The tree has the open document, and the notes of the notes folder when they or the day
    /// changed (FILES-58, FILES-69).
    fn give_tree(&mut self, now: Instant) {
        let open = self.open();
        self.tree.update(crate::core::tree::Msg::Open(open), now);
        if self.library.notes_rev() != self.notes_given {
            self.notes_given = self.library.notes_rev();
            let notes = self
                .library
                .notes_of_folder()
                .into_iter()
                .map(|(rel, title, day)| crate::core::tree::Note { rel, title, day })
                .collect();
            let today = self.library.today();
            self.tree
                .update(crate::core::tree::Msg::Notes { notes, today }, now);
        }
    }
}
