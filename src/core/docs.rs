//! The docs group, the parent of the components of the documents (COMP-1, COMP-8, COMP-10): the
//! library of the documents with the file tree and the find panel, the editors of the note pane and
//! the float, the writes that wait for the runtime, the undo history of the documents, and the
//! delta with the visit that counts. They send each other out-messages, so they have one parent
//! below the root.
use crate::core::app::{Files, Work, Writer};

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The documents and the open one, the file tree, the find panel, the questions about a file.
    files: Files,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    writer: Writer,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    writes: crate::core::app::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    logs: crate::setup::logs::Logs,
    /// The backups `name~~` that wait for the choice of the user (WRITE-23).
    conflicts: crate::core::app::conflicts::Conflicts,
    /// The delta and the visit that counts.
    work: Work,
    /// For each write that the runtime has not answered, the load that waited when the model
    /// asked for it (WRITE-31, S75-4, S75-9).
    load_before: loads::Loads,
    /// The tabs of the note pane of each agent session (TABS-3).
    tabs: std::collections::BTreeMap<usize, crate::core::tabs::Tabs>,
}

/// A message of the docs group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Files(crate::core::app::FilesMsg),
    Editor(crate::core::editor::Msg),
    Reader(crate::core::editor::read::Msg),
    Find(crate::core::app::FindMsg),
    Tree(crate::core::app::TreeMsg),
    Work(crate::core::app::WorkMsg),
    Writes(crate::core::app::WritesMsg),
    Logs(crate::core::app::LogsMsg),
    /// A message of the tabs of agent session `session`.
    Tabs { session: usize, msg: crate::core::tabs::Msg },
    /// The tabs of the saved state came, at the start (TABS-13).
    TabsLoaded(std::collections::BTreeMap<usize, crate::setup::doc_tabs::Tabs>),
    /// A rename or a move in zendo: the tabs of each session follow it (TABS-14).
    TabsRenamed { old: String, new: String },
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
    /// Write `body` to the document `path` at `at`: the library has the text at once, and the
    /// write holds what the file had before (WRITE-13).
    Write { path: std::path::PathBuf, body: String, at: chrono::DateTime<chrono::Local> },
    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    Outside { path: std::path::PathBuf, disk: String, at: chrono::DateTime<chrono::Local> },
    /// A message of the backups that wait, at `at` (WRITE-23).
    Conflicts(crate::core::app::conflicts::Msg, chrono::DateTime<chrono::Local>),
    /// The document `rel` is on disk: the history of the editor goes to the store (UNDO-4).
    KeepLog { rel: String, at: chrono::DateTime<chrono::Local> },
    /// The model takes the file `old` as `new` now: the library and the visit follow it, and
    /// with `editors`, the editors that hold it and its writes that wait too (FILES-13, NOTE-35).
    Moved { old: std::path::PathBuf, new: std::path::PathBuf, editors: bool },
}

pub use crate::core::app::files_field::{FieldAt, FieldMsg};

/// What the docs group tells the root.
#[derive(Debug)]
pub enum Out {
    /// What the library asks the root for: a flash, a file op, a file that went or moved.
    Files(crate::core::app::Effect),
    Editor(crate::core::editor::Out),
    Reader(crate::core::editor::read::Out),
    Find(crate::core::app::FindOut),
    Tree(crate::core::app::TreeOut),
    Work(crate::core::app::WorkOut),
    Writes(crate::core::app::WritesOut),
    Tabs(crate::core::tabs::Out),
    /// The undo history changed: the history file is written again.
    Logs,
    /// What a key did in a field.
    Typed(crate::text::field::Typed),
    /// Ask the runtime to write `body` to `path`; `base`: what the file has before; `queued`: the
    /// base is the body of the write before it, which waits (WRITE-2); `new`: a new note, which a
    /// file that is there does not take (NOTE-35).
    Write { path: std::path::PathBuf, body: String, base: Option<String>, queued: bool, new: bool },
    /// A command that the library asks for: a load of the documents, a scan of the tree. It goes
    /// to the runtime after the commands of the root.
    Cmd(crate::core::app::Cmd),
}

/// What the tree tells: a scan goes on as a command.
fn tree_said(out: crate::core::app::TreeOut) -> Out {
    match out {
        crate::core::app::TreeOut::Ask(cmd) => Out::Cmd(cmd),
        out => Out::Tree(out),
    }
}

impl Docs {
    /// The docs group of a run, with the library of its documents.
    pub fn of(files: Files) -> Docs {
        Docs { files, ..Docs::default() }
    }

    /// The documents and the open one, the file tree, the find panel, the questions about a file.
    pub fn files(&self) -> &Files {
        &self.files
    }

    /// The note pane and the float.
    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) fn writes(&self) -> &crate::core::app::Writes {
        &self.writes
    }

    /// The backups that wait for the choice of the user (WRITE-23).
    pub fn conflicts(&self) -> &crate::core::app::conflicts::Conflicts {
        &self.conflicts
    }

    /// The load that waited when the model asked for the write of `text` to `path` still waits:
    /// it may have read the file before the write ended (WRITE-31, S75-4, S75-9).
    pub fn load_from_before(&self, path: &std::path::Path, text: &str) -> bool {
        self.load_before.before(path, text, self.files.waiting_load())
    }

    /// A text of zendo that waits for the choice of a version and that no file holds: its path
    /// (S74-20).
    pub fn text_in_no_file(&self) -> Option<std::path::PathBuf> {
        let lost = |path: &&std::path::PathBuf| self.writes.text_of(path).is_some_and(|(_, latest)| self.conflicts.text_of_zendo(path) != Some(latest));
        self.writes.held_paths().find(lost).cloned()
    }

    /// The loglets of the documents (UNDO-4).
    pub fn logs(&self) -> &crate::setup::logs::Logs {
        &self.logs
    }

    /// The delta and the visit that counts.
    pub fn work(&self) -> &Work {
        &self.work
    }

    /// The tabs of the note pane of agent session `session`, when it has some.
    pub fn tabs(&self, session: usize) -> Option<&crate::core::tabs::Tabs> {
        self.tabs.get(&session)
    }

    /// The tabs of each agent session.
    pub fn all_tabs(&self) -> impl Iterator<Item = (usize, &crate::core::tabs::Tabs)> {
        self.tabs.iter().map(|(session, tabs)| (*session, tabs))
    }

    /// A message of the writes: the writes of a path of which no write runs any more have their
    /// loads no more (WRITE-31, S75-12).
    fn writes_update(&mut self, msg: crate::core::app::WritesMsg) -> Vec<crate::core::app::WritesOut> {
        let path = self.load_before.answered(&msg).cloned();
        let outs = self.writes.update(msg);
        path.filter(|path| !self.writes.runs(path)).into_iter().for_each(|path| self.load_before.forget(&path));
        outs
    }

    /// The write starts in the writes and in the library.
    fn write(&mut self, path: std::path::PathBuf, body: String, at: chrono::DateTime<chrono::Local>) -> Vec<Out> {
        use crate::core::app::{WritesMsg, WritesOut};
        // The whole texts, with their new lines at the end: the base is the hash of the bytes of
        // the file (WRITE-13).
        let known = self.files.body_of(&path).map(str::to_string);
        // A new note whose write failed is still new: its write goes to a free name (S76-18).
        let new = self.writes.new_again(&path);
        let outs = self.writes.update(WritesMsg::Ask { path: path.clone(), text: body.clone(), known });
        let held = outs.contains(&WritesOut::Held);
        let base = outs.into_iter().find_map(|o| if let WritesOut::Base(b) = o { Some(b) } else { None }).expect("a write gives its base");
        self.files.update(crate::core::app::FilesMsg::HasText { path: path.clone(), body: body.clone(), at });
        // The note pane in read mode that holds the document shows the new text (DOC-1).
        let text = body.trim_end_matches('\n').to_string();
        crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Rebase { path: path.clone(), text });
        // A backup of the file waits: the write waits for the choice, and the question comes
        // again (WRITE-26).
        if held {
            return backups::conflicts_msg(self, crate::core::app::conflicts::Msg::Again { path, text: body }, at);
        }
        self.load_before.asked(&path, &body, self.files.waiting_load());
        vec![loads::write(self, path, body, (base.text, base.queued, new))]
    }

    fn outside(&mut self, path: std::path::PathBuf, disk: String, at: chrono::DateTime<chrono::Local>) -> Option<Vec<Out>> {
        use crate::core::app::{WritesMsg, WritesOut};
        let outs = self.writes_update(WritesMsg::Outside { path: path.clone(), disk: disk.clone() });
        if let Some(WritesOut::Meets(own)) = outs.first() {
            return Some(backups::keep_both(self, path, own.clone()));
        }
        let merged = outs.into_iter().find_map(|o| if let WritesOut::Merged(m) = o { Some(m) } else { None })?;
        let text = merged.trim_end_matches('\n').to_string();
        crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::External { path: path.clone(), text });
        self.files.update(crate::core::app::FilesMsg::HasText { path: path.clone(), body: merged.clone(), at });
        self.load_before.asked(&path, &merged, self.files.waiting_load());
        Some(vec![loads::write(self, path, merged, (Some(disk), false, false))])
    }

    /// The history of the editor goes to the store of the histories.
    fn keep_log(&mut self, rel: String, at: chrono::DateTime<chrono::Local>) -> Vec<Out> {
        let outs = crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::History);
        let Some((log, text)) = outs.into_iter().find_map(|o| if let crate::core::editor::Out::History { log, text } = o { Some((log, text)) } else { None }) else {
            return vec![];
        };
        crate::core::app::logs_update(&mut self.logs, crate::core::app::LogsMsg::Put { rel, log, text, at });
        vec![Out::Logs]
    }

    /// A file that moved: an editor that holds the document follows it, so its next save goes
    /// there; a write that waits and the visit follow it too. A save that the model asked for
    /// before this answer the runtime gave to the file under its new name already (FILES-13).
    fn moved(&mut self, effect: crate::core::app::Effect) -> crate::core::app::Effect {
        match &effect {
            crate::core::app::Effect::Moved { old, target, .. } => self.follow(old.clone(), target.clone(), true),
            // The visit followed at the ask; the editors and the writes follow now (S76-26).
            crate::core::app::Effect::Followed { old, target } => self.follow_writes(old.clone(), target.clone()),
            _ => {}
        }
        effect
    }

    /// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
    /// These children tell nothing for a move.
    fn follow(&mut self, old: std::path::PathBuf, new: std::path::PathBuf, editors: bool) {
        if editors {
            self.follow_writes(old.clone(), new.clone());
        }
        let said = self.work.update(crate::core::app::WorkMsg::VisitMoved { old, new });
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The editors and the writes that wait follow a moved file. They tell nothing for a move.
    fn follow_writes(&mut self, old: std::path::PathBuf, new: std::path::PathBuf) {
        let mut said: Vec<Out> = crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Moved { old: old.clone(), new: new.clone() }).into_iter().map(Out::Editor).collect();
        said.extend(self.writes_update(crate::core::app::WritesMsg::Renamed { old, new }).into_iter().map(Out::Writes));
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The message goes to its child; what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Files(crate::core::app::FilesMsg::Loaded { ticket, notes, gone, busy, .. }) => {
                loads::seen_failed(self, ticket, &gone);
                let mut waiting = self.writes.waiting_paths();
                waiting.extend(busy.iter().cloned());
                let effects = self.files.update(crate::core::app::FilesMsg::Loaded { ticket, notes, gone, waiting, busy });
                let loaded = |docs: &mut Self, e: &crate::core::app::Effect| if matches!(e, crate::core::app::Effect::Loaded) { backups::loaded_into_editors(docs) } else { Vec::new() };
                effects.into_iter().flat_map(|e| loaded(self, &e).into_iter().chain([loads::said(self, e)]).collect::<Vec<_>>()).collect()
            }
            Msg::Write { path, body, at } => self.write(path, body, at),
            Msg::Outside { path, disk, at } => self.outside(path, disk, at).unwrap_or_default(),
            Msg::Conflicts(msg, at) => backups::conflicts_msg(self, msg, at),
            Msg::Moved { old, new, editors } => {
                self.files.update(crate::core::app::FilesMsg::Moved { old: old.clone(), new: new.clone() });
                self.follow(old, new, editors);
                vec![]
            }
            Msg::KeepLog { rel, at } => self.keep_log(rel, at),
            Msg::Files(msg) => {
                let effects = self.files.update(msg);
                effects.into_iter().map(|e| { let e = self.moved(e); loads::said(self, e) }).collect()
            }
            Msg::Tabs { session, msg } => vec![Out::Tabs(self.tabs.entry(session).or_default().update(msg))],
            Msg::TabsLoaded(saved) => {
                self.tabs = saved.iter().map(|(session, tabs)| (*session, tabs.into())).collect();
                vec![]
            }
            Msg::TabsRenamed { old, new } => {
                let rename = |tabs: &mut crate::core::tabs::Tabs| drop(tabs.update(crate::core::tabs::Msg::Rename { old: old.clone(), new: new.clone() }));
                self.tabs.values_mut().for_each(rename);
                vec![]
            }
            Msg::Writes(crate::core::app::WritesMsg::Ended { path, done }) => loads::ended(self, path, done),
            Msg::Writes(msg) => self.writes_update(msg).into_iter().map(Out::Writes).collect(),
            Msg::Logs(msg) => crate::core::app::logs_update(&mut self.logs, msg).then_some(Out::Logs).into_iter().collect(),
            Msg::Field { at, msg } => crate::core::app::files_field::update(&mut self.files, crate::core::app::files_field::Msg { at, what: msg }).map(Out::Typed).into_iter().collect(),
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
            Msg::Tree(msg) => crate::core::app::files_tree::update(&mut self.files, msg).into_iter().map(tree_said).collect(),
            Msg::Find(msg) => crate::core::app::files_find::update(&mut self.files, msg).into_iter().map(Out::Find).collect(),
            Msg::Reader(msg) => crate::core::editor::read::update(&mut self.writer, msg).into_iter().map(Out::Reader).collect(),
            Msg::Editor(msg) => crate::core::editor::update(&mut self.writer, msg).into_iter().map(Out::Editor).collect(),
        }
    }
}

mod backups;
mod loads;

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
