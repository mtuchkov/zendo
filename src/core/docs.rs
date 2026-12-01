//! The docs group, the parent of the components of the documents (COMP-1, COMP-8, COMP-10): the
//! library of the documents with the file tree and the find panel, the editors of the note pane and
//! the float, the writes that wait for the runtime, the undo history of the documents, and the
//! delta with the visit that counts. They send each other out-messages, so they have one parent
//! below the root.
use crate::app::{Files, Work, Writer};

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The documents and the open one, the file tree, the find panel, the questions about a file.
    pub files: Files,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    pub writer: Writer,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) writes: crate::app::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    pub logs: crate::setup::logs::Logs,
    /// The delta and the visit that counts.
    pub work: Work,
}

/// A message of the docs group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Files(crate::app::FilesMsg),
    Editor(crate::core::editor::Msg),
    Reader(crate::core::reader::Msg),
    Find(crate::app::FindMsg),
    Tree(crate::app::TreeMsg),
    Work(crate::app::WorkMsg),
    Writes(crate::app::WritesMsg),
    Logs(crate::app::LogsMsg),
    /// A key or a paste in the one-line field `at` (TEXT-1, TEXT-3).
    Field { at: FieldAt, msg: FieldMsg },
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
    Files(crate::app::Effect),
    Editor(crate::core::editor::Out),
    Reader(crate::core::reader::Out),
    Find(crate::app::FindOut),
    Tree(crate::app::TreeOut),
    Work(crate::app::WorkOut),
    Writes(crate::app::WritesOut),
    /// The undo history changed: the history file is written again.
    Logs,
    /// What a key did in a field.
    Typed(crate::text::field::Typed),
}

impl Docs {
    /// A file that moved: an editor that holds the document follows it, so its next save goes
    /// there; a write that waits and the visit follow it too. A save that the model asked for
    /// before this answer the runtime gave to the file under its new name already (FILES-13).
    fn moved(&mut self, effect: crate::app::Effect) -> crate::app::Effect {
        if let crate::app::Effect::Moved { old, target, .. } = &effect {
            let (old, new) = (old.clone(), target.clone());
            crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Moved { old: old.clone(), new: new.clone() });
            self.writes.update(crate::app::WritesMsg::Renamed { old: old.clone(), new: new.clone() });
            self.work.update(crate::app::WorkMsg::VisitMoved { old, new });
        }
        effect
    }

    /// The message goes to its child; what the child tells goes to the root.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            // A document whose write waits has no news in a load: the writes tell the library.
            Msg::Files(crate::app::FilesMsg::Loaded { ticket, notes, gone }) => {
                let writes = &self.writes;
                let newest = self.files.loaded(ticket, notes, &gone, |path| writes.waits(path));
                newest.then_some(Out::Files(crate::app::Effect::Loaded)).into_iter().collect()
            }
            Msg::Files(msg) => {
                let effects = self.files.update(msg);
                effects.into_iter().map(|e| self.moved(e)).map(Out::Files).collect()
            }
            Msg::Writes(msg) => self.writes.update(msg).into_iter().map(Out::Writes).collect(),
            Msg::Logs(msg) => crate::app::logs_update(&mut self.logs, msg).then_some(Out::Logs).into_iter().collect(),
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
            Msg::Tree(msg) => self.files.tree_update(msg).into_iter().map(Out::Tree).collect(),
            Msg::Find(msg) => self.files.find_mut().update(msg).into_iter().map(Out::Find).collect(),
            Msg::Reader(msg) => crate::core::reader::update(&mut self.writer, msg).into_iter().map(Out::Reader).collect(),
            Msg::Editor(msg) => crate::core::editor::update(&mut self.writer, msg).into_iter().map(Out::Editor).collect(),
        }
    }
}

#[cfg(test)]
#[path = "docs_tests.rs"]
mod tests;
