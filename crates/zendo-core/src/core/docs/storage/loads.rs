//! The loads that can have read a file before a write of zendo ended (WRITE-31): for each write
//! that the runtime has not answered, the load that waited when the model asked for it. A load
//! asked later reads after the write in the ordered lane (S75-4); each write keeps its own load
//! (S75-9), until no write of its path waits (S75-12).
use super::writes::{Msg as WritesMsg, News};
use crate::core::shared::Ticket;
use crate::text::shared::Shared;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// For each path, its writes that the runtime has not answered, in order: the text of each and
/// the load that waited when the model asked for it. The texts are shared (BUDGET-1).
#[derive(Default)]
pub(super) struct Loads(HashMap<PathBuf, VecDeque<(Shared, Option<Ticket>)>>);

impl Loads {
    /// The model asks for the write of `text` to `path` while the load `waiting` waits.
    pub(super) fn asked(&mut self, path: &Path, text: &Shared, waiting: Option<Ticket>) {
        self.0
            .entry(path.to_path_buf())
            .or_default()
            .push_back((text.clone(), waiting));
    }

    /// The load `waiting` waited when the model asked for the last write of `text` to `path`. The
    /// runtime does only the last of the writes that wait (WRITE-2), and a later write waits for a
    /// load at least as late, so an error asks for one load too many, never one too few (S75-12).
    pub(super) fn before(&self, path: &Path, text: &Shared, waiting: Option<Ticket>) -> bool {
        let last = self
            .0
            .get(path)
            .and_then(|asked| asked.iter().rev().find(|(body, _)| body == text));
        waiting.is_some() && last.is_some_and(|(_, ticket)| *ticket == waiting)
    }

    /// The text `disk` of `path` is written: the writes asked before the first write of that text
    /// end with it, so overlapping writes of a path hold no more than the ones after it (S75-14).
    fn written(&mut self, path: &Path, disk: &Shared) {
        let Some(asked) = self.0.get_mut(path) else {
            return;
        };
        if let Some(first) = asked.iter().position(|(body, _)| body == disk) {
            asked.drain(..first);
        }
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
                self.0
                    .remove(old)
                    .into_iter()
                    .for_each(|asked| drop(self.0.insert(new.clone(), asked)));
                Some(new)
            }
            WritesMsg::News(News::Written {
                path,
                result: Ok(disk),
            }) => {
                self.written(path, disk);
                Some(path)
            }
            WritesMsg::News(
                News::Ended { path, .. } | News::Written { path, .. } | News::Outside { path, .. },
            )
            | WritesMsg::Release { path, .. }
            | WritesMsg::Apart { path, .. }
            | WritesMsg::Unknown(path)
            | WritesMsg::Hold { path, .. } => Some(path),
            _ => None,
        }
    }

    /// No write of any path waits for an answer.
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The writes of `path` that wait for an answer.
    #[cfg(test)]
    pub(super) fn len(&self, path: &Path) -> usize {
        self.0.get(path).map_or(0, VecDeque::len)
    }
}
