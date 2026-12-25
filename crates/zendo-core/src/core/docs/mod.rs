//! The Documents pillar (docs/zendo/internals/pillars.md) and its group, the docs group, the parent
//! of the components of the documents (COMP-1, COMP-8, COMP-10): the library of the documents with
//! the file tree and the find panel, the editors of the note pane and the float, the writes that
//! wait for the runtime, the undo history of the documents, and the delta with the visit that
//! counts. They send each other out-messages, so they have one parent below the root. The base
//! window of the file tree and the links of the note live in the pillar too, but their parent is
//! the root.
use crate::core::shared as core_shared;
use crate::core::shared::own_text::OwnText;
use crate::text::shared as text_shared;
use conflicts::Conflicts;
use editor::{Writer, read};
use find::Find;
use library::Library;
use logs::Logs;
use std::collections::BTreeMap;
use std::path::PathBuf;
use tree::FileTree;

pub mod base_pick;
pub mod conflicts;
pub mod editor;
pub mod find;
pub mod large;
pub mod library;
pub mod link_open;
pub mod logs;
pub mod tabs;
pub mod tree;
pub mod work;
pub mod writes;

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
}

mod msg;
pub use msg::{Msg, News};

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

    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    fn outside(&mut self, path: PathBuf, disk: String, at: core_shared::At) -> Option<Vec<Out>> {
        use writes::{Msg as WritesMsg, Out as WritesOut};
        let outs = self.writes_update(WritesMsg::News(writes::News::Outside {
            path: path.clone(),
            disk: disk.clone(),
        }));
        if let Some(WritesOut::Meets(own)) = outs.first() {
            return Some(backups::keep_both(self, path, own.clone()));
        }
        let merged = text_shared::Shared::from(outs.into_iter().find_map(|o| {
            if let WritesOut::Merged(m) = o {
                Some(m)
            } else {
                None
            }
        })?);
        let text = merged.trim_end_matches('\n').to_string();
        editor::update(
            &mut self.writer,
            editor::Msg::External {
                path: path.clone(),
                text,
            },
            at,
        );
        self.library.update(
            library::Msg::HasText {
                path: path.clone(),
                body: merged.clone(),
            },
            at,
        );
        self.load_before
            .asked(&path, &merged, self.library.waiting_load());
        Some(vec![loads::write(
            self,
            path,
            merged,
            (Some(disk.into()), false, false),
        )])
    }

    /// What the editor tells: it asks for the stored history of its document, which the store gives
    /// back to the editor (UNDO-4, UNDO-6); the rest goes on as the editor said it.
    fn editor_told(&mut self, out: editor::Out, at: core_shared::At) -> Vec<Out> {
        match out {
            editor::Out::ResumeLog { rel } => self.update(Msg::Logs(logs::Msg::Resume(rel)), at),
            out => vec![editor_said(out)],
        }
    }

    /// What the store of the histories tells: the history file is to be written again, or the
    /// history of a document goes on in the editor (UNDO-4).
    fn logs_said(&mut self, out: logs::Out, at: core_shared::At) -> Vec<Out> {
        match out {
            // The text is taken when the history changes: `Out::Logs` stays the last out of an
            // update that changes the history, so the root writes the newest text last (UNDO-4).
            logs::Out::Changed => vec![Out::Logs(OwnText::Logs(Box::new(self.logs.view())))],
            logs::Out::Resume(logs::Kept { log, text }) => {
                self.update(Msg::Editor(editor::Msg::Resume { log, text }), at)
            }
        }
    }

    /// The history of the editor goes to the store of the histories.
    fn keep_log(&mut self, rel: String, at: core_shared::At) -> Vec<Out> {
        let outs = editor::update(&mut self.writer, editor::Msg::History, at);
        let Some((log, text)) = outs.into_iter().find_map(|o| {
            if let editor::Out::History { log, text } = o {
                Some((log, text))
            } else {
                None
            }
        }) else {
            return vec![];
        };
        self.update(
            Msg::Logs(logs::Msg::Put {
                rel,
                kept: logs::Kept { log, text },
            }),
            at,
        )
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

mod backup_msgs;
mod backups;
mod choice;
mod editor_doc_queries;
mod editor_fit_queries;
mod editor_map_queries;
mod editor_pass_queries;
mod editor_queries;
mod editor_view;
mod find_msgs;
mod large_msgs;
mod large_queries;
mod library_feed;
mod loads;
mod logs_msgs;
mod move_names;
mod moves;
mod say;
mod say_text;
pub use say::SayStart;
pub use say_text::SAY_HERE;
mod quit;
mod tabs_feed;
mod tabs_msgs;
mod tree_feed;
mod views;
mod work_msgs;
mod work_queries;
mod wrap;
mod writes_msgs;
pub use moves::Follow;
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
