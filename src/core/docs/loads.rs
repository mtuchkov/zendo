//! The loads that can have read a file before a write of zendo ended (WRITE-31): for each write
//! that the runtime has not answered, the load that waited when the model asked for it. A load
//! asked later reads after the write in the ordered lane (S75-4); each write keeps its own load
//! (S75-9), until no write of its path waits (S75-12).
use super::Docs;
use crate::core::app::{Ticket, WritesMsg};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// For each path, its writes that the runtime has not answered, in order: the text of each and
/// the load that waited when the model asked for it.
#[derive(Default)]
pub(super) struct Loads(HashMap<PathBuf, VecDeque<(String, Option<Ticket>)>>);

impl Loads {
    /// The model asks for the write of `text` to `path` while the load `waiting` waits.
    pub(super) fn asked(&mut self, path: &Path, text: &str, waiting: Option<Ticket>) {
        self.0.entry(path.to_path_buf()).or_default().push_back((text.to_string(), waiting));
    }

    /// The load `waiting` waited when the model asked for the last write of `text` to `path`. The
    /// runtime does only the last of the writes that wait (WRITE-2), and a later write waits for a
    /// load at least as late, so an error asks for one load too many, never one too few (S75-12).
    pub(super) fn before(&self, path: &Path, text: &str, waiting: Option<Ticket>) -> bool {
        let last = self.0.get(path).and_then(|asked| asked.iter().rev().find(|(body, _)| body == text));
        waiting.is_some() && last.is_some_and(|(_, ticket)| *ticket == waiting)
    }

    /// `Writes` holds no write of `path` any more: none of its writes waits for an answer (S75-12).
    pub(super) fn forget(&mut self, path: &Path) {
        self.0.remove(path);
    }

    /// A message of the writes: a rename takes the writes of the old path to the new one. The path
    /// whose writes can end with the message.
    pub(super) fn answered<'a>(&mut self, msg: &'a WritesMsg) -> Option<&'a PathBuf> {
        match msg {
            WritesMsg::Renamed { old, new } => {
                self.0.remove(old).into_iter().for_each(|asked| drop(self.0.insert(new.clone(), asked)));
                Some(new)
            }
            WritesMsg::Written { path, .. } | WritesMsg::Ended { path, .. } | WritesMsg::Failed(path) | WritesMsg::Release { path, .. } | WritesMsg::Unknown(path) | WritesMsg::Hold { path, .. } | WritesMsg::Outside { path, .. } => Some(path),
            _ => None,
        }
    }

    /// No write of any path waits for an answer.
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The newest load, `ticket`, tells whether the files of failed writes are there: in its notes, or
/// busy (S76-17, S76-22).
pub(super) fn seen_failed(docs: &mut Docs, ticket: Ticket, (notes, busy): (&[crate::docs::notes::Note], &[PathBuf])) {
    if docs.files.waiting_load() != Some(ticket) {
        return;
    }
    let failed: Vec<PathBuf> = docs.writes.unsaved().map(|(path, ..)| path.clone()).collect();
    for path in failed {
        // A file that the load could not read is there (S76-22).
        let there = notes.iter().any(|note| note.path == path) || busy.contains(&path);
        docs.writes_update(WritesMsg::Seen { path, there });
    }
}

/// The runtime ended the requests of `path` up to its request `done`: the text that waits goes on
/// the file that an answer told, when none is out any more (S76-19, S76-21).
pub(super) fn ended(docs: &mut Docs, path: PathBuf, done: u64) -> Vec<super::Out> {
    let outs = docs.writes_update(WritesMsg::Ended { path: path.clone(), done });
    let write = |out| match out {
        crate::core::app::WritesOut::Again { body, base } => super::Out::Write { path: path.clone(), body, base, queued: false, new: false },
        out => super::Out::Writes(out),
    };
    outs.into_iter().map(write).collect()
}
