//! The moves that the core asked for and the runtime has not answered (S76-26, S76-27, S76-33):
//! the library has the text under the new name, the editors and the writes under the old one. A
//! move from a name that a waiting move goes to waits for that answer: it goes to the runtime when
//! the move before it is done, and goes back with it when the runtime refuses it (S76-34, S76-35).
use super::{Docs, Out, loads};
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

/// One waiting move: its names, and whether it went to the runtime.
struct Ask {
    old: PathBuf,
    new: PathBuf,
    sent: bool,
}

/// A write whose name a held move goes to: its path, its text, its base, whether it waits on the
/// write before it, and whether it is of a new note.
pub(super) type HeldWrite = (PathBuf, String, (Option<String>, bool, bool));

/// The waiting moves, in the order of their asks: each ends at its answer, done or refused; and
/// the writes that wait for a held move to their name, which go after that move (B4B-82).
#[derive(Default)]
pub(super) struct Moves(Vec<Ask>, Vec<HeldWrite>);

impl Moves {
    /// The core asked for the move of `old` to `new`; it goes to the runtime now unless a waiting
    /// move goes to `old`.
    pub(super) fn asked(&mut self, old: &Path, new: &Path) {
        let sent = !self.goes_to(old);
        self.0.push(Ask { old: old.to_path_buf(), new: new.to_path_buf(), sent });
    }

    /// The runtime answered the move of `old` to `target`, done or refused: it waits no more.
    pub(super) fn answered(&mut self, old: &Path, target: &Path) {
        if let Some(at) = self.0.iter().position(|ask| ask.old == old && ask.new == target) {
            self.0.remove(at);
        }
    }

    /// The move to `target` is done: the moves from there that waited for it go to the runtime.
    pub(super) fn release(&mut self, target: &Path) -> Vec<(PathBuf, PathBuf)> {
        let held = self.0.iter_mut().filter(|ask| !ask.sent && ask.old == target);
        held.map(|ask| {
            ask.sent = true;
            (ask.old.clone(), ask.new.clone())
        })
        .collect()
    }

    /// The moves that wait for the move to `path`, and the ones that wait for them, in order.
    pub(super) fn held_after(&self, path: &Path) -> Vec<(PathBuf, PathBuf)> {
        let mut chain = Vec::new();
        let mut at = path.to_path_buf();
        while let Some(ask) = self.0.iter().find(|ask| !ask.sent && ask.old == at && !chain.iter().any(|(old, _)| *old == ask.old)) {
            chain.push((ask.old.clone(), ask.new.clone()));
            at = ask.new.clone();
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

    /// A held move goes to the name `path`: a write there waits for it, or the file that it
    /// makes stops the move (B4B-82).
    pub(super) fn held_into(&self, path: &Path) -> bool {
        self.0.iter().any(|ask| !ask.sent && ask.new == path)
    }

    /// A write waits for the held move to its name.
    pub(super) fn hold(&mut self, write: HeldWrite) {
        self.1.push(write);
    }

    /// The writes that waited for the moves to `targets`, which go to the runtime now.
    fn writes_into(&mut self, targets: &[PathBuf]) -> Vec<HeldWrite> {
        let (now, later): (Vec<HeldWrite>, Vec<HeldWrite>) = std::mem::take(&mut self.1).into_iter().partition(|(path, ..)| targets.contains(path));
        self.1 = later;
        now
    }

    /// A waiting move goes to the name `path`.
    pub(super) fn goes_to(&self, path: &Path) -> bool {
        self.0.iter().any(|ask| ask.new == path)
    }

    /// A waiting move goes to the name `path`, or to a name inside the folder `path`, or `path` is
    /// inside the name that a waiting move goes to (S76-40, S76-41).
    pub(super) fn goes_under(&self, path: &Path) -> bool {
        self.0.iter().any(|ask| ask.new.starts_with(path) || path.starts_with(&ask.new))
    }

    /// The name where the waiting moves take the file of `path`, one after the other; none when
    /// they take it nowhere else.
    pub(super) fn to(&self, path: &Path) -> Option<PathBuf> {
        let at = self.0.iter().fold(path, |at, ask| if ask.old == at { &ask.new } else { at });
        (at != path).then(|| at.to_path_buf())
    }
}

/// What the library said goes on, in the docs group (S76-35). The parent calls these functions
/// of its own module; no code outside it reaches the children this way (COMP-11).
pub(super) fn files_said(docs: &mut Docs, effect: crate::core::app::Effect) -> Vec<Out> {
    docs.files_said(effect)
}

/// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
pub(super) fn follow(docs: &mut Docs, old: PathBuf, new: PathBuf, editors: bool) {
    docs.follow(old, new, editors);
}

impl Docs {
    /// A move of `path` that the core asked for waits for its answer (S76-30).
    pub(crate) fn moves_from(&self, path: &std::path::Path) -> bool {
        self.moving.from(path)
    }

    /// A move that the core asked for waits for its answer: the exit waits for it too (S76-36).
    pub(crate) fn moves_wait(&self) -> bool {
        self.moving.any()
    }

    /// The moves that wait for their answers, as their old and new names, in the order of their
    /// asks: the exit names them when it gives them up (S76-38). With `sent` false only the held
    /// ones, which never went to the runtime.
    pub(crate) fn moves_waiting(&self, sent: bool) -> Vec<(std::path::PathBuf, std::path::PathBuf)> {
        self.moving.0.iter().filter(|ask| sent || !ask.sent).map(|ask| (ask.old.clone(), ask.new.clone())).collect()
    }

    /// A move that the core asked for goes to `path` and waits for its answer (S76-35).
    pub(crate) fn moves_into(&self, path: &std::path::Path) -> bool {
        self.moving.goes_to(path)
    }

    /// A move that the core asked for goes to `path`, into the folder `path`, or to a name that
    /// holds `path`, and waits for its answer: a file or a folder operation there would make it
    /// fail (S76-37, S76-40, S76-41).
    pub(crate) fn moves_under(&self, path: &std::path::Path) -> bool {
        self.moving.goes_under(path)
    }

    /// The moves that wait for the move to `path`, in order (S76-34).
    pub(crate) fn held_after(&self, path: &std::path::Path) -> Vec<(std::path::PathBuf, std::path::PathBuf)> {
        self.moving.held_after(path)
    }

    /// What the library said goes on; a move that is done sends the moves that waited for it
    /// (S76-35).
    fn files_said(&mut self, effect: crate::core::app::Effect) -> Vec<Out> {
        let held = match &effect {
            crate::core::app::Effect::Followed { target, .. } => self.moving.release(target),
            _ => Vec::new(),
        };
        let effect = self.moved(effect);
        // The writes that waited for these moves go after them, on the file that they moved
        // (B4B-82).
        let targets: Vec<std::path::PathBuf> = held.iter().map(|(_, target)| target.clone()).collect();
        // They go in the part of the library, after the moves, not before them in the part of the
        // root.
        let as_command = |out: Out| match out {
            Out::Write { path, body, base, queued, new } => Out::Cmd(crate::core::app::Cmd::WriteNote { path, body, base: base.as_deref().map(crate::core::app::BaseHash::of), queued, new }),
            other => other,
        };
        let writes: Vec<Out> = self.moving.writes_into(&targets).into_iter().map(|(path, body, base)| as_command(loads::write(self, path, body, base))).collect();
        let moves = held.into_iter().map(|(old, target)| Out::Cmd(crate::core::app::Cmd::File(crate::core::app::FileOp::Move { old, target, done: None })));
        loads::said(self, effect).into_iter().chain(moves).chain(writes).collect()
    }

    /// A file that moved: an editor that holds the document follows it, so its next save goes
    /// there; a write that waits and the visit follow it too. A save that the model asked for
    /// before this answer the runtime gave to the file under its new name already (FILES-13).
    fn moved(&mut self, effect: crate::core::app::Effect) -> crate::core::app::Effect {
        match &effect {
            crate::core::app::Effect::Moved { old, target, .. } => self.follow(old.clone(), target.clone(), true),
            // The visit followed at the ask; the editors and the writes follow now (S76-26).
            crate::core::app::Effect::Followed { old, target } => {
                self.moving.answered(old, target);
                self.follow_writes(old.clone(), target.clone());
            }
            _ => {}
        }
        effect
    }

    /// The visit follows a moved file; with `editors`, the editors and the writes that wait too.
    /// These children tell nothing for a move.
    fn follow(&mut self, old: std::path::PathBuf, new: std::path::PathBuf, editors: bool) {
        if editors {
            self.follow_writes(old.clone(), new.clone());
        }
        let said = self.work.update(crate::core::app::WorkMsg::VisitMoved { old, new });
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }

    /// The editors and the writes that wait follow a moved file. They tell nothing for a move.
    fn follow_writes(&mut self, old: std::path::PathBuf, new: std::path::PathBuf) {
        let mut said: Vec<Out> = crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Moved { old: old.clone(), new: new.clone() }).into_iter().map(Out::Editor).collect();
        said.extend(self.writes_update(crate::core::app::WritesMsg::Renamed { old, new }).into_iter().map(Out::Writes));
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }
}
