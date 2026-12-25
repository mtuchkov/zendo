//! The Documents pillar (docs/zendo/internals/pillars.md) and its group, the docs group, the parent
//! of the components of the documents (COMP-1, COMP-8, COMP-10): the library of the documents with
//! the file tree and the find panel, the editors of the note pane and the float, the writes that
//! wait for the runtime, the undo history of the documents, and the delta with the visit that
//! counts, the base window of the worktree changed view, and the search of a link (D-S6-1). They
//! send each other out-messages, so they have one parent below the root.
use crate::core::shared as core_shared;
use editor::{Writer, read};
use find::Find;
use library::Library;
use std::collections::BTreeMap;
use std::path::PathBuf;
use tree::FileTree;

pub(in crate::core::docs) mod base_pick;
pub(in crate::core::docs) mod editor;
pub(in crate::core::docs) mod find;
pub(in crate::core::docs) mod large;
pub(in crate::core::docs) mod library;
pub(in crate::core::docs) mod link_open;
pub(in crate::core::docs) mod storage;
pub(in crate::core::docs) mod tabs;
pub(in crate::core::docs) mod tree;
pub(in crate::core::docs) mod work;

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The library: the documents and the open one, the questions about a file (ADR 0008).
    library: Library,
    /// The file tree (FILES-4).
    tree: FileTree,
    /// The number of the change of the notes that the tree has (FILES-69).
    notes_given: u64,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    find: Find,
    /// The note pane and the float: the draft in the editor and its reader (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    writer: Writer,
    /// The storage group: the writes that the runtime has not confirmed with the loads that
    /// waited for them, the moves that wait for their answers, the undo history and the backups
    /// that wait for the choice of the user (WRITE-13, WRITE-31, S76-26, UNDO-4, WRITE-23).
    storage: storage::Storage,
    /// The delta and the visit that counts.
    work: work::Work,
    /// The tabs of the note pane of each agent session (TABS-3).
    tabs: BTreeMap<usize, tabs::Tabs>,
    /// The large documents whose text stays on disk (A6b draft).
    large: large::LargeDocs,
    /// The name of the worktree changed view as a button, and the base window (FILES-91).
    base_pick: base_pick::BasePick,
    /// The search of a link that waits for its answer (LINK-8).
    link_open: link_open::LinkOpen,
}

mod msg;
pub use msg::{Msg, News};
// What the commands, the news, the out-messages, the facts and the views of the group carry
// (PILLAR-4).
pub use editor::{Geometry, Msg as EditorMsg, Out as EditorOut, shown_to_source_in};
pub use library::Out as LibraryOut;
pub use storage::conflicts::window as conflicts_window;
pub use storage::logs::Msg as LogsMsg;
pub use tree::{Out as TreeOut, View as TreeView};

mod cmd;
pub use cmd::Cmd;

mod field;
pub use field::{FieldAt, FieldMsg};

mod out;
pub use out::Out;
use out::{editor_said, find_said, work_said};

impl Docs {
    /// The docs group of a run, with the library of the documents of the repository `root` and of
    /// the notes folder `notes` at the time `at`, before a document came.
    pub fn of(root: PathBuf, notes: PathBuf, at: core_shared::At) -> Docs {
        Docs {
            library: Library::blank(root, notes, at),
            ..Docs::default()
        }
    }

    /// What the runtime tells goes to the child that asked for it.
    fn news(&mut self, news: News, at: core_shared::At) -> Vec<Out> {
        match news {
            News::Large(news) => self.update(Msg::Large(large::Msg::News(news)), at),
            News::Editor(news) => self.update(Msg::Editor(editor::Msg::News(news)), at),
            News::Conflicts(news) => self.storage_update(storage::Msg::backup_news(news), at),
            News::Tabs(news) => self.update(Msg::Tabs(tabs::Msg::News(news)), at),
            News::Writes(news) => loads::writes_news(self, news, at),
            News::Work(news) => self.update(Msg::Work(work::Msg::News(news)), at),
            News::Find(news) => self.update(Msg::Find(find::Msg::News(news)), at),
            News::Tree(news) => tree_feed::tree_update(self, tree::Msg::News(news), at),
            News::Library(news) => library_feed::news(self, news, at),
            News::Plain(msg) => self.update((*msg).into(), at),
            News::Base(answer) => self.base_pick_msg(base_pick::Msg::Answer(answer), at),
            // An answer of a search of a link without the agent session of the user: the group
            // cannot tell that the user is where the search was asked, so it opens nothing
            // (LINK-8, TICKET-1); the root gives it with `Msg::news_here`.
            News::Link(_) => Vec::new(),
        }
    }

    /// A key or a paste in the field `field`: the query of the find panel, the filter of the tree or
    /// the prompt of the library.
    fn field(&mut self, field: FieldAt, msg: FieldMsg, at: core_shared::At) -> Vec<Out> {
        match field {
            FieldAt::Find => self
                .find
                .update(field::field_of_find(msg))
                .into_iter()
                .map(find_said)
                .collect(),
            FieldAt::Filter => tree_feed::tree_update(self, tree_feed::field_of_tree(msg), at),
            FieldAt::Prompt => library_feed::update(self, field::field_of_library(msg), at),
        }
    }

    /// The terminal got the focus back: write mode looks at its file at once, so that a change
    /// outside zendo goes into the loglet (UNDO-15).
    fn focused(&mut self, focused: bool, at: core_shared::At) -> Vec<Out> {
        if focused && self.writing() {
            return library_feed::update(self, library::Msg::Reload, at);
        }
        Vec::new()
    }

    /// A message of the large documents: a fit while the view is gone hides it; a change on the
    /// disk scans again only the large document that shows (A6W-31).
    fn large_msg(&mut self, msg: large::Msg, at: core_shared::At) -> Vec<Out> {
        match msg {
            large::Msg::Fit { .. } if self.view_left() => {
                self.update(Msg::Large(large::Msg::Hide), at)
            }
            large::Msg::Touched if !self.large_shows() => Vec::new(),
            msg => {
                let outs = self.large.update(msg);
                outs.into_iter()
                    .flat_map(|out| backups::large_said(self, out, at))
                    .collect()
            }
        }
    }

    /// The message goes to its child, with the part of the time `at` of the message of the root
    /// that the child takes (MSG-3); what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg, at: core_shared::At) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Library(library::Msg::Loaded {
                ticket,
                notes,
                gone,
                busy,
                ..
            }) => library_feed::news(
                self,
                library::News::Loaded {
                    ticket,
                    notes,
                    gone,
                    busy,
                },
                at,
            ),
            Msg::Write { path, body, new } => loads::save(self, (path, body, new), at),
            Msg::Quit => self.quit(at),
            Msg::Say { shown, lines } => self.say(shown, lines, at),
            Msg::Review { path, rel } => self.review(&path, rel).into_iter().collect(),
            Msg::Moved { old, new, follow } => self.moved_to(old, new, follow, at),
            Msg::BasePick(msg) => self.base_pick_msg(msg, at),
            Msg::LinkOpen { msg, here } => self.link_msg(msg, here),
            Msg::Large(msg) => self.large_msg(msg, at),
            Msg::Focused(focused) => self.focused(focused, at),
            Msg::News(news) => self.news(news, at),
            Msg::MoveRefused(words) => self.storage_update(storage::Msg::MoveRefused(words), at),
            Msg::TreeMove { old, target, asked } => {
                self.storage_update(storage::Msg::TreeMove { old, target, asked }, at)
            }
            Msg::KeepLog { rel } => self.keep_log(rel, at),
            Msg::Library(msg) => library_feed::update(self, msg, at),
            Msg::Tabs(msg) => self.tabs_update(msg),
            Msg::Storage(msg) => self.storage_update(msg, at),
            Msg::Logs(msg) => self.storage_update(storage::Msg::Logs(msg), at),
            Msg::Field { at: field, msg } => self.field(field, msg, at),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(work_said).collect(),
            Msg::Tree(msg) => tree_feed::tree_update(self, msg, at),
            Msg::Find(msg) => self.find.update(msg).into_iter().map(find_said).collect(),
            Msg::Reader(msg) => read::update(&mut self.writer, msg, at.instant)
                .into_iter()
                .map(editor_said)
                .collect(),
            Msg::Editor(msg) => editor::update(&mut self.writer, msg, at)
                .into_iter()
                .flat_map(|out| self.editor_told(out, at))
                .collect(),
        }
    }
}

mod backups;
mod editor_doc_queries;
mod editor_feed;
mod editor_fit_queries;
mod editor_map_queries;
mod editor_pass_queries;
mod editor_queries;
mod editor_view;
mod large_queries;
mod library_feed;
mod loads;
mod moves;
mod msgs;
mod say;
mod say_text;
pub use say::SayStart;
pub use say_text::SAY_HERE;
mod picks;
mod plain;
mod plain_editor;
mod plain_library;
mod quit;
mod storage_feed;
mod tabs_feed;
mod tabs_queries;
mod tree_feed;
mod views;
mod work_queries;
mod wrap;
mod writes_queries;
pub use plain::{FindPlain, PlainMsg, TreePlain, WorkPlain};
pub use plain_editor::EditorPlain;
pub use plain_library::LibraryPlain;

#[cfg(test)]
#[path = "fake_disk_tests.rs"]
mod fake_disk;
#[cfg(test)]
#[path = "held_texts_tests.rs"]
mod held_texts;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "writes_facts_tests.rs"]
mod writes_facts;
