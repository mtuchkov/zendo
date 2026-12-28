//! The Documents pillar (docs/zendo/internals/pillars.md) and its group, the docs group, the parent
//! of the three groups of the documents (COMP-1, COMP-8, COMP-10): navigation (the library of the
//! documents with the file tree, the find panel, the base window of the worktree changed view and
//! the search of a link), editing (the editors of the note pane and the float, the tabs, the large
//! documents, and the delta with the visit that counts) and storage (the writes that wait for the
//! runtime, the moves, the undo history of the documents and the backups; D-S6-1). They send each
//! other out-messages, so they have one parent below the root.
use crate::core::shared as core_shared;
use std::path::PathBuf;

pub(in crate::core::docs) mod editing;
pub(in crate::core::docs) mod navigation;
pub(in crate::core::docs) mod storage;

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The navigation group: the library of the documents with the questions about a file, the
    /// file tree, the find panel, the base window and the search of a link (ADR 0008, FILES-4,
    /// FIND-1, FILES-91, LINK-8).
    navigation: navigation::Navigation,
    /// The editing group: the editor of the note pane and of the float with its read view, the
    /// tabs of the agent sessions, the large documents and the delta with the visit that counts
    /// (ACTIVE-2, TABS-3, A6b draft, WORK-1).
    editing: editing::Editing,
    /// The storage group: the writes that the runtime has not confirmed with the loads that
    /// waited for them, the moves that wait for their answers, the undo history and the backups
    /// that wait for the choice of the user (WRITE-13, WRITE-31, S76-26, UNDO-4, WRITE-23).
    storage: storage::Storage,
    /// The read cursor when the action of a key of read mode started: its soft stop starts there
    /// (PANES-42).
    read_mark: Option<(usize, usize)>,
    /// The steps of undo and redo of write mode that wait for a look at the file of their
    /// document, with that document, as no write of it waits: a change from outside that the disk
    /// did not tell yet comes into the loglet first (UNDO-12, UNDO-15).
    after_look: Vec<(PathBuf, core_shared::AfterWrite)>,
}

mod msg;
pub use msg::{Msg, News};
// What the commands, the news, the out-messages, the facts and the views of the group carry
// (PILLAR-4).
pub use editing::Geometry;
pub use storage::logs::Msg as LogsMsg;

mod cmd;
pub use cmd::Cmd;

mod out;
pub use out::Out;
use out::{editor_said, find_said, work_said};

impl Docs {
    /// The docs group of a run, with the library of the documents of the repository `root` and of
    /// the notes folder `notes` at the time `at`, before a document came.
    pub fn of(root: PathBuf, notes: PathBuf, at: core_shared::At) -> Docs {
        Docs {
            navigation: navigation::Navigation::of(root, notes, at),
            ..Docs::default()
        }
    }

    /// What the runtime tells goes to the child that asked for it.
    fn news(&mut self, news: News, at: core_shared::At) -> Vec<Out> {
        match news {
            News::Large(news) => self.editing_update(editing::Msg::large_news(news), at),
            News::Editor(news) => self.editing_update(editing::Msg::editor_news(news), at),
            News::Conflicts(news) => self.storage_update(storage::Msg::backup_news(news), at),
            News::Tabs(news) => self.editing_update(editing::Msg::tabs_news(news), at),
            News::Writes(news) => self.storage_update(storage::Msg::News(news), at),
            News::Work(news) => self.editing_update(editing::Msg::work_news(news), at),
            News::Find(news) => self.navigation_update(navigation::Msg::find_news(news), at),
            News::Tree(news) => self.navigation_update(navigation::Msg::tree_news(news), at),
            News::Library(news) => self.library_news(news, at),
            News::Plain(msg) => self.route((*msg).into(), at),
            News::Base(answer) => self.navigation_update(navigation::Msg::base_answer(answer), at),
            // An answer of a search of a link without the agent session of the user: the group
            // cannot tell that the user is where the search was asked, so it opens nothing
            // (LINK-8, TICKET-1); the root gives it with `Msg::news_here`.
            News::Link(_) => Vec::new(),
        }
    }

    /// The terminal got the focus back: write mode looks at its file at once, so that a change
    /// outside zendo goes into the loglet (UNDO-15).
    fn focused(&mut self, focused: bool, at: core_shared::At) -> Vec<Out> {
        if focused && self.writing() {
            return self.navigation_update(navigation::Msg::library_reload(), at);
        }
        Vec::new()
    }

    /// The message goes to its child, with the part of the time `at` of the message of the root
    /// that the child takes (MSG-3); what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg, at: core_shared::At) -> Vec<Out> {
        let before = self.shown();
        let mut outs = self.route(msg, at);
        self.drop_steps_of_others();
        let shown = self.shown();
        if shown != before {
            outs.push(Out::Shown(shown));
        }
        outs
    }

    /// The steps that wait for a look stay only while write mode on their document lasts: after
    /// the leave or with another document, the editor in front is not the one that they undo
    /// (UNDO-12, COMP-6).
    fn drop_steps_of_others(&mut self) {
        if self.after_look.is_empty() {
            return;
        }
        let front = self.writing().then(|| self.edit_path().cloned()).flatten();
        self.after_look
            .retain(|(path, _)| front.as_ref() == Some(path));
    }

    /// The facts of the group that choose the receiver of a key, a click or a paste (D-R1-2).
    fn shown(&self) -> core_shared::shown::DocsShown {
        core_shared::shown::DocsShown {
            writing: self.writing(),
            float_open: self.float_open(),
        }
    }

    fn route(&mut self, msg: Msg, at: core_shared::At) -> Vec<Out> {
        match msg {
            Msg::Write { path, body, new } => {
                self.storage_update(storage::Msg::Save { path, body, new }, at)
            }
            Msg::Quit => self.quit(at),
            Msg::Say { shown, lines } => self.say(shown, lines, at),
            Msg::Review { path, rel } => self.review(&path, rel).into_iter().collect(),
            Msg::Moved { old, new, follow } => self.moved_to(old, new, follow, at),
            Msg::Focused(focused) => self.focused(focused, at),
            Msg::News(news) => self.news(news, at),
            Msg::MoveRefused(words) => self.storage_update(storage::Msg::MoveRefused(words), at),
            Msg::TreeMove { old, target, asked } => {
                self.storage_update(storage::Msg::TreeMove { old, target, asked }, at)
            }
            Msg::KeepLog { rel } => self.keep_log(rel, at),
            Msg::Navigation(msg) => self.navigation_update(msg, at),
            Msg::Storage(msg) => self.storage_update(msg, at),
            Msg::Logs(msg) => self.storage_update(storage::Msg::Logs(msg), at),
            Msg::Field { at: field, msg } => {
                self.navigation_update(navigation::Msg::Field { at: field, msg }, at)
            }
            Msg::Editing(msg) => self.editing_update(msg, at),
            Msg::Wish(wish) => self.wish(wish, at),
        }
    }
}

mod backups;
mod editing_feed;
mod editor_doc_queries;
#[cfg(any(test, feature = "testing"))]
mod editor_doc_rows;
mod editor_feed;
mod editor_fit_queries;
mod editor_map_queries;
mod editor_pass_queries;
mod editor_queries;
mod editor_view;
mod large_queries;
mod loads;
mod moves;
mod msgs;
mod navigation_facts;
mod navigation_feed;
mod say;
mod say_text;
pub use say::SayStart;
pub use say_text::SAY_HERE;
mod plain;
mod quit;
mod storage_feed;
mod tabs_queries;
mod views;
mod wish;
mod wish_acts;
mod wish_fit;
mod work_queries;
mod wrap;
mod writes_queries;
pub use editing::{EditorPlain, WorkPlain};
pub use navigation::{FindPlain, LibraryPlain, TreePlain};
pub use plain::PlainMsg;
pub use wish::Wish;
pub use wish_fit::Fit;

#[cfg(test)]
#[path = "fake_disk_tests.rs"]
mod fake_disk;
#[cfg(test)]
#[path = "held_texts_tests.rs"]
mod held_texts;
#[cfg(test)]
#[path = "picks_tests.rs"]
mod picks;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "writes_facts_tests.rs"]
mod writes_facts;
