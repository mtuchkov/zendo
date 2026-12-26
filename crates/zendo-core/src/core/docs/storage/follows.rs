//! The moves in the storage group: a move that the core asks for waits for its answer, the writes
//! follow a moved file, and the writes that waited for a move go when it is done or goes back
//! (S76-26, S76-27, S76-33, S76-35, B4B-82, B4B-90, B4B-93).
use super::moves::HeldWrite;
use super::writes::Msg as WritesMsg;
use super::{Out, Storage};
use crate::core::shared::file_op::Follow;
use std::path::PathBuf;

impl Storage {
    /// A move of the file `old` to `new`: the writes follow it as `follow` says. A move that the
    /// core asks for waits for its answer; the undo of its refusal ends it (S76-27, S76-33). The
    /// writes that waited for a move that went back go where the file is (B4B-90).
    fn moved(&mut self, old: PathBuf, new: PathBuf, follow: Follow) -> Vec<Out> {
        match follow {
            Follow::Asked => self.moving.asked(&old, &new),
            Follow::Back => self.moving.answered(&new, &old),
            Follow::Now => {}
        }
        let back = if follow == Follow::Back {
            self.moving.writes_back(&new, &old)
        } else {
            Vec::new()
        };
        if follow == Follow::Now {
            self.renamed(old, new);
        }
        back.into_iter()
            .map(|(was, write)| self.send_back(was, write))
            .collect()
    }

    /// The library followed the move of `old` to `target` that the core asked for: the moves that
    /// waited for it go to the runtime, and the writes that waited for it go now, on the file that
    /// it moved (S76-35, B4B-82, B4B-93); the writes follow the file now (S76-26).
    fn followed(&mut self, old: PathBuf, target: PathBuf) -> Vec<Out> {
        let held = self.moving.release(&target);
        let done = self.moving.writes_after(&old, &target);
        let writes: Vec<Out> = done
            .into_iter()
            .map(|write| self.send_held(write))
            .collect();
        self.moving.answered(&old, &target);
        self.renamed(old, target);
        let moves = held
            .into_iter()
            .map(|(old, target)| Out::Move { old, target });
        moves.chain(writes).collect()
    }

    /// A held write whose move went back goes under the name where its file is: its writes follow
    /// it from the name `was` that they had (B4B-90).
    fn send_back(&mut self, was: PathBuf, write: HeldWrite) -> Out {
        let said = self.writes_update(WritesMsg::Renamed {
            old: was,
            new: write.0.clone(),
        });
        debug_assert!(said.is_empty(), "a rename tells nothing: {said:?}");
        self.send_held(write)
    }

    /// A held write goes to the runtime: a request that the writes count, as a command in the part
    /// of the library, after the moves of the same step.
    fn send_held(&mut self, (path, body, base): HeldWrite) -> Out {
        match self.write(path, body, base) {
            Out::Write(write) => Out::HeldWrite(write),
            other => other,
        }
    }
}

/// A move of the file `old` to `new`: the writes follow it (S76-27).
pub(super) fn moved(storage: &mut Storage, old: PathBuf, new: PathBuf, follow: Follow) -> Vec<Out> {
    storage.moved(old, new, follow)
}

/// The library followed the move of `old` to `target` (S76-35).
pub(super) fn followed(storage: &mut Storage, old: PathBuf, target: PathBuf) -> Vec<Out> {
    storage.followed(old, target)
}
