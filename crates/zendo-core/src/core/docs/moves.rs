//! The moves that the core asked for and the runtime has not answered (S76-26, S76-27, S76-33):
//! the library has the text under the new name, the editors and the writes under the old one. A
//! move from a name that a waiting move goes to waits for that answer: it goes to the runtime when
//! the move before it is done, and goes back with it when the runtime refuses it (S76-34, S76-35).
use super::{Docs, Out, loads};
use crate::core::app;
use crate::core::app::FileOp;
use crate::core::docs::{editor, library, work, writes};
use crate::core::shared::At;
use crate::text::shared;
use std::mem;
use std::path::{Path, PathBuf};

/// How the docs group follows a move of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// The file moved: the editors and the writes follow now.
    Now,
    /// The core asked for the move: the editors and the writes follow at its answer.
    Asked,
    /// The runtime refused a move that the core asked for, and the model takes it back.
    Back,
}

/// One waiting move: its names, whether it went to the runtime, and the names that the runtime has
/// for it, which a move of a folder before its answer does not change (B4B-190).
pub(super) struct Ask {
    pub(super) old: PathBuf,
    pub(super) new: PathBuf,
    pub(super) sent: bool,
    pub(super) as_sent: (PathBuf, PathBuf),
}

/// A write whose name a held move goes to: its path, its text, its base, whether it waits on the
/// write before it, and whether it is of a new note.
pub(super) type HeldWrite = (
    PathBuf,
    shared::Shared,
    (Option<shared::Shared>, bool, bool),
);

/// A held write, with the move whose answer it waits for, as its old and new names, and the name
/// under which the writes count it.
pub(super) type Waits = (HeldWrite, (PathBuf, PathBuf), PathBuf);

/// The waiting moves, in the order of their asks: each ends at its answer, done or refused; the
/// writes that wait for the answer of a move to their name, or to a folder of it (B4B-82, B4B-92,
/// B4B-93); the moves that the disk refused during a quit, for the words after the exit
/// (B4B-90, B4B-95); and the moves of the tree that wait for their answers (B4B-221, B4B-222).
#[derive(Default)]
pub(super) struct Moves(
    pub(super) Vec<Ask>,
    pub(super) Vec<Waits>,
    pub(super) Vec<String>,
    pub(super) Vec<(PathBuf, PathBuf)>,
);

impl Moves {
    /// The core asked for the move of `old` to `new`; it goes to the runtime now unless a waiting
    /// move goes to `old`.
    pub(super) fn asked(&mut self, old: &Path, new: &Path) {
        let sent = !self.goes_to(old);
        self.0.push(Ask {
            old: old.to_path_buf(),
            new: new.to_path_buf(),
            sent,
            as_sent: (old.to_path_buf(), new.to_path_buf()),
        });
    }

    /// The runtime answered the move of `old` to `target`, done or refused: it waits no more.
    pub(super) fn answered(&mut self, old: &Path, target: &Path) {
        if let Some(at) = self
            .0
            .iter()
            .position(|ask| ask.old == old && ask.new == target)
        {
            self.0.remove(at);
        }
    }

    /// The move to `target` is done: the first move from there that waited for it goes to the
    /// runtime. A later move from there waits for the move before it, which goes to `target`
    /// again (B4B-242).
    pub(super) fn release(&mut self, target: &Path) -> Vec<(PathBuf, PathBuf)> {
        let held = self.0.iter_mut().find(|ask| !ask.sent && ask.old == target);
        held.map(|ask| {
            ask.sent = true;
            (ask.old.clone(), ask.new.clone())
        })
        .into_iter()
        .collect()
    }

    /// The moves that wait for the move to `path`, and the ones that wait for them, in the order
    /// of the asks after that move: each held move that leaves the name where the one before it
    /// goes, also a name that the chain had before (B4B-260).
    pub(super) fn held_after(&self, path: &Path) -> Vec<(PathBuf, PathBuf)> {
        let start = self
            .0
            .iter()
            .position(|ask| ask.sent && ask.new == path)
            .map_or(0, |at| at + 1);
        let mut chain: Vec<(PathBuf, PathBuf)> = Vec::new();
        for ask in self.0[start..].iter().filter(|ask| !ask.sent) {
            if ask.old == chain.last().map_or(path, |(_, new)| new.as_path()) {
                chain.push((ask.old.clone(), ask.new.clone()));
            }
        }
        chain
    }

    /// A move waits for its answer.
    pub(super) fn any(&self) -> bool {
        !self.0.is_empty()
    }

    /// A waiting move leaves the name `path`.
    pub(super) fn from(&self, path: &Path) -> bool {
        self.0.iter().any(|ask| ask.old == path)
    }

    /// The last held move that goes to the name `path` or to a folder of it: a write there waits
    /// for its answer, or the file that it makes stops the move (B4B-82, B4B-92).
    pub(super) fn held_over(&self, path: &Path) -> Option<(PathBuf, PathBuf)> {
        self.0
            .iter()
            .rev()
            .find(|ask| !ask.sent && path.starts_with(&ask.new))
            .map(|ask| (ask.old.clone(), ask.new.clone()))
    }

    /// The write waits for the answer of the move `after`.
    pub(super) fn hold(&mut self, write: HeldWrite, after: (PathBuf, PathBuf)) {
        let asked = write.0.clone();
        self.1.push((write, after, asked));
    }

    /// The writes that wait, each with the move that it waits for.
    pub(super) fn held_writes(&self) -> impl Iterator<Item = (&PathBuf, &(PathBuf, PathBuf))> {
        self.1.iter().map(|((path, ..), after, _)| (path, after))
    }

    /// The move of `old` to `new` is done: the writes that waited for it go now, under their names
    /// (B4B-93).
    fn writes_after(&mut self, old: &Path, new: &Path) -> Vec<HeldWrite> {
        let (now, later): (Vec<Waits>, Vec<Waits>) = mem::take(&mut self.1)
            .into_iter()
            .partition(|(_, after, _)| after.0 == old && after.1 == new);
        self.1 = later;
        now.into_iter().map(|(write, ..)| write).collect()
    }

    /// The move of `old` to `new` went back: each write that waited for it goes under the name
    /// where its file is now, `new` in its path changed to `old`; it waits again for a waiting move
    /// to that name, else it goes now (B4B-90). The writes that go, each with the name that it had.
    pub(super) fn writes_back(&mut self, old: &Path, new: &Path) -> Vec<(PathBuf, HeldWrite)> {
        let (back, later): (Vec<Waits>, Vec<Waits>) = mem::take(&mut self.1)
            .into_iter()
            .partition(|(_, after, _)| after.0 == old && after.1 == new);
        self.1 = later;
        let mut go = Vec::new();
        for ((path, body, base), _, asked) in back {
            let at = under(old, path.strip_prefix(new).unwrap_or(&path));
            let write = (at.clone(), body, base);
            match self
                .0
                .iter()
                .rev()
                .find(|ask| at.starts_with(&ask.new))
                .map(|ask| (ask.old.clone(), ask.new.clone()))
            {
                Some(after) => self.1.push((write, after, asked)),
                None => go.push((asked, write)),
            }
        }
        go
    }

    /// A waiting move goes to the name `path`.
    pub(super) fn goes_to(&self, path: &Path) -> bool {
        self.0.iter().any(|ask| ask.new == path)
    }

    /// A waiting move goes to the name `path`, or to a name inside the folder `path`, or `path` is
    /// inside the name that a waiting move goes to (S76-40, S76-41).
    pub(super) fn goes_under(&self, path: &Path) -> bool {
        self.0
            .iter()
            .any(|ask| ask.new.starts_with(path) || path.starts_with(&ask.new))
    }

    /// The name where the waiting moves take the file of `path`, one after the other; none when
    /// they take it nowhere else.
    pub(super) fn to(&self, path: &Path) -> Option<PathBuf> {
        let at = self
            .0
            .iter()
            .fold(path, |at, ask| if ask.old == at { &ask.new } else { at });
        (at != path).then(|| at.to_path_buf())
    }
}

/// What the library said goes on, in the docs group (S76-35). The parent calls these functions
/// of its own module; no code outside it reaches the children this way (COMP-11).
pub(super) fn library_said(docs: &mut Docs, effect: library::Out, at: At) -> Vec<Out> {
    docs.library_said(effect, at)
}

/// A held write whose move went back goes under the name where its file is: its writes follow it
/// from the name `was` that they had (B4B-90).
pub(super) fn send_back(docs: &mut Docs, was: PathBuf, write: HeldWrite) -> Out {
    let said = docs.writes_update(writes::Msg::Renamed {
        old: was,
        new: write.0.clone(),
    });
    debug_assert!(said.is_empty(), "a rename tells nothing: {said:?}");
    docs.send_held(write)
}

/// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
pub(super) fn follow(docs: &mut Docs, old: PathBuf, new: PathBuf, editors: bool, at: At) {
    docs.follow(old, new, editors, at);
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
        // A move that the core asks for waits for its answer; the undo of its refusal
        // ends it (S76-27, S76-33).
        match follow {
            Follow::Asked => self.moving.asked(&old, &new),
            Follow::Back => self.moving.answered(&new, &old),
            Follow::Now => {}
        }
        // The writes that waited for a move that went back go where the file is (B4B-90).
        let back = if follow == Follow::Back {
            self.moving.writes_back(&new, &old)
        } else {
            Vec::new()
        };
        self.library.update(
            library::Msg::Moved {
                old: old.clone(),
                new: new.clone(),
            },
            at,
        );
        super::moves::follow(self, old, new, follow == Follow::Now, at);
        back.into_iter()
            .map(|(was, write)| send_back(self, was, write))
            .collect()
    }

    /// A move of `path` that the core asked for waits for its answer (S76-30).
    pub(in crate::core) fn moves_from(&self, path: &Path) -> bool {
        self.moving.from(path)
    }

    /// A move that the core asked for waits for its answer: the exit waits for it too (S76-36).
    pub fn moves_wait(&self) -> bool {
        self.moving.any()
    }

    /// The moves that wait for their answers, as their old and new names, in the order of their
    /// asks: the exit names them when it gives them up (S76-38). With `sent` false only the held
    /// ones, which never went to the runtime.
    pub fn moves_waiting(&self, sent: bool) -> Vec<(PathBuf, PathBuf)> {
        self.moving
            .0
            .iter()
            .filter(|ask| sent || !ask.sent)
            .map(|ask| (ask.old.clone(), ask.new.clone()))
            .collect()
    }

    /// A move that the core asked for goes to `path` and waits for its answer (S76-35).
    pub(in crate::core) fn moves_into(&self, path: &Path) -> bool {
        self.moving.goes_to(path)
    }

    /// A move that the core asked for goes to `path`, into the folder `path`, or to a name that
    /// holds `path`, and waits for its answer: a file or a folder operation there would make it
    /// fail (S76-37, S76-40, S76-41).
    pub(in crate::core) fn moves_under(&self, path: &Path) -> bool {
        self.moving.goes_under(path)
    }

    /// The moves that wait for the move to `path`, in order (S76-34).
    pub(in crate::core) fn held_after(&self, path: &Path) -> Vec<(PathBuf, PathBuf)> {
        self.moving.held_after(path)
    }

    /// What the library said goes on; a move that is done sends the moves that waited for it
    /// (S76-35).
    fn library_said(&mut self, effect: library::Out, at: At) -> Vec<Out> {
        let held = match &effect {
            library::Out::Followed { target, .. } => self.moving.release(target),
            _ => Vec::new(),
        };
        // The writes that waited for the move that is done go now, on the file that it moved
        // (B4B-82, B4B-93).
        let done = match &effect {
            library::Out::Followed { old, target } => self.moving.writes_after(old, target),
            _ => Vec::new(),
        };
        let writes: Vec<Out> = done
            .into_iter()
            .map(|write| self.send_held(write))
            .collect();
        let effect = self.moved(effect, at);
        let moves = held.into_iter().map(|(old, target)| {
            Out::Cmd(app::Cmd::File(FileOp::Move {
                old,
                target,
                done: None,
            }))
        });
        loads::said(self, effect)
            .into_iter()
            .chain(moves)
            .chain(writes)
            .collect()
    }

    /// A held write goes to the runtime: a request that the writes count, as a command in the part
    /// of the library, after the moves of the same step.
    fn send_held(&mut self, (path, body, base): HeldWrite) -> Out {
        match loads::write(self, path, body, base) {
            Out::Write(write) => Out::Cmd(app::Cmd::Docs(write)),
            other => other,
        }
    }

    /// A file that moved: an editor that holds the document follows it, so its next save goes
    /// there; a write that waits and the visit follow it too. A save that the model asked for
    /// before this answer the runtime gave to the file under its new name already (FILES-13).
    fn moved(&mut self, effect: library::Out, at: At) -> library::Out {
        match &effect {
            // The waiting moves asked before the answer take the file or the folder where it is now
            // (B4B-190).
            library::Out::Moved { old, target, .. } => {
                self.moving.rebase(old, target);
                self.follow(old.clone(), target.clone(), true, at);
            }
            // The visit followed at the ask; the editors and the writes follow now (S76-26). The
            // waiting moves have the names of this move since its ask (B4B-220).
            library::Out::Followed { old, target } => {
                self.moving.answered(old, target);
                self.follow_writes(old.clone(), target.clone(), at);
            }
            // A rename from outside: the editors, the writes and the visit follow (TOOLS-16).
            library::Out::MovedOutside { old, target } => {
                self.follow(old.clone(), target.clone(), true, at);
            }
            _ => {}
        }
        effect
    }

    /// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
    /// These children tell nothing for a move.
    fn follow(&mut self, old: PathBuf, new: PathBuf, editors: bool, at: At) {
        if editors {
            self.follow_writes(old.clone(), new.clone(), at);
        }
        let said = self.work.update(work::Msg::VisitMoved { old, new });
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The editors and the writes that wait follow a moved file. They tell nothing for a move.
    fn follow_writes(&mut self, old: PathBuf, new: PathBuf, at: At) {
        let mut said: Vec<Out> = editor::update(
            &mut self.writer,
            editor::Msg::Moved {
                old: old.clone(),
                new: new.clone(),
            },
            at,
        )
        .into_iter()
        .map(super::editor_said)
        .collect();
        said.extend(
            self.writes_update(writes::Msg::Renamed { old, new })
                .into_iter()
                .filter_map(super::out::writes_said),
        );
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }
}

/// The path `rest` inside `base`; `base` itself for an empty `rest`, with no separator at its end.
pub(super) fn under(base: &Path, rest: &Path) -> PathBuf {
    if rest.as_os_str().is_empty() {
        base.to_path_buf()
    } else {
        base.join(rest)
    }
}
