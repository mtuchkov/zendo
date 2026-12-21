//! The docs group, the parent of the components of the documents (COMP-1, COMP-8, COMP-10): the
//! library of the documents with the file tree and the find panel, the editors of the note pane and
//! the float, the writes that wait for the runtime, the undo history of the documents, and the
//! delta with the visit that counts. They send each other out-messages, so they have one parent
//! below the root.
use crate::core::app::Writer;
use crate::core::library::Library;
use crate::core::{app, conflicts, editor, find, large, library, logs, shared as core_shared, tabs, tree, work, writes};
use crate::core::conflicts::Conflicts;
use crate::core::editor::read;
use crate::core::find::Find;
use crate::core::logs::Logs;
use crate::core::shared::own_text::OwnText;
use crate::core::tabs::{Tabs, sessions};
use crate::core::tree::FileTree;
use crate::text::shared as text_shared;
use crate::text::field::Typed;
use std::path::{Path, PathBuf};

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
    tabs: sessions::Sessions,
    /// The moves that the core asked for and the runtime has not answered: the library has the
    /// text under the new name, the editors and the writes under the old one (S76-26, S76-27).
    moving: moves::Moves,
    /// The large documents whose text stays on disk (A6b draft).
    large: large::LargeDocs,
}

/// A message of the docs group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    /// A message of the library of documents.
    Library(library::Msg),
    Editor(editor::Msg),
    Reader(read::Msg),
    Find(find::Msg),
    /// A message of the file tree.
    Tree(tree::Msg),
    Work(work::Msg),
    Writes(writes::Msg),
    Logs(logs::Msg),
    /// A message of the tabs of the agent sessions.
    Tabs(tabs::Msg),
    /// The disk refused a move during a quit, with these words: the words after the exit name it
    /// (FAIL-6, B4B-90).
    MoveRefused(String),
    /// A message of the large documents (A6b draft).
    Large(large::Msg),
    /// What the runtime tells the group, which the root gives on (COMP-6).
    News(News),
    /// The tree asked for the move of `old` to `target` with `asked`, else its answer came
    /// (B4B-221, B4B-222).
    TreeMove { old: PathBuf, target: PathBuf, asked: bool },
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
    /// Write `body` to the document `path`: the library has the text at once, and the
    /// write holds what the file had before (WRITE-13); `new` for the first save of a new note.
    Write { path: PathBuf, body: text_shared::Shared, new: bool },
    /// A message of the backups that wait (WRITE-23).
    Conflicts(conflicts::Msg),
    /// The document `rel` is on disk: the history of the editor goes to the store (UNDO-4).
    KeepLog { rel: String },
    /// The model takes the file `old` as `new` now: the library and the visit follow it, and the
    /// editors that hold it and its writes that wait as `follow` says (FILES-13, NOTE-35).
    Moved { old: PathBuf, new: PathBuf, follow: Follow },
}

/// What the runtime tells the docs group: the root gives it on in `Msg::News` (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the runtime tells the editor: the room for the text of the next save, the answer of a
    /// source of annotations (BUDGET-1, DOC-24).
    Editor(editor::News),
    /// The answer of a scan, a read or a save of a large document (A6b draft).
    Large(large::News),
    /// What the runtime tells the backups: what it found at a file and its backup, or did with
    /// them, and the answer of the light model about the lost changes (WRITE-23, WRITE-20).
    Conflicts(conflicts::News),
    /// What the runtime tells the tabs (TABS-21, TABS-22).
    Tabs(tabs::News),
    /// What the runtime tells the writes: a write ended or failed, the requests of a path ended,
    /// or the file changed outside, which merges into the text that waits (WRITE-12, S76-21).
    Writes(writes::News),
    /// What the runtime tells the work: a diff of the delta pane, the text of its changes, or the
    /// text of its base (WORK-8, WORK-14).
    Work(work::News),
    /// What the runtime tells the find panel: the answers of its worker, the titles of files, the
    /// file of its preview (FIND-36).
    Find(find::News),
    /// What the runtime tells the file tree: the answer of a scan, `project-structure.toml`
    /// (ADR 0009).
    Tree(tree::News),
    /// What the runtime tells the library: the documents of a load, the answer of an open, what a
    /// look found, the hashes and the marks, the folders of a question, the changes of a worktree,
    /// the label of the sync (ADR 0008).
    Library(library::News),
    /// The one news that is a request of a test, not a fact of the runtime: a step of a test with
    /// no key, which the test driver sends as a key sends it (decision D3 of #188). It carries the
    /// message of one child, narrowed to the requests that a test sends (`PlainMsg`), in plain
    /// data, as the root `Msg` is `Send`; the group takes it as that message, and the children
    /// pass its requests up.
    Plain(Box<PlainMsg>),
}

mod cmd;
pub use cmd::Cmd;

mod field;
pub use field::{FieldAt, FieldMsg};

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
    TabsCancel { session: usize, ticket: core_shared::Ticket },
    /// Cancel the request `ticket` of the library, the task `task` of the root, which a newer one
    /// makes old or the library ended (TICKET-6, TICKET-7): the root wraps it in its own safe
    /// command, after its own commands (COMP-5, ADR 0042).
    Cancel { task: app::Task, ticket: core_shared::Ticket },
    /// A command of the backup of `path` failed: a quit that waits for its text keeps its words
    /// (WRITE-7, S74-26).
    BackupFailed(PathBuf),
}

impl Out {
    /// The cancel of the request `ticket` of `part` of the large document `doc`: the root wraps it
    /// in its own safe command, as the task of the command names it (`Cmd::task`, TICKET-7).
    fn large_cancel(doc: u64, part: core_shared::large_doc::Part, ticket: core_shared::Ticket) -> Out {
        Out::Cancel { task: app::Task::Large(doc, part), ticket }
    }
}

/// What the tabs of agent session `session` tell: a question goes on as a command of the group,
/// after the cancel of the question that it makes old (TABS-21, TICKET-6).
fn tabs_said(session: usize, out: tabs::Out) -> Vec<Out> {
    match out {
        tabs::Out::Ask { ask, replaced } => replaced.map(|ticket| Out::TabsCancel { session, ticket }).into_iter().chain([Out::Do(Cmd::Tabs { session, ask })]).collect(),
        out => vec![Out::Tabs(out)],
    }
}

/// What the editor or its read view tells: a command goes on as a command of the group.
fn editor_said(out: editor::Out) -> Out {
    match out {
        editor::Out::Do(ask) => Out::Do(Cmd::Editor(ask)),
        out => Out::Editor(out),
    }
}

/// What the find panel tells: a command goes on as a command of the group, and what a key did in
/// its query as the words of a field.
fn find_said(out: find::Out) -> Out {
    match out {
        find::Out::Do(ask) => Out::Do(Cmd::Find(ask)),
        find::Out::Typed(typed) => Out::Typed(typed),
        out => Out::Find(out),
    }
}

/// A key or a paste in the query of the find panel, as its message.
fn field_of_find(msg: FieldMsg) -> find::Msg {
    match msg {
        FieldMsg::Key { act, key } => find::Msg::Key { act, key },
        FieldMsg::Paste(text) => find::Msg::Paste(text),
    }
}

impl Docs {
    /// The docs group of a run, with the library of the documents of the repository `root` and of
    /// the notes folder `notes` at the time `at`, before a document came.
    pub fn of(root: PathBuf, notes: PathBuf, at: core_shared::At) -> Docs {
        Docs { library: Library::blank(root, notes, at), ..Docs::default() }
    }

    /// The documents and the open one, the questions about a file: the unit tests read the model.
    #[cfg(test)]
    pub(crate) fn files(&self) -> &Library {
        &self.library
    }

    /// What the screen draws of the find panel (FIND-1): the view of the panel.
    pub fn find_view(&self) -> find::View<'_> {
        self.find.view()
    }

    /// The note pane and the float.
    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) fn writes(&self) -> &writes::Writes {
        &self.writes
    }

    /// What the question of a backup that waits for the choice of the user shows (WRITE-18 to
    /// WRITE-20): the view of the backups.
    pub fn conflicts_view(&self) -> conflicts::View {
        self.conflicts.view()
    }

    /// A backup of `path` waits for the choice of the user: a move, a rename or a delete of the
    /// file waits too (WRITE-26).
    pub fn backup_holds(&self, path: &Path) -> bool {
        self.conflicts.holds(path)
    }

    /// The load that waited when the model asked for the write of `text` to `path` still waits:
    /// it may have read the file before the write ended (WRITE-31, S75-4, S75-9).
    pub fn load_from_before(&self, path: &Path, text: &text_shared::Shared) -> bool {
        self.load_before.before(path, text, self.library.waiting_load())
    }

    /// The writes that wait for the answer of a move, each with the move, as its old and new names:
    /// the exit names them when it gives them up (B4B-91).
    pub fn writes_held_by_moves(&self) -> Vec<(PathBuf, (PathBuf, PathBuf))> {
        self.moving.held_writes().map(|(path, after)| (path.clone(), after.clone())).collect()
    }

    /// The moves that the disk refused during a quit, with their words (B4B-90).
    pub fn moves_refused(&self) -> &[String] {
        &self.moving.2
    }

    /// A text of zendo that waits for the choice of a version and that no file holds: its path
    /// (S74-20); the first of `texts_in_no_file`.
    pub fn text_in_no_file(&self) -> Option<PathBuf> {
        self.texts_in_no_file().into_iter().next()
    }

    /// Each document whose write waits for the choice of a version and whose text no file holds
    /// (B4B-81).
    pub fn texts_in_no_file(&self) -> Vec<PathBuf> {
        let lost = |path: &&PathBuf| self.writes.text_of(path).is_some_and(|(_, latest)| self.conflicts.text_of_zendo(path) != Some(latest));
        self.writes.held_paths().filter(lost).cloned().collect()
    }

    /// The undo history keeps the document `rel`: its name is taken (UNDO-4, NOTE-35).
    pub fn has_log(&self, rel: &str) -> bool {
        self.logs.has(rel)
    }

    /// The loglets of the documents (UNDO-4): the unit tests read them.
    #[cfg(test)]
    fn logs(&self) -> &Logs {
        &self.logs
    }

    /// The delta and the visit that counts: the unit tests read them.
    #[cfg(test)]
    pub fn work(&self) -> &work::Work {
        &self.work
    }

    /// What the screen shows of the delta pane: the view of the work.
    pub fn work_view(&self) -> work::View {
        self.work.view()
    }

    /// The tabs of the note pane of agent session `session`, when it has some.
    pub fn tabs(&self, session: usize) -> Option<&Tabs> {
        self.tabs.of(session)
    }

    /// The tabs of each agent session.
    pub fn all_tabs(&self) -> impl Iterator<Item = (usize, &Tabs)> {
        self.tabs.all()
    }

    /// The large documents, and the read view of the one that the note pane shows (A6b draft): the
    /// unit tests read them.
    #[cfg(test)]
    pub fn large(&self) -> &large::LargeDocs {
        &self.large
    }

    /// The read view of the large document that the note pane shows, while it is the current
    /// document: the unit tests read it.
    #[cfg(test)]
    pub fn large_view(&self) -> Option<&large::View> {
        self.large.shown().filter(|view| self.library.current().map(PathBuf::as_path) == Some(view.path()))
    }

    /// A message of the writes: the writes of a path of which no write runs any more have their
    /// loads no more (WRITE-31, S75-12).
    fn writes_update(&mut self, msg: writes::Msg) -> Vec<writes::Out> {
        let path = self.load_before.answered(&msg).cloned();
        let outs = self.writes.update(msg);
        path.filter(|path| !self.writes.runs(path)).into_iter().for_each(|path| self.load_before.forget(&path));
        outs
    }

    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    fn outside(&mut self, path: PathBuf, disk: String, at: core_shared::At) -> Option<Vec<Out>> {
        use crate::core::writes::{Msg as WritesMsg, Out as WritesOut};
        let outs = self.writes_update(WritesMsg::News(writes::News::Outside { path: path.clone(), disk: disk.clone() }));
        if let Some(WritesOut::Meets(own)) = outs.first() {
            return Some(backups::keep_both(self, path, own.clone()));
        }
        let merged = text_shared::Shared::from(outs.into_iter().find_map(|o| if let WritesOut::Merged(m) = o { Some(m) } else { None })?);
        let text = merged.trim_end_matches('\n').to_string();
        editor::update(&mut self.writer, editor::Msg::External { path: path.clone(), text }, at);
        self.library.update(library::Msg::HasText { path: path.clone(), body: merged.clone() }, at);
        self.load_before.asked(&path, &merged, self.library.waiting_load());
        Some(vec![loads::write(self, path, merged, (Some(disk.into()), false, false))])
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
            logs::Out::Resume(logs::Kept { log, text }) => self.update(Msg::Editor(editor::Msg::Resume { log, text }), at),
        }
    }

    /// The history of the editor goes to the store of the histories.
    fn keep_log(&mut self, rel: String, at: core_shared::At) -> Vec<Out> {
        let outs = editor::update(&mut self.writer, editor::Msg::History, at);
        let Some((log, text)) = outs.into_iter().find_map(|o| if let editor::Out::History { log, text } = o { Some((log, text)) } else { None }) else {
            return vec![];
        };
        self.update(Msg::Logs(logs::Msg::Put { rel, kept: logs::Kept { log, text } }), at)
    }



    /// The message goes to its child, with the part of the time `at` of the message of the root
    /// that the child takes (MSG-3); what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg, at: core_shared::At) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Library(library::Msg::Loaded { ticket, notes, gone, busy, .. }) => library_feed::news(self, library::News::Loaded { ticket, notes, gone, busy }, at),
            Msg::Write { path, body, new } => loads::save(self, (path, body, new), at),
            Msg::Conflicts(msg) => backups::conflicts_msg(self, msg, at),
            Msg::Moved { old, new, follow } => {
                // A move that the core asks for waits for its answer; the undo of its refusal
                // ends it (S76-27, S76-33).
                match follow {
                    Follow::Asked => self.moving.asked(&old, &new),
                    Follow::Back => self.moving.answered(&new, &old),
                    Follow::Now => {}
                }
                // The writes that waited for a move that went back go where the file is (B4B-90).
                let back = if follow == Follow::Back { self.moving.writes_back(&new, &old) } else { Vec::new() };
                self.library.update(library::Msg::Moved { old: old.clone(), new: new.clone() }, at);
                moves::follow(self, old, new, follow == Follow::Now, at);
                back.into_iter().map(|(was, write)| moves::send_back(self, was, write)).collect()
            }
            Msg::Large(large::Msg::Fit { .. }) if self.view_left() => self.update(Msg::Large(large::Msg::Hide), at),
            Msg::Large(msg) => {
                let outs = self.large.update(msg);
                outs.into_iter().flat_map(|out| backups::large_said(self, out, at)).collect()
            }
            Msg::News(News::Large(news)) => self.update(Msg::Large(large::Msg::News(news)), at),
            Msg::News(News::Editor(news)) => self.update(Msg::Editor(editor::Msg::News(news)), at),
            Msg::News(News::Conflicts(news)) => backups::conflicts_news(self, news, at),
            Msg::News(News::Tabs(news)) => self.update(Msg::Tabs(tabs::Msg::News(news)), at),
            Msg::News(News::Writes(news)) => loads::writes_news(self, news, at),
            Msg::News(News::Work(news)) => self.update(Msg::Work(work::Msg::News(news)), at),
            Msg::News(News::Find(news)) => self.update(Msg::Find(find::Msg::News(news)), at),
            Msg::News(News::Tree(news)) => tree_feed::tree_update(self, tree::Msg::News(news), at),
            Msg::News(News::Library(news)) => library_feed::news(self, news, at),
            Msg::News(News::Plain(msg)) => self.update((*msg).into(), at),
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
            Msg::Tabs(msg) => self.tabs.update(msg).into_iter().flat_map(|(session, out)| tabs_said(session, out)).collect(),
            Msg::Writes(writes::Msg::News(writes::News::Ended { path, done })) => loads::ended(self, path, done),
            Msg::Writes(msg) => self.writes_update(msg).into_iter().map(Out::Writes).collect(),
            Msg::Logs(msg) => self.logs.update(msg, at.local).into_iter().flat_map(|out| self.logs_said(out, at)).collect(),
            Msg::Field { at: FieldAt::Find, msg } => self.find.update(field_of_find(msg)).into_iter().map(find_said).collect(),
            Msg::Field { at: FieldAt::Filter, msg } => tree_feed::tree_update(self, tree_feed::field_of_tree(msg), at),
            Msg::Field { at: FieldAt::Prompt, msg } => library_feed::update(self, field::field_of_library(msg), at),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
            Msg::Tree(msg) => tree_feed::tree_update(self, msg, at),
            Msg::Find(msg) => self.find.update(msg).into_iter().map(find_said).collect(),
            Msg::Reader(msg) => read::update(&mut self.writer, msg, at.instant).into_iter().map(editor_said).collect(),
            Msg::Editor(msg) => editor::update(&mut self.writer, msg, at).into_iter().flat_map(|out| self.editor_told(out, at)).collect(),
        }
    }
}

mod backups;
mod large_queries;
mod work_queries;
mod library_feed;
mod tree_feed;
mod loads;
mod move_names;
mod moves;
mod wrap;
pub use moves::Follow;
mod plain;
mod plain_editor;
mod plain_library;
pub use plain::{FindPlain, PlainMsg, TreePlain, WorkPlain};
pub use plain_editor::EditorPlain;
pub use plain_library::LibraryPlain;

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
