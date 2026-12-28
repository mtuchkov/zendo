//! The backups that wait, as the docs group routes them (chapter 14 of the zendo book): a backup
//! that stops the save of a large document goes to the backups of the storage group (WRITE-26),
//! and the newest load goes into the editors, but where a write or a backup waits; a change that
//! meets the text of zendo keeps both (WRITE-12, WRITE-18).
use super::{Cmd, Docs, Out, storage};
use crate::core::shared as core_shared;
use crate::core::shared::backup::{Version, Versions};
use crate::core::shared::large_doc::{Sized, Waiting};
use crate::core::shared::large_read::Out as LargeOut;

/// What the large documents tell: a backup that waits goes to the backups, the group being their
/// nearest common parent (COMP-3, COMP-9, WRITE-26); the rest goes to the root as the group's own.
pub(super) fn large_said(docs: &mut Docs, out: LargeOut, at: core_shared::At) -> Vec<Out> {
    match out {
        LargeOut::Backup(waiting) => {
            let (path, versions) = (waiting.path.clone(), versions_of(&waiting));
            docs.storage_update(storage::Msg::backup_waits(path, versions, false), at)
        }
        // A backup that holds the text of zendo, which a save kept (WRITE-19).
        LargeOut::Kept(waiting) => {
            let (path, versions) = (waiting.path.clone(), versions_of(&waiting));
            docs.storage_update(storage::Msg::backup_waits(path, versions, true), at)
        }
        // A command and a cancel go to the runtime after the commands of the root, as the group
        // sends the commands of its other children (COMP-3, TICKET-7).
        LargeOut::Do(cmd) => vec![Out::Do(Cmd::Large(cmd))],
        LargeOut::Cancel { doc, part, ticket } => vec![Out::large_cancel(doc, part, ticket)],
        LargeOut::Flash(words) => vec![Out::Flash(words)],
        LargeOut::Reached(line) => vec![Out::Reached(line)],
        LargeOut::Stays => vec![Out::Stays],
    }
}

/// The two files of a backup that stops the save of a large document, as the question of the
/// backup shows them: the bytes and the hash of each, not their text (A6W-110).
fn versions_of(waiting: &Waiting) -> Versions {
    let version = |sized: &Option<Sized>| {
        sized
            .as_ref()
            .map_or(Version::Missing, |sized| Version::Large {
                len: sized.len,
                hash: sized.hash.clone(),
            })
    };
    Versions {
        file: version(&waiting.file),
        backup: version(&waiting.kept),
    }
}

/// The newest load came: the editors take the changes, or keep both versions (WRITE-12, WRITE-18).
pub(super) fn loaded_into_editors(docs: &mut Docs, at: core_shared::At) -> Vec<Out> {
    docs.loaded_into_editors(at)
}

impl Docs {
    /// The newest load came: each editor that writes a document takes its change (WRITE-12), but
    /// where a write or a backup waits. A change that meets the text that the editor did not save
    /// keeps both: the text of zendo goes beside the file, and the writes wait (WRITE-18).
    fn loaded_into_editors(&mut self, at: core_shared::At) -> Vec<Out> {
        let docs = self.editing.written_docs().into_iter();
        let docs = docs.filter_map(|path| {
            let text = self.navigation.text_of(&path)?;
            let unsaved = self.editing.unsaved_of(&path);
            let disk = self.navigation.body_of(&path).map(str::to_string);
            Some(storage::Loaded {
                path,
                text,
                unsaved,
                disk,
            })
        });
        let docs = docs.collect();
        self.storage_update(storage::Msg::Loaded(docs), at)
    }
}

#[cfg(test)]
#[path = "backups_tests.rs"]
mod tests;
