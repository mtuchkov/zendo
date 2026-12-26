//! The navigation group of the documents (docs/zendo/internals/pillars.md, the groups of the
//! documents): the library of the documents with the questions about a file (ADR 0008), the file
//! tree (FILES-4), the find panel (FIND-1), the base window of the worktree changed view (FILES-91)
//! and the search of a link (LINK-8). Its parent, the docs group, gives it what the editors and the
//! storage group know as facts in its messages, and does what it asks of them, which it tells as
//! out-messages (COMP-3, COMP-7).
use crate::core::shared::At;
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use std::path::PathBuf;

pub(in crate::core::docs) mod base_pick;
pub(in crate::core::docs) mod find;
pub(in crate::core::docs) mod library;
pub(in crate::core::docs) mod link_open;
pub(in crate::core::docs) mod tree;

mod facts;
mod field;
mod library_feed;
mod msg;
mod msgs;
mod picks;
mod plain;
mod plain_library;
mod tree_feed;
pub(in crate::core::docs) use msg::{Cmd, Msg, Out};
pub(in crate::core::docs) use plain::Plain;
pub use plain::{FindPlain, LibraryPlain, TreePlain};

/// The models of the navigation group.
#[derive(Default)]
pub struct Navigation {
    /// The library: the documents and the open one, the questions about a file (ADR 0008).
    library: library::Library,
    /// The file tree (FILES-4).
    tree: tree::FileTree,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    find: find::Find,
    /// The name of the worktree changed view as a button, and the base window (FILES-91).
    base_pick: base_pick::BasePick,
    /// The search of a link that waits for its answer (LINK-8).
    link_open: link_open::LinkOpen,
}

impl Navigation {
    /// The navigation group of a run, with the library of the documents of the repository `root`
    /// and of the notes folder `notes` at the time `at`, before a document came.
    pub(in crate::core::docs) fn of(root: PathBuf, notes: PathBuf, at: At) -> Navigation {
        Navigation {
            library: library::Library::blank(root, notes, at),
            ..Navigation::default()
        }
    }

    /// The message goes to its child, or is a step of the group; what they tell goes to the docs
    /// group (COMP-3). `at`: the time of the message of the root, whose instant the tree takes
    /// (MSG-3). Each change of the load that waits comes first, in its order, also the change of
    /// an update that the group starts while it builds the outs: the docs group routes nothing
    /// before it has them, so a change that the routing starts comes later (WRITE-31).
    pub(in crate::core::docs) fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let (waits, rest): (Vec<Out>, Vec<Out>) = self
            .apply(msg, at)
            .into_iter()
            .partition(|out| matches!(out, Out::LoadWaits(_)));
        waits.into_iter().chain(rest).collect()
    }

    fn apply(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            // The documents of a load are news, which the library takes with the document that
            // write mode holds: the docs group gives them back with it (TOOLS-16).
            Msg::Library(library::Msg::Loaded {
                ticket,
                notes,
                gone,
                busy,
                ..
            }) => vec![Out::LoadNews(library::News::Loaded {
                ticket,
                notes,
                gone,
                busy,
            })],
            Msg::Library(msg) => self.library_update(msg, at),
            Msg::LibraryNews { news, held } => self.library_news(news, held, at),
            Msg::WritesWait(paths) => self.library_update(library::Msg::WritesWait(paths), at),
            Msg::HasText { path, body } => {
                drop(
                    self.library
                        .update(library::Msg::HasText { path, body }, at),
                );
                Vec::new()
            }
            Msg::Moved { old, new } => {
                drop(self.library.update(library::Msg::Moved { old, new }, at));
                Vec::new()
            }
            Msg::SaveBase {
                path,
                body,
                new,
                names,
            } => {
                // An open item of rule 2 (ADR 0048), counted: the group reads the text of the
                // library. The library cannot tell it as an out: `library_io::Out` is plain data of
                // zendo-base, and the text in it is a new pair `library_io::Out` →
                // `text::shared::Shared` of `graph_cross_edges`.
                let library = &self.library;
                let known = names.iter().find_map(|name| library.shared_body_of(name));
                vec![Out::SaveOn {
                    path,
                    body,
                    new,
                    known: known.cloned(),
                }]
            }
            Msg::LoadAgain => {
                let outs = self.library.update(library::Msg::Reload, at);
                outs.into_iter().flat_map(|out| self.said(out)).collect()
            }
            Msg::Tree(msg) => self.tree_update(msg, at),
            Msg::Find(msg) => self.find.update(msg).into_iter().map(Out::Find).collect(),
            Msg::BasePick(msg) => self.base_pick_msg(msg, at),
            Msg::LinkOpen { msg, here } => self.link_msg(msg, here),
            Msg::Field { at: field, msg } => self.field(field, msg, at),
            Msg::Plain(plain) => self.update(plain.into_msg(), at),
        }
    }

    /// What the screen draws of the library (VIEW-1): the view of the library.
    pub(in crate::core::docs) fn view(&self) -> library::View<'_> {
        self.library.view()
    }

    /// A key or a paste in the field `field`: the query of the find panel, the filter of the tree
    /// or the prompt of the library.
    fn field(&mut self, field: FieldAt, msg: FieldMsg, at: At) -> Vec<Out> {
        match field {
            FieldAt::Find => self
                .find
                .update(field::field_of_find(msg))
                .into_iter()
                .map(Out::Find)
                .collect(),
            FieldAt::Filter => self.tree_update(tree_feed::field_of_tree(msg), at),
            FieldAt::Prompt => self.library_update(field::field_of_library(msg), at),
        }
    }
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod tests;
