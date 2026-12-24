//! The names of the waiting moves: where a file of a name is before them and after them, and the
//! names that a move of a file or a folder answered before them gives them (B4B-153, B4B-172,
//! B4B-190).
use super::moves::{Moves, under};
use crate::core::app;
use std::path::{Path, PathBuf};

impl Moves {
    /// The name where the file of `path` is before the waiting moves, the last first, take it to
    /// `path`, also through the moves of its folders.
    pub(super) fn source_of(&self, path: &Path) -> PathBuf {
        self.0.iter().rev().fold(path.to_path_buf(), |at, ask| {
            match at.strip_prefix(&ask.new) {
                Ok(rest) => under(&ask.old, rest),
                Err(_) => at,
            }
        })
    }

    /// The name where the writes of the file of `path` are while the moves that went to the
    /// runtime take it to `path`: a save under the new name goes there, into one queue with the
    /// saves under the old name, in their order (B4B-153); none when no such move goes to `path`.
    pub(super) fn sent_source(&self, path: &Path) -> Option<PathBuf> {
        let at = self
            .0
            .iter()
            .rev()
            .filter(|ask| ask.sent)
            .fold(path.to_path_buf(), |at, ask| {
                match at.strip_prefix(&ask.new) {
                    Ok(rest) => under(&ask.old, rest),
                    Err(_) => at,
                }
            });
        (at != path).then_some(at)
    }

    /// The name where the waiting moves, in their order, take the file of `path`, also through
    /// the moves of its folders.
    pub(super) fn last_name(&self, path: &Path) -> PathBuf {
        self.0.iter().fold(path.to_path_buf(), |at, ask| {
            match at.strip_prefix(&ask.old) {
                Ok(rest) => under(&ask.new, rest),
                Err(_) => at,
            }
        })
    }

    /// The file or the folder `from` is `to` now, by a move that the waiting moves, asked before
    /// its answer, did not know: each takes its file from where it is now and goes inside the new
    /// name of a folder that it went to; a write that waits goes there too. A move that went to
    /// the runtime keeps the names that the runtime has, which follows the same moves, so that its
    /// answer is known (B4B-190).
    pub(super) fn rebase(&mut self, from: &Path, to: &Path) {
        let whole = |path: &mut PathBuf| {
            if let Ok(rest) = path.strip_prefix(from) {
                *path = under(to, rest);
            }
        };
        let inside = |path: &mut PathBuf| {
            if path != from {
                whole(path);
            }
        };
        for ask in &mut self.0 {
            whole(&mut ask.old);
            inside(&mut ask.new);
            if !ask.sent {
                ask.as_sent = (ask.old.clone(), ask.new.clone());
            }
        }
        for ((path, ..), (old, new), asked) in &mut self.1 {
            [path, new].into_iter().for_each(inside);
            [old, asked].into_iter().for_each(whole);
        }
    }

    /// The names of the waiting move that the runtime has as `old` and `new`, as they are now.
    fn now(&self, old: &Path, new: &Path) -> Option<(PathBuf, PathBuf)> {
        self.0
            .iter()
            .find(|ask| ask.sent && ask.as_sent.0 == old && ask.as_sent.1 == new)
            .map(|ask| (ask.old.clone(), ask.new.clone()))
    }
}

impl Moves {
    /// The tree asked for the move of `old` to `target` with `asked`, else its answer came.
    pub(super) fn tree_move(&mut self, old: PathBuf, target: PathBuf, asked: bool) {
        let at = self.3.iter().position(|(o, t)| *o == old && *t == target);
        match (asked, at) {
            (true, _) => self.3.push((old, target)),
            (false, Some(at)) => drop(self.3.remove(at)),
            (false, None) => {}
        }
    }

    /// The old name of a move of the tree that waits for its answer and that a file operation on
    /// `path` would reach: `path` is in one of its names, or holds one of them (B4B-221, B4B-222).
    pub(super) fn tree_under(&self, path: &Path) -> Option<PathBuf> {
        let meets = |name: &PathBuf| path.starts_with(name) || name.starts_with(path);
        self.3
            .iter()
            .find(|(old, target)| meets(old) || meets(target))
            .map(|(old, _)| old.clone())
    }
}

impl super::Docs {
    /// The old name of a move of the tree that waits and that a file operation of the tree on
    /// `path` would reach: the operation waits for its answer, since the core has the names of the
    /// files from before that move (B4B-221, B4B-222).
    pub fn tree_moves_under(&self, path: &Path) -> Option<PathBuf> {
        self.moving.tree_under(path)
    }

    /// The answer of the runtime to a move that the core asked for, under the names of the move
    /// now: a move of a folder that was answered before it took its names there (B4B-190).
    pub(in crate::core) fn as_now(&self, op: app::FileOp) -> app::FileOp {
        use crate::core::app::FileOp;
        match op {
            FileOp::Move {
                old,
                target,
                done: None,
            } => {
                let (old, target) = self.moving.now(&old, &target).unwrap_or((old, target));
                FileOp::Move {
                    old,
                    target,
                    done: None,
                }
            }
            other => other,
        }
    }
}
