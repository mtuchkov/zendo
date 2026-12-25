//! The Documents pillar (docs/zendo/internals/pillars.md) and its group, the docs group, the parent
//! of the components of the documents (COMP-1, COMP-8, COMP-10): the library of the documents with
//! the file tree and the find panel, the editors of the note pane and the float, the writes that
//! wait for the runtime, the undo history of the documents, and the delta with the visit that
//! counts, the base window of the worktree changed view, and the search of a link (D-S6-1). They
//! send each other out-messages, so they have one parent below the root.
use crate::core::shared as core_shared;
use conflicts::Conflicts;
use editor::{Writer, read};
use find::Find;
use logs::Logs;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(in crate::core::docs) mod base_pick;
pub(in crate::core::docs) mod conflicts;
pub(in crate::core::docs) mod editor;
pub(in crate::core::docs) mod find;
pub(in crate::core::docs) mod large;
pub(in crate::core::docs) mod library;
pub(in crate::core::docs) mod link_open;
pub(in crate::core::docs) mod logs;
pub(in crate::core::docs) mod tabs;
pub(in crate::core::docs) mod tree;
pub(in crate::core::docs) mod work;
pub(in crate::core::docs) mod writes;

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
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    writes: writes::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    logs: Logs,
    /// The backups `name~~` that wait for the choice of the user (WRITE-23).
    conflicts: Conflicts,
    /// The delta and the visit that counts.
    work: work::Work,
    /// For each write that the runtime has not answered, the load that waited when the model
    /// asked for it (WRITE-31, S75-4, S75-9).
    load_before: loads::Loads,
    /// The tabs of the note pane of each agent session (TABS-3).
    tabs: BTreeMap<usize, tabs::Tabs>,
    /// The moves that the core asked for and the runtime has not answered: the library has the
    /// text under the new name, the editors and the writes under the old one (S76-26, S76-27).
    moving: moves::Moves,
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
pub use base_pick::{Answer as BaseAnswer, Cmd as BaseCmd, Found as BaseFound};
pub use conflicts::{
    Cmd as ConflictsCmd, Light as ConflictsLight, News as ConflictsNews, Row as ConflictsRow,
    window as conflicts_window,
};
pub use editor::{
    Annotated, Annotation, Cmd as EditorCmd, Comments, DocumentBody, DocumentChange, Float,
    Geometry, Msg as EditorMsg, News as EditorNews, Out as EditorOut, shown_to_source_in,
};
pub use find::{
    Cmd as FindCmd, FindMode, FromCode, News as FindNews, Out as FindOut, Row as FindRow, WorkerCmd,
};
pub use large::{Large, LargeDocs, Msg as LargeMsg, Out as LargeOut, View as LargeView};
pub use library::prompt::FilePrompt;
pub use library::{
    Cmd as LibraryCmd, Library, Msg as LibraryMsg, News as LibraryNews, Out as LibraryOut, TreeAct,
};
pub use link_open::{Cmd as LinkCmd, LinkAsk, News as LinkNews, Opening};
pub use logs::Msg as LogsMsg;
pub use tabs::whose::{
    Facts as WhoseFacts, Files as WhoseFiles, Msg as WhoseMsg, Nested as WhoseNested, Whose,
};
pub use tabs::{
    Cmd as TabsCmd, News as TabsNews, Out as TabsOut, SessionMsg, Tabs, View as TabsView,
};
pub use tree::{
    Change as TreeChange, Cmd as TreeCmd, FileTree, Msg as TreeMsg, News as TreeNews,
    Out as TreeOut, View as TreeView,
};
pub use work::{
    Base as WorkBase, Cmd as WorkCmd, Diffed, ENGAGED, Msg as WorkMsg, News as WorkNews,
    Out as WorkOut,
};
pub use writes::{Cmd as WritesCmd, News as WritesNews, Out as WritesOut};

mod cmd;
pub use cmd::Cmd;

mod field;
pub use field::{FieldAt, FieldMsg};

mod out;
pub use out::Out;
use out::{editor_said, find_said};

impl Docs {
    /// The docs group of a run, with the library of the documents of the repository `root` and of
    /// the notes folder `notes` at the time `at`, before a document came.
    pub fn of(root: PathBuf, notes: PathBuf, at: core_shared::At) -> Docs {
        Docs {
            library: Library::blank(root, notes, at),
            ..Docs::default()
        }
    }

    /// The loglets of the documents (UNDO-4): the unit tests read them.
    #[cfg(test)]
    fn logs(&self) -> &Logs {
        &self.logs
    }

    /// A message of the writes: the writes of a path of which no write runs any more have their
    /// loads no more (WRITE-31, S75-12).
    fn writes_update(&mut self, msg: writes::Msg) -> Vec<writes::Out> {
        let path = self.load_before.answered(&msg).cloned();
        let outs = self.writes.update(msg);
        path.filter(|path| !self.writes.runs(path))
            .into_iter()
            .for_each(|path| self.load_before.forget(&path));
        outs
    }

    /// What the runtime tells goes to the child that asked for it.
    fn news(&mut self, news: News, at: core_shared::At) -> Vec<Out> {
        match news {
            News::Large(news) => self.update(Msg::Large(large::Msg::News(news)), at),
            News::Editor(news) => self.update(Msg::Editor(editor::Msg::News(news)), at),
            News::Conflicts(news) => backups::conflicts_news(self, news, at),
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
            Msg::Conflicts(msg) => backups::conflicts_msg(self, msg, at),
            Msg::Moved { old, new, follow } => self.moved_to(old, new, follow, at),
            Msg::BasePick(msg) => self.base_pick_msg(msg, at),
            Msg::LinkOpen { msg, here } => self.link_msg(msg, here),
            Msg::Large(msg) => self.large_msg(msg, at),
            Msg::Focused(focused) => self.focused(focused, at),
            Msg::News(news) => self.news(news, at),
            Msg::MoveRefused(words) => {
                self.moving.2.push(words);
                vec![]
            }
            Msg::TreeMove { old, target, asked } => {
                self.moving.tree_move(old, target, asked);
                vec![]
            }
            Msg::KeepLog { rel } => self.keep_log(rel, at),
            Msg::Library(msg) => library_feed::update(self, msg, at),
            Msg::Tabs(msg) => self.tabs_update(msg),
            Msg::Writes(writes::Msg::News(writes::News::Ended { path, done })) => {
                loads::ended(self, path, done)
            }
            Msg::Writes(msg) => self
                .writes_update(msg)
                .into_iter()
                .map(Out::Writes)
                .collect(),
            Msg::Logs(msg) => self
                .logs
                .update(msg, at.local)
                .into_iter()
                .flat_map(|out| self.logs_said(out, at))
                .collect(),
            Msg::Field { at: field, msg } => self.field(field, msg, at),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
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
mod choice;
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
mod move_names;
mod moves;
mod msgs;
mod say;
mod say_text;
pub use say::SayStart;
pub use say_text::SAY_HERE;
mod quit;
mod tabs_feed;
mod tree_feed;
mod views;
mod work_queries;
mod wrap;
pub use moves::Follow;
mod picks;
mod plain;
mod plain_editor;
mod plain_library;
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
