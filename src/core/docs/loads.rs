//! The loads that can have read a file before a write of zendo ended (WRITE-31): for each write
//! that the runtime has not answered, the load that waited when the model asked for it. A load
//! asked later reads after the write in the ordered lane (S75-4); each write keeps its own load
//! (S75-9).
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

    /// The load that waited when the model asked for the write of `text` to `path`.
    pub(super) fn before(&self, path: &Path, text: &str) -> Option<Ticket> {
        self.0.get(path).and_then(|asked| asked.iter().find(|(body, _)| body == text)?.1)
    }

    /// The runtime answered a write: the write of its text and the ones before it, or the first
    /// one of the path for a failure, have their loads no more. A rename takes the writes of the
    /// old path to the new one.
    pub(super) fn answered(&mut self, msg: &WritesMsg) {
        let (path, text) = match msg {
            WritesMsg::Written { path, disk } => (path, Some(disk.as_str())),
            WritesMsg::Failed(path) => (path, None),
            WritesMsg::Renamed { old, new } => return self.0.remove(old).into_iter().for_each(|asked| drop(self.0.insert(new.clone(), asked))),
            _ => return,
        };
        let Some(asked) = self.0.get_mut(path) else { return };
        let upto = text.map_or(Some(0), |text| asked.iter().position(|(body, _)| body == text));
        asked.drain(..upto.map_or(0, |at| at + 1));
        self.0.retain(|_, asked| !asked.is_empty());
    }
}
