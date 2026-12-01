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
    pub files: Files,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    pub writer: Writer,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) writes: crate::core::app::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    pub logs: crate::setup::logs::Logs,
    /// The delta and the visit that counts.
    pub work: Work,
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
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
    /// Write `body` to the document `path` at `at`: the library has the text at once, and the
    /// write holds what the file had before (WRITE-13).
    Write { path: std::path::PathBuf, body: String, at: chrono::DateTime<chrono::Local> },
    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    Outside { path: std::path::PathBuf, disk: String, at: chrono::DateTime<chrono::Local> },
    /// The document `rel` is on disk: the history of the editor goes to the store (UNDO-4).
    KeepLog { rel: String, at: chrono::DateTime<chrono::Local> },
    /// The model takes the file `old` as `new` now: the library and the visit follow it, and
    /// with `editors`, the editors that hold it and its writes that wait too (FILES-13, NOTE-35).
    Moved { old: std::path::PathBuf, new: std::path::PathBuf, editors: bool },
}

/// The one-line fields of the docs group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldAt {
    /// The query of the find panel.
    Find,
    /// The name filter of the tree.
    Filter,
    /// The name or the folder of a question about a file.
    Prompt,
}

/// What goes into a one-line field.
#[derive(Clone, Debug)]
pub enum FieldMsg {
    /// A key, with its action of `[textbox]`, or none for typing.
    Key { act: Option<&'static str>, key: ratatui::crossterm::event::KeyEvent },
    /// A paste from the terminal.
    Paste(String),
}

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
    /// The undo history changed: the history file is written again.
    Logs,
    /// What a key did in a field.
    Typed(crate::text::field::Typed),
    /// Ask the runtime to write `body` to `path`; `base`: what the file has before.
    Write { path: std::path::PathBuf, body: String, base: Option<String> },
    /// A command that the library asks for: a load of the documents, a scan of the tree. It goes
    /// to the runtime after the commands of the root.
    Cmd(crate::core::app::Cmd),
}

/// What the library tells: a load goes on as a command.
fn files_said(effect: crate::core::app::Effect) -> Out {
    match effect {
        crate::core::app::Effect::Load { ticket, dir, extra } => Out::Cmd(crate::core::app::Cmd::LoadNotes { ticket, dir, extra }),
        effect => Out::Files(effect),
    }
}

/// What the tree tells: a scan goes on as a command.
fn tree_said(out: crate::core::app::TreeOut) -> Out {
    match out {
        crate::core::app::TreeOut::Ask(cmd) => Out::Cmd(cmd),
        out => Out::Tree(out),
    }
}

impl Docs {
    /// The newest load came: each editor that writes a document takes its change, the float and
    /// the note pane behind it (WRITE-12), but where a write waits.
    fn loaded(&mut self, effect: crate::core::app::Effect) -> crate::core::app::Effect {
        if matches!(effect, crate::core::app::Effect::Loaded) {
            let docs = self.writer.written_docs().into_iter().filter(|path| !self.writes.waits(path));
            let changes: Vec<_> = docs.filter_map(|path| self.files.text_of(&path).map(|text| (path, text))).collect();
            for (path, text) in changes {
                crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::External { path, text });
            }
        }
        effect
    }

    /// The write starts in the writes and in the library.
    fn write(&mut self, path: std::path::PathBuf, body: String, at: chrono::DateTime<chrono::Local>) -> Out {
        use crate::core::app::{WritesMsg, WritesOut};
        let (known, text) = (self.files.text_of(&path), body.trim_end_matches('\n').to_string());
        let outs = self.writes.update(WritesMsg::Ask { path: path.clone(), text, known });
        let base = outs.into_iter().find_map(|o| if let WritesOut::Base(b) = o { Some(b) } else { None }).expect("a write gives its base");
        self.files.update(crate::core::app::FilesMsg::HasText { path: path.clone(), body: body.clone(), at });
        Out::Write { path, body, base }
    }

    fn outside(&mut self, path: std::path::PathBuf, disk: String, at: chrono::DateTime<chrono::Local>) -> Option<Out> {
        use crate::core::app::{WritesMsg, WritesOut};
        let outs = self.writes.update(WritesMsg::Outside { path: path.clone(), disk: disk.clone() });
        let merged = outs.into_iter().find_map(|o| if let WritesOut::Merged(m) = o { Some(m) } else { None })?;
        crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::External { path: path.clone(), text: merged.clone() });
        let body = format!("{merged}\n");
        self.files.update(crate::core::app::FilesMsg::HasText { path: path.clone(), body: body.clone(), at });
        Some(Out::Write { path, body, base: Some(disk) })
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
        if let crate::core::app::Effect::Moved { old, target, .. } = &effect {
            self.follow(old.clone(), target.clone(), true);
        }
        effect
    }

    /// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
    /// These children tell nothing for a move.
    fn follow(&mut self, old: std::path::PathBuf, new: std::path::PathBuf, editors: bool) {
        let mut said = Vec::new();
        if editors {
            said.extend(crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Moved { old: old.clone(), new: new.clone() }).into_iter().map(Out::Editor));
            said.extend(self.writes.update(crate::core::app::WritesMsg::Renamed { old: old.clone(), new: new.clone() }).into_iter().map(Out::Writes));
        }
        said.extend(self.work.update(crate::core::app::WorkMsg::VisitMoved { old, new }).into_iter().map(Out::Work));
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The message goes to its child; what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        // A message of the editor starts or ends its own text: only the library changes the text
        // that read mode shows.
        let editor = matches!(msg, Msg::Editor(_));
        let out = self.route(msg);
        if !editor {
            self.sync_document();
        }
        out
    }

    /// DOC-1: one text for both modes. In read mode the editor holds the text of the open document,
    /// and takes a change of it, from the library; write mode keeps its own text, and the float its
    /// note. A peek at another version of the document changes nothing.
    fn sync_document(&mut self) {
        let mode = self.writer.mode();
        if mode != crate::core::app::Mode::Read || self.writer.float().is_some() || self.files.peek().on.is_some() {
            return;
        }
        let Some(note) = self.files.note() else { return };
        let (path, text) = (note.path.clone(), note.body.trim_end_matches('\n').to_string());
        let msg = match self.writer.path() {
            Some(p) if *p == path && self.writer.editor().text() == text => return,
            Some(p) if *p == path => crate::core::editor::Msg::External { path, text },
            _ => crate::core::editor::Msg::StartOn { text, path },
        };
        crate::core::editor::update(&mut self.writer, msg);
    }

    fn route(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Files(crate::core::app::FilesMsg::Loaded { ticket, notes, gone, .. }) => {
                let waiting = self.writes.waiting_paths();
                let effects = self.files.update(crate::core::app::FilesMsg::Loaded { ticket, notes, gone, waiting });
                effects.into_iter().map(|e| self.loaded(e)).map(files_said).collect()
            }
            Msg::Write { path, body, at } => vec![self.write(path, body, at)],
            Msg::Outside { path, disk, at } => self.outside(path, disk, at).into_iter().collect(),
            Msg::Moved { old, new, editors } => {
                self.files.update(crate::core::app::FilesMsg::Moved { old: old.clone(), new: new.clone() });
                self.follow(old, new, editors);
                vec![]
            }
            Msg::KeepLog { rel, at } => self.keep_log(rel, at),
            Msg::Files(msg) => {
                let effects = self.files.update(msg);
                effects.into_iter().map(|e| self.moved(e)).map(files_said).collect()
            }
            Msg::Writes(msg) => self.writes.update(msg).into_iter().map(Out::Writes).collect(),
            Msg::Logs(msg) => crate::core::app::logs_update(&mut self.logs, msg).then_some(Out::Logs).into_iter().collect(),
            Msg::Field { at, msg } => {
                let field = match at {
                    FieldAt::Find => Some(&mut self.files.find_mut().query),
                    FieldAt::Filter => self.files.filter_field(),
                    FieldAt::Prompt => self.files.prompt_field(),
                };
                let typed = field.map(|f| match msg {
                    FieldMsg::Key { act, key } => f.key(act, &key),
                    FieldMsg::Paste(text) => {
                        f.paste(&text);
                        crate::text::field::Typed::Changed
                    }
                });
                typed.map(Out::Typed).into_iter().collect()
            }
            Msg::Work(msg) => self.work.update(msg).into_iter().map(Out::Work).collect(),
            Msg::Tree(msg) => self.files.tree_update(msg).into_iter().map(tree_said).collect(),
            Msg::Find(msg) => self.files.find_mut().update(msg).into_iter().map(Out::Find).collect(),
            Msg::Reader(msg) => crate::core::editor::read::update(&mut self.writer, msg).into_iter().map(Out::Reader).collect(),
            Msg::Editor(msg) => crate::core::editor::update(&mut self.writer, msg).into_iter().map(Out::Editor).collect(),
        }
    }
}

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
