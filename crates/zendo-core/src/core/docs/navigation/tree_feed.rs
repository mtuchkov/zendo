//! What the navigation group gives the file tree and takes from it (COMP-7, COMP-9): the open
//! document and the notes of the library before each message of the tree, the keys of its name
//! filter, and what it tells, which goes to the docs group, but the structure, which the library
//! keeps too, and its commands.
use super::{Cmd, Navigation, Out, library, tree};
use crate::core::shared;
use crate::core::shared::field_msg::FieldMsg;

/// A key or a paste in the name filter of the tree, as its message.
pub(super) fn field_of_tree(msg: FieldMsg) -> tree::Msg {
    match msg {
        FieldMsg::Key { act, key } => tree::Msg::FilterKey { act, key },
        FieldMsg::Paste(text) => tree::Msg::FilterPaste(text),
    }
}

impl Navigation {
    /// The open document, as the tree takes it: its path, its path from the root of the
    /// repository, and its place in the repository when it is a file of a worktree.
    fn open(&self) -> Option<tree::Open> {
        let path = self.library.current()?.clone();
        Some(tree::Open {
            path,
            rel: self.library.current_rel()?,
            place: self.library.open_in_repo(),
        })
    }

    /// A message of the file tree at the time `now`, after the open document and the notes of the
    /// library; what it tells goes to the docs group, but the structure, which the library keeps
    /// too, and its commands (COMP-7).
    pub(super) fn tree_update(&mut self, msg: tree::Msg, at: shared::At) -> Vec<Out> {
        self.give_tree(at);
        let outs = self.tree.update(msg, at.instant);
        outs.into_iter()
            .flat_map(|out| self.tree_said(out, at))
            .collect()
    }

    /// What the tree tells: a command goes on as a command of the group, the structure to the
    /// library, and the rest to the docs group.
    fn tree_said(&mut self, out: tree::Out, at: shared::At) -> Vec<Out> {
        use crate::core::docs::navigation::tree::Out as TreeOut;
        match out {
            TreeOut::Do(ask) => vec![Out::Do(Cmd::Tree(ask))],
            TreeOut::Structure(read) => self.library_update(library::Msg::Structure(read), at),
            TreeOut::Flash(text) => vec![Out::Flash(text)],
            // FILES-147: `main` came: the delta reads its base again, and the recap of the worktree
            // is made again at the next check (WORK-16, FILES-100).
            TreeOut::MainMade => {
                let mut outs = vec![Out::BaseMoved];
                outs.extend(self.library_update(library::Msg::RecapAgain, at));
                outs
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
            | TreeOut::Structured
            | TreeOut::Fill
            | TreeOut::Toggle
            | TreeOut::Shown
            | TreeOut::Typed(_)) => vec![Out::Tree(out)],
        }
    }

    /// The tree has the open document, and the notes of the notes folder when the library tells
    /// that they or the day changed (FILES-58, FILES-69).
    fn give_tree(&mut self, at: shared::At) {
        let open = self.open();
        self.tree.update(tree::Msg::Open(open), at.instant);
        let outs = self.library.update(library::Msg::GiveNotes, at);
        for out in outs {
            if let library::Out::Notes { notes, today } = out {
                let notes = notes.into_iter();
                let notes = notes.map(|(rel, title, day)| tree::Note { rel, title, day });
                let notes = notes.collect();
                self.tree
                    .update(tree::Msg::Notes { notes, today }, at.instant);
            }
        }
    }
}
