//! The moves as the docs group routes them (S76-26, S76-27, S76-33): the storage group keeps the
//! moves that wait for their answers and the writes that follow a moved file; the library, the
//! editors and the visit follow it here. A move from a name that a waiting move goes to waits for
//! that answer (S76-34, S76-35).
use super::{Docs, Out, editor, library, loads, storage, work};
use crate::core::app;
use crate::core::shared::At;
use crate::core::shared::file_op::{FileOp, Follow};
use std::path::{Path, PathBuf};

/// What the library said goes on, in the docs group (S76-35). The parent calls these functions
/// of its own module; no code outside it reaches the children this way (COMP-11).
pub(super) fn library_said(docs: &mut Docs, effect: library::Out, at: At) -> Vec<Out> {
    docs.library_said(effect, at)
}

impl Docs {
    /// A move of the file `old` to `new`: the library, the editors and the writes follow it.
    pub(super) fn moved_to(
        &mut self,
        old: PathBuf,
        new: PathBuf,
        follow: Follow,
        at: At,
    ) -> Vec<Out> {
        let moved = storage::Msg::Moved {
            old: old.clone(),
            new: new.clone(),
            follow,
        };
        let back = self.storage_update(moved, at);
        self.library.update(
            library::Msg::Moved {
                old: old.clone(),
                new: new.clone(),
            },
            at,
        );
        self.follow(old, new, follow == Follow::Now, at);
        back
    }

    /// A move of `path` that the core asked for waits for its answer (S76-30).
    pub(in crate::core) fn moves_from(&self, path: &Path) -> bool {
        self.storage.moves_from(path)
    }

    /// A move that the core asked for waits for its answer: the exit waits for it too (S76-36).
    pub fn moves_wait(&self) -> bool {
        self.storage.moves_wait()
    }

    /// The moves that wait for their answers, as their old and new names, in the order of their
    /// asks: the exit names them when it gives them up (S76-38). With `sent` false only the held
    /// ones, which never went to the runtime.
    pub fn moves_waiting(&self, sent: bool) -> Vec<(PathBuf, PathBuf)> {
        self.storage.moves_waiting(sent)
    }

    /// A move that the core asked for goes to `path` and waits for its answer (S76-35).
    pub(in crate::core) fn moves_into(&self, path: &Path) -> bool {
        self.storage.moves_into(path)
    }

    /// A move that the core asked for goes to `path`, into the folder `path`, or to a name that
    /// holds `path`, and waits for its answer: a file or a folder operation there would make it
    /// fail (S76-37, S76-40, S76-41).
    pub(in crate::core) fn moves_under(&self, path: &Path) -> bool {
        self.storage.moves_under(path)
    }

    /// The moves that wait for the move to `path`, in order (S76-34).
    pub(in crate::core) fn held_after(&self, path: &Path) -> Vec<(PathBuf, PathBuf)> {
        self.storage.held_after(path)
    }

    /// The old name of a move of the tree that waits and that a file operation of the tree on
    /// `path` would reach: the operation waits for its answer, since the core has the names of the
    /// files from before that move (B4B-221, B4B-222).
    pub fn tree_moves_under(&self, path: &Path) -> Option<PathBuf> {
        self.storage.tree_moves_under(path)
    }

    /// The answer of the runtime to a move that the core asked for, under the names of the move
    /// now: a move of a folder that was answered before it took its names there (B4B-190).
    pub(in crate::core) fn as_now(&self, op: app::FileOp) -> app::FileOp {
        match op {
            FileOp::Move {
                old,
                target,
                done: None,
            } => {
                let now = self.storage.moves_now(&old, &target);
                let (old, target) = now.unwrap_or((old, target));
                FileOp::Move {
                    old,
                    target,
                    done: None,
                }
            }
            other => other,
        }
    }

    /// What the library said goes on: the storage group follows a move, and a move that is done
    /// sends the moves and the writes that waited for it (S76-35, B4B-82, B4B-93); the editors and
    /// the visit follow it.
    fn library_said(&mut self, effect: library::Out, at: At) -> Vec<Out> {
        let followed = match &effect {
            // The visit followed at the ask; the editors and the writes follow now (S76-26). The
            // waiting moves have the names of this move since its ask (B4B-220).
            library::Out::Followed { old, target } => {
                let (old, target) = (old.clone(), target.clone());
                let msg = storage::Msg::Followed {
                    old: old.clone(),
                    target: target.clone(),
                };
                let outs = self.storage_update(msg, at);
                self.editors_follow(old, target, at);
                outs
            }
            // The waiting moves asked before the answer take the file or the folder where it is
            // now (B4B-190).
            library::Out::Moved { old, target, .. } => {
                let (old, target) = (old.clone(), target.clone());
                let msg = storage::Msg::Rebased {
                    old: old.clone(),
                    target: target.clone(),
                };
                let outs = self.storage_update(msg, at);
                self.follow(old, target, true, at);
                outs
            }
            // A rename from outside: the editors, the writes and the visit follow (TOOLS-16).
            library::Out::MovedOutside { old, target } => {
                let (old, new) = (old.clone(), target.clone());
                let msg = storage::Msg::Renamed {
                    old: old.clone(),
                    new: new.clone(),
                };
                let outs = self.storage_update(msg, at);
                self.follow(old, new, true, at);
                outs
            }
            _ => Vec::new(),
        };
        loads::said(self, effect)
            .into_iter()
            .chain(followed)
            .collect()
    }

    /// The visit follows a moved file; with `editors`, the editors too. These children tell nothing
    /// for a move.
    fn follow(&mut self, old: PathBuf, new: PathBuf, editors: bool, at: At) {
        if editors {
            self.editors_follow(old.clone(), new.clone(), at);
        }
        let said = self.work.update(work::Msg::VisitMoved { old, new });
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The editors follow a moved file. They tell nothing for a move.
    fn editors_follow(&mut self, old: PathBuf, new: PathBuf, at: At) {
        let said = editor::update(&mut self.writer, editor::Msg::Moved { old, new }, at);
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }
}
