//! The docs group, the parent of the components of the documents (COMP-1, COMP-8, COMP-10): the
//! library of the documents with the file tree and the find panel, the editors of the note pane and
//! the float, the writes that wait for the runtime, the undo history of the documents, and the
//! delta with the visit that counts. They send each other out-messages, so they have one parent
//! below the root.
use crate::core::app::Writer;
use crate::core::library::Library;

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The library: the documents and the open one, the questions about a file (ADR 0008).
    library: Library,
    /// The file tree (FILES-4).
    tree: crate::core::tree::FileTree,
    /// The number of the change of the notes that the tree has (FILES-69).
    notes_given: u64,
    /// `alt-/`: the find panel and the recent files (FIND-1).
    find: crate::core::find::Find,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    writer: Writer,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    writes: crate::core::writes::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    logs: crate::core::logs::Logs,
    /// The backups `name~~` that wait for the choice of the user (WRITE-23).
    conflicts: crate::core::conflicts::Conflicts,
    /// The delta and the visit that counts.
    work: crate::core::work::Work,
    /// For each write that the runtime has not answered, the load that waited when the model
    /// asked for it (WRITE-31, S75-4, S75-9).
    load_before: loads::Loads,
    /// The tabs of the note pane of each agent session (TABS-3).
    tabs: crate::core::tabs::sessions::Sessions,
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
    Library(crate::core::library::Msg),
    Editor(crate::core::editor::Msg),
    Reader(crate::core::editor::read::Msg),
    Find(crate::core::find::Msg),
    /// A message of the file tree.
    Tree(crate::core::tree::Msg),
    Work(crate::core::work::Msg),
    Writes(crate::core::writes::Msg),
    Logs(crate::core::logs::Msg),
    /// A message of the tabs of the agent sessions.
    Tabs(crate::core::tabs::Msg),
    /// The disk refused a move during a quit, with these words: the words after the exit name it
    /// (FAIL-6, B4B-90).
    MoveRefused(String),
    /// A message of the large documents (A6b draft).
    Large(large::Msg),
    /// What the runtime tells the group, which the root gives on (COMP-6).
    News(News),
    /// The tree asked for the move of `old` to `target` with `asked`, else its answer came
    /// (B4B-221, B4B-222).
    TreeMove { old: std::path::PathBuf, target: std::path::PathBuf, asked: bool },
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
    /// Write `body` to the document `path`: the library has the text at once, and the
    /// write holds what the file had before (WRITE-13); `new` for the first save of a new note.
    Write { path: std::path::PathBuf, body: crate::text::shared::Shared, new: bool },
    /// A message of the backups that wait (WRITE-23).
    Conflicts(crate::core::conflicts::Msg),
    /// The document `rel` is on disk: the history of the editor goes to the store (UNDO-4).
    KeepLog { rel: String },
    /// The model takes the file `old` as `new` now: the library and the visit follow it, and the
    /// editors that hold it and its writes that wait as `follow` says (FILES-13, NOTE-35).
    Moved { old: std::path::PathBuf, new: std::path::PathBuf, follow: Follow },
}

/// What the runtime tells the docs group: the root gives it on in `Msg::News` (COMP-6).
#[derive(Debug)]
pub enum News {
    /// What the runtime tells the editor: the room for the text of the next save, the answer of a
    /// source of annotations (BUDGET-1, DOC-24).
    Editor(crate::core::editor::News),
    /// The answer of a scan, a read or a save of a large document (A6b draft).
    Large(large::News),
    /// What the runtime found at the file `path` and its backup, or did with them (WRITE-23).
    Backup { path: std::path::PathBuf, found: crate::core::conflicts::Found },
    /// What the runtime tells the tabs (TABS-21, TABS-22).
    Tabs(crate::core::tabs::News),
    /// What the runtime tells the writes: a write ended or failed, the requests of a path ended,
    /// or the file changed outside, which merges into the text that waits (WRITE-12, S76-21).
    Writes(crate::core::writes::News),
    /// What the runtime tells the work: a diff of the delta pane, the text of its changes, or the
    /// text of its base (WORK-8, WORK-14).
    Work(crate::core::work::News),
    /// What the runtime tells the find panel: the answers of its worker, the titles of files, the
    /// file of its preview (FIND-36).
    Find(crate::core::find::News),
    /// What the runtime tells the file tree: the answer of a scan, `project-structure.toml`
    /// (ADR 0009).
    Tree(crate::core::tree::News),
    /// What the runtime tells the library: the documents of a load, the answer of an open, what a
    /// look found, the hashes and the marks, the folders of a question, the changes of a worktree,
    /// the label of the sync (ADR 0008).
    Library(crate::core::library::News),
}

/// A command of a child of the docs group, which the root gives to the runtime (COMP-6).
#[derive(Clone, Debug)]
pub enum Cmd {
    /// A command of the backups that wait (WRITE-23).
    Conflicts(crate::core::conflicts::Cmd),
    /// A command of the tabs of agent session `session` (TABS-21, TABS-22).
    Tabs { session: usize, ask: crate::core::tabs::Cmd },
    /// A write of a document (WRITE-13).
    Writes(crate::core::writes::Cmd),
    /// A command of the work: a diff of the delta pane, the text of its changes, the text of its
    /// base (WORK-8, WORK-14).
    Work(crate::core::work::Cmd),
    /// A command of the editor: the room of a first save, the message of an annotation (BUDGET-1,
    /// DOC-23).
    Editor(crate::core::editor::Cmd),
    /// A command of the find panel: for its worker, the titles of files, the file of its preview
    /// (ADR 0017, FIND-3).
    Find(crate::core::find::Cmd),
    /// A command of the file tree: a scan, the read of `project-structure.toml` (ADR 0009).
    Tree(crate::core::tree::Cmd),
    /// A command of the library: a load, an open, a look, a hash, the folders of a question, the
    /// changes of a worktree (ADR 0008).
    Library(crate::core::library::Cmd),
}

impl Cmd {
    /// The read of `project-structure.toml`, which goes with the commands of the root and keeps its
    /// order among them, as before the docs group; a scan of the tree does not (ADR 0009).
    pub fn structure_read(&self) -> bool {
        matches!(self, Cmd::Tree(crate::core::tree::Cmd::LoadStructure { .. }))
    }

    /// The command goes with the commands of the root, in the order of the step, as the root sent
    /// it before the docs group: the read of `project-structure.toml`, and the commands of the
    /// library that the root sent; the other ones go after them.
    pub fn with_root(&self) -> bool {
        match self {
            Cmd::Library(cmd) => cmd.with_root(),
            cmd => cmd.structure_read(),
        }
    }

    /// The order of a command of the library among the commands of its kind counts: a load of
    /// the documents (ADR 0009).
    pub fn library_in_order(&self) -> bool {
        matches!(self, Cmd::Library(cmd) if cmd.in_order())
    }

    /// The task and the ticket of a command of a child that a cancel names (TICKET-6, TICKET-7):
    /// the documents of a load and the marks of the tree, the file of the preview of find, the text
    /// of the base of the delta, whose files the tabs of a session show.
    pub fn task(&self) -> Option<(crate::core::app::Task, crate::core::shared::Ticket)> {
        use crate::core::app::Task;
        let library = |asked| match asked {
            crate::core::library::Asked::Notes => Task::Notes,
            crate::core::library::Asked::Marks => Task::Marks,
            crate::core::library::Asked::Peek => Task::Peek,
        };
        match self {
            Cmd::Library(cmd) => cmd.ticket().map(|(asked, ticket)| (library(asked), ticket)),
            Cmd::Find(crate::core::find::Cmd::Preview { ticket, .. }) => Some((Task::Preview, *ticket)),
            Cmd::Work(crate::core::work::Cmd::Read { ticket, .. }) => Some((Task::Head, *ticket)),
            Cmd::Tabs { session, ask: crate::core::tabs::Cmd::Whose { ticket, .. } } => Some((Task::TabsWhose(*session), *ticket)),
            Cmd::Find(_) | Cmd::Work(_) | Cmd::Conflicts(_) | Cmd::Writes(_) | Cmd::Editor(_) | Cmd::Tree(_) => None,
        }
    }

    /// The open of `opening` shows the part `visible` of the screen (DOC-9).
    pub fn see_from(&mut self, opening: &std::path::Path, visible: crate::core::shared::Visible) {
        if let Cmd::Library(cmd) = self {
            cmd.see_from(opening, visible);
        }
    }
}

mod field;
pub use field::{FieldAt, FieldMsg};

/// What the docs group tells the root.
#[derive(Debug)]
pub enum Out {
    /// What the library tells: a flash, a file op, a file that went or moved, the open that
    /// shows (COMP-3).
    Library(crate::core::library::Out),
    /// What the editor and its read view tell (COMP-3).
    Editor(crate::core::editor::Out),
    /// What the find panel tells (COMP-3).
    Find(crate::core::find::Out),
    /// What the file tree tells (COMP-3).
    Tree(crate::core::tree::Out),
    Work(crate::core::work::Out),
    Writes(crate::core::writes::Out),
    Tabs(crate::core::tabs::Out),
    /// The undo history changed: the history file is written again.
    Logs,
    /// What a key did in a field.
    Typed(crate::text::field::Typed),
    /// A write of a document that the writes ask for: the root sends it with its own commands, in
    /// their order (WRITE-2, WRITE-13).
    Write(Cmd),
    /// A command that the library asks for: a load of the documents, a hash, a move. It goes to the
    /// runtime after the commands of the root.
    Cmd(crate::core::app::Cmd),
    /// What the large documents tell: a command, a cancel or words, which the root turns into its
    /// own (COMP-3).
    Large(large::Out),
    /// A command of a child, which goes to the runtime after the commands of the root; the root
    /// may send one with its own commands, as `colors::whose_said` sends the question of the tabs
    /// right after the cancel of the old one.
    Do(Cmd),
    /// Cancel the question `ticket` of the tabs of agent session `session`, which a newer one
    /// makes old (TICKET-6).
    TabsCancel { session: usize, ticket: crate::core::shared::Ticket },
    /// Ask the light model `prompt`, the question with `ticket` about the lost changes of a backup:
    /// the root has the model (WRITE-20).
    Explain { ticket: u64, prompt: String },
}

/// What the tabs of agent session `session` tell: a question goes on as a command of the group,
/// after the cancel of the question that it makes old (TABS-21, TICKET-6).
fn tabs_said(session: usize, out: crate::core::tabs::Out) -> Vec<Out> {
    match out {
        crate::core::tabs::Out::Ask { ask, replaced } => replaced.map(|ticket| Out::TabsCancel { session, ticket }).into_iter().chain([Out::Do(Cmd::Tabs { session, ask })]).collect(),
        out => vec![Out::Tabs(out)],
    }
}

/// What the editor or its read view tells: a command goes on as a command of the group.
fn editor_said(out: crate::core::editor::Out) -> Out {
    match out {
        crate::core::editor::Out::Do(ask) => Out::Do(Cmd::Editor(ask)),
        out => Out::Editor(out),
    }
}

/// What the find panel tells: a command goes on as a command of the group, and what a key did in
/// its query as the words of a field.
fn find_said(out: crate::core::find::Out) -> Out {
    match out {
        crate::core::find::Out::Do(ask) => Out::Do(Cmd::Find(ask)),
        crate::core::find::Out::Typed(typed) => Out::Typed(typed),
        out => Out::Find(out),
    }
}

/// A key or a paste in the query of the find panel, as its message.
fn field_of_find(msg: FieldMsg) -> crate::core::find::Msg {
    match msg {
        FieldMsg::Key { act, key } => crate::core::find::Msg::Key { act, key },
        FieldMsg::Paste(text) => crate::core::find::Msg::Paste(text),
    }
}

impl Docs {
    /// The docs group of a run, with the library of the documents of the repository `root` and of
    /// the notes folder `notes` at the time `at`, before a document came.
    pub fn of(root: std::path::PathBuf, notes: std::path::PathBuf, at: crate::core::shared::At) -> Docs {
        Docs { library: Library::blank(root, notes, at), ..Docs::default() }
    }

    /// The documents and the open one, the questions about a file: the unit tests read the model.
    #[cfg(test)]
    pub(crate) fn files(&self) -> &Library {
        &self.library
    }

    /// What the screen draws of the find panel (FIND-1): the view of the panel.
    pub fn find_view(&self) -> crate::core::find::View<'_> {
        self.find.view()
    }

    /// The note pane and the float.
    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) fn writes(&self) -> &crate::core::writes::Writes {
        &self.writes
    }

    /// What the question of a backup that waits for the choice of the user shows (WRITE-18 to
    /// WRITE-20): the view of the backups.
    pub fn conflicts_view(&self) -> crate::core::conflicts::View {
        self.conflicts.view()
    }

    /// A backup of `path` waits for the choice of the user: a move, a rename or a delete of the
    /// file waits too (WRITE-26).
    pub fn backup_holds(&self, path: &std::path::Path) -> bool {
        self.conflicts.holds(path)
    }

    /// The load that waited when the model asked for the write of `text` to `path` still waits:
    /// it may have read the file before the write ended (WRITE-31, S75-4, S75-9).
    pub fn load_from_before(&self, path: &std::path::Path, text: &crate::text::shared::Shared) -> bool {
        self.load_before.before(path, text, self.library.waiting_load())
    }

    /// The writes that wait for the answer of a move, each with the move, as its old and new names:
    /// the exit names them when it gives them up (B4B-91).
    pub fn writes_held_by_moves(&self) -> Vec<(std::path::PathBuf, (std::path::PathBuf, std::path::PathBuf))> {
        self.moving.held_writes().map(|(path, after)| (path.clone(), after.clone())).collect()
    }

    /// The moves that the disk refused during a quit, with their words (B4B-90).
    pub fn moves_refused(&self) -> &[String] {
        &self.moving.2
    }

    /// A text of zendo that waits for the choice of a version and that no file holds: its path
    /// (S74-20); the first of `texts_in_no_file`.
    pub fn text_in_no_file(&self) -> Option<std::path::PathBuf> {
        self.texts_in_no_file().into_iter().next()
    }

    /// Each document whose write waits for the choice of a version and whose text no file holds
    /// (B4B-81).
    pub fn texts_in_no_file(&self) -> Vec<std::path::PathBuf> {
        let lost = |path: &&std::path::PathBuf| self.writes.text_of(path).is_some_and(|(_, latest)| self.conflicts.text_of_zendo(path) != Some(latest));
        self.writes.held_paths().filter(lost).cloned().collect()
    }

    /// The loglets of the documents (UNDO-4).
    pub fn logs(&self) -> &crate::core::logs::Logs {
        &self.logs
    }

    /// The delta and the visit that counts.
    pub fn work(&self) -> &crate::core::work::Work {
        &self.work
    }

    /// What the screen shows of the delta pane: the view of the work.
    pub fn work_view(&self) -> crate::core::work::View {
        self.work.view()
    }

    /// The tabs of the note pane of agent session `session`, when it has some.
    pub fn tabs(&self, session: usize) -> Option<&crate::core::tabs::Tabs> {
        self.tabs.of(session)
    }

    /// The tabs of each agent session.
    pub fn all_tabs(&self) -> impl Iterator<Item = (usize, &crate::core::tabs::Tabs)> {
        self.tabs.all()
    }

    /// The large documents, and the read view of the one that the note pane shows (A6b draft).
    pub fn large(&self) -> &large::LargeDocs {
        &self.large
    }

    /// The read view of the large document that the note pane shows, while it is the current
    /// document.
    pub fn large_view(&self) -> Option<&large::View> {
        self.large.shown().filter(|view| self.library.current().map(std::path::PathBuf::as_path) == Some(view.path()))
    }

    /// A message of the writes: the writes of a path of which no write runs any more have their
    /// loads no more (WRITE-31, S75-12).
    fn writes_update(&mut self, msg: crate::core::writes::Msg) -> Vec<crate::core::writes::Out> {
        let path = self.load_before.answered(&msg).cloned();
        let outs = self.writes.update(msg);
        path.filter(|path| !self.writes.runs(path)).into_iter().for_each(|path| self.load_before.forget(&path));
        outs
    }

    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    fn outside(&mut self, path: std::path::PathBuf, disk: String, at: chrono::DateTime<chrono::Local>) -> Option<Vec<Out>> {
        use crate::core::writes::{Msg as WritesMsg, Out as WritesOut};
        let outs = self.writes_update(WritesMsg::News(crate::core::writes::News::Outside { path: path.clone(), disk: disk.clone() }));
        if let Some(WritesOut::Meets(own)) = outs.first() {
            return Some(backups::keep_both(self, path, own.clone()));
        }
        let merged = crate::text::shared::Shared::from(outs.into_iter().find_map(|o| if let WritesOut::Merged(m) = o { Some(m) } else { None })?);
        let text = merged.trim_end_matches('\n').to_string();
        crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::External { path: path.clone(), text });
        self.library.update(crate::core::library::Msg::HasText { path: path.clone(), body: merged.clone(), at });
        self.load_before.asked(&path, &merged, self.library.waiting_load());
        Some(vec![loads::write(self, path, merged, (Some(disk.into()), false, false))])
    }

    /// The history of the editor goes to the store of the histories.
    fn keep_log(&mut self, rel: String, at: crate::core::shared::At) -> Vec<Out> {
        let outs = crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::History);
        let Some((log, text)) = outs.into_iter().find_map(|o| if let crate::core::editor::Out::History { log, text } = o { Some((log, text)) } else { None }) else {
            return vec![];
        };
        self.update(Msg::Logs(crate::core::logs::Msg::Put { rel, log, text, at: at.local }), at)
    }



    /// The message goes to its child, with the part of the time `at` of the message of the root
    /// that the child takes (MSG-3); what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg, at: crate::core::shared::At) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Library(crate::core::library::Msg::Loaded { ticket, notes, gone, busy, .. }) => library_feed::news(self, crate::core::library::News::Loaded { ticket, notes, gone, busy }),
            Msg::Write { path, body, new } => loads::save(self, (path, body, new), at.local),
            Msg::Conflicts(msg) => backups::conflicts_msg(self, msg, at.local),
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
                self.library.update(crate::core::library::Msg::Moved { old: old.clone(), new: new.clone() });
                moves::follow(self, old, new, follow == Follow::Now);
                back.into_iter().map(|(was, write)| moves::send_back(self, was, write)).collect()
            }
            Msg::Large(msg) => self.large.update(msg).into_iter().map(Out::Large).collect(),
            Msg::News(News::Large(news)) => self.update(Msg::Large(large::Msg::News(news)), at),
            Msg::News(News::Editor(news)) => self.update(Msg::Editor(crate::core::editor::Msg::News(news)), at),
            Msg::News(News::Backup { path, found }) => self.update(Msg::Conflicts(crate::core::conflicts::Msg::Found { path, found }), at),
            Msg::News(News::Tabs(news)) => self.update(Msg::Tabs(crate::core::tabs::Msg::News(news)), at),
            Msg::News(News::Writes(news)) => loads::writes_news(self, news, at),
            Msg::News(News::Work(news)) => self.update(Msg::Work(crate::core::work::Msg::News(news)), at),
            Msg::News(News::Find(news)) => self.update(Msg::Find(crate::core::find::Msg::News(news)), at),
            Msg::News(News::Tree(news)) => tree_feed::tree_update(self, crate::core::tree::Msg::News(news), at.instant),
            Msg::News(News::Library(news)) => library_feed::news(self, news),
            Msg::MoveRefused(words) => {
                self.moving.2.push(words);
                vec![]
            }
            Msg::TreeMove { old, target, asked } => {
                self.moving.tree_move(old, target, asked);
                vec![]
            }
            Msg::KeepLog { rel } => self.keep_log(rel, at),
            Msg::Library(msg) => library_feed::update(self, msg),
            Msg::Tabs(msg) => self.tabs.update(msg).into_iter().flat_map(|(session, out)| tabs_said(session, out)).collect(),
            Msg::Writes(crate::core::writes::Msg::News(crate::core::writes::News::Ended { path, done })) => loads::ended(self, path, done),
            Msg::Writes(msg) => self.writes_update(msg).into_iter().map(Out::Writes).collect(),
            Msg::Logs(msg) => self.logs.update(msg).into_iter().map(|crate::core::logs::Out::Changed| Out::Logs).collect(),
            Msg::Field { at: FieldAt::Find, msg } => self.find.update(field_of_find(msg)).into_iter().map(find_said).collect(),
            Msg::Field { at: FieldAt::Filter, msg } => tree_feed::tree_update(self, tree_feed::field_of_tree(msg), at.instant),
            Msg::Field { at: FieldAt::Prompt, msg } => library_feed::update(self, field::field_of_library(msg)),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
            Msg::Tree(msg) => tree_feed::tree_update(self, msg, at.instant),
            Msg::Find(msg) => self.find.update(msg).into_iter().map(find_said).collect(),
            Msg::Reader(msg) => crate::core::editor::read::update(&mut self.writer, msg).into_iter().map(editor_said).collect(),
            Msg::Editor(msg) => crate::core::editor::update(&mut self.writer, msg).into_iter().map(editor_said).collect(),
        }
    }
}

mod backups;
pub mod large;
mod library_feed;
mod tree_feed;
mod loads;
mod move_names;
mod moves;
pub use moves::Follow;

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
