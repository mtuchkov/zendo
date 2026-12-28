//! What the docs group gives the storage group and takes from it (COMP-3, COMP-7): its messages,
//! with what the library and the editors know as facts, and what it asks of them, which the group
//! gives to them; the rest goes to the root as the outs of the group.
use super::{Cmd, Docs, Out, editing, loads, navigation, storage};
use crate::core::shared::At;
use crate::core::shared::file_op::FileOp;
use crate::core::shared::library_io::Out as LibraryOut;
use std::path::PathBuf;

impl Docs {
    /// A message of the storage group: what it tells goes on, and then the group settles: the
    /// paths whose write waits go to the library when they changed. An update that the outs start
    /// settles before this one does, so the library ends with the paths of the writes (WRITE-13).
    pub(super) fn storage_update(&mut self, msg: storage::Msg, at: At) -> Vec<Out> {
        let mut said = self.storage_routed(msg, at);
        said.extend(self.storage_routed(storage::Msg::Settle, at));
        said
    }

    /// A message of the storage group, with what it tells routed.
    fn storage_routed(&mut self, msg: storage::Msg, at: At) -> Vec<Out> {
        let outs = self.storage.update(msg, at);
        outs.into_iter()
            .flat_map(|out| self.storage_said(out, at))
            .collect()
    }

    /// What the storage group told: what the library and the editors take goes to them; the rest
    /// goes to the root.
    fn storage_said(&mut self, out: storage::Out, at: At) -> Vec<Out> {
        use storage::Out as Said;
        match out {
            Said::HasText { path, body } => {
                self.navigation_update(navigation::Msg::HasText { path, body }, at)
            }
            Said::Rebase { path, text } => {
                self.give_editor(editing::Msg::editor_rebase(path, text), at)
            }
            Said::External { path, text } => {
                self.give_editor(editing::Msg::editor_external(path, text), at)
            }
            Said::NotWritten(path) => self.give_editor(editing::Msg::editor_not_written(path), at),
            Said::Take { path, text } => self.take(path, text, at),
            Said::Resume(kept) => self.editing_update(editing::Msg::editor_resume(kept), at),
            Said::Waiting(paths) => self.navigation_update(navigation::Msg::WritesWait(paths), at),
            Said::Reload => self.navigation_update(navigation::Msg::LoadAgain, at),
            Said::KeepBoth { path, own, chosen } => self.keep_both(path, own, chosen, at),
            Said::Chose {
                path,
                chosen,
                zendo,
            } => {
                // A save of a large document that met the backup goes again (WRITE-26).
                let large = self.editing_update(editing::Msg::large_chosen(path.clone()), at);
                let typed = self.editing.unsaved_of(&path);
                let chosen = storage::Msg::Chosen {
                    path,
                    chosen,
                    zendo,
                    typed,
                };
                large
                    .into_iter()
                    .chain(self.storage_update(chosen, at))
                    .collect()
            }
            Said::Retry { path, body } => {
                let new = false;
                self.storage_update(storage::Msg::Save { path, body, new }, at)
            }
            Said::Base {
                path,
                body,
                new,
                names,
            } => {
                let base = navigation::Msg::SaveBase {
                    path,
                    body,
                    new,
                    names,
                };
                self.navigation_update(base, at)
            }
            // A load that may have read the file before the write: the documents load again first,
            // after the write in the ordered lane, and then the writes take the news, which the
            // loads do not hold again (WRITE-31, S75-4).
            Said::Old(news) => {
                let loads = self.navigation_update(navigation::Msg::library_reload(), at);
                let told = self.storage_update(storage::Msg::written(news), at);
                loads.into_iter().chain(told).collect()
            }
            out => to_root(out),
        }
    }

    /// The editors take the message; the group takes nothing that they tell for it.
    fn give_editor(&mut self, msg: editing::Msg, at: At) -> Vec<Out> {
        drop(self.give_editing(msg, at));
        Vec::new()
    }

    /// The editors and the library take `text` as the text of the document (S74-3).
    fn take(&mut self, path: PathBuf, text: String, at: At) -> Vec<Out> {
        let own = text.trim_end_matches('\n').to_string();
        self.give_editor(editing::Msg::editor_take(path.clone(), own), at);
        let body = text.into();
        self.navigation_update(navigation::Msg::HasText { path, body }, at)
    }

    /// The text of zendo `own` meets the file `path`: the storage group keeps it beside the file,
    /// with the text that the library has of the file (WRITE-19, WRITE-26). `chosen`: the file
    /// holds the version that the user chose (S74-22).
    pub(super) fn keep_both(
        &mut self,
        path: PathBuf,
        own: String,
        chosen: bool,
        at: At,
    ) -> Vec<Out> {
        let disk = self.navigation.body_of(&path).map(str::to_string);
        let keep = storage::Msg::Keep {
            path,
            own,
            chosen,
            disk,
        };
        self.storage_update(keep, at)
    }
}

/// What the storage group tells the root, as the outs of the group: a write and a held write, a
/// move that waited, a command of the backups, words, and what the writes tell.
fn to_root(out: storage::Out) -> Vec<Out> {
    use storage::Out as Said;
    match out {
        Said::Go(steps) => vec![Out::WritesGo(steps)],
        Said::WriteFailed {
            path,
            error,
            stopped,
        } => vec![Out::WriteFailed {
            path,
            error,
            stopped,
        }],
        Said::NotePlaced { asked, at } => vec![Out::NotePlaced { asked, at }],
        Said::WritesWait => vec![Out::WritesWait],
        Said::Write(write) => vec![Out::Write(Cmd::Writes(write))],
        Said::HeldWrite(write) => vec![Out::HeldWrite(Cmd::Writes(write))],
        Said::Move { old, target } => vec![Out::Move(FileOp::Move {
            old,
            target,
            done: None,
        })],
        Said::MoveNow { old, target } => vec![Out::MoveNow(FileOp::Move {
            old,
            target,
            done: None,
        })],
        Said::Ask(ask) => vec![Out::Do(Cmd::Conflicts(ask))],
        Said::Flash(words) => vec![Out::Library(LibraryOut::Flash(words))],
        Said::BackupFailed(path) => vec![Out::BackupFailed(path)],
        Said::Stays(words) => vec![Out::Flash(words), Out::Stays],
        Said::Logs(text) => vec![Out::Logs(text)],
        Said::Load { load, replaces } => loads::load(load, replaces),
        // `Docs::storage_said` gives these to the library and the editors.
        Said::HasText { .. }
        | Said::Rebase { .. }
        | Said::External { .. }
        | Said::NotWritten(_)
        | Said::Take { .. }
        | Said::Resume(_)
        | Said::Waiting(_)
        | Said::Reload
        | Said::KeepBoth { .. }
        | Said::Chose { .. }
        | Said::Retry { .. }
        | Said::Base { .. }
        | Said::Old(_) => Vec::new(),
    }
}

#[cfg(test)]
#[path = "storage_feed_tests.rs"]
mod tests;
